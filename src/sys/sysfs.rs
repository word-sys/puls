use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use crate::types::{SensorInfo, ZramInfo};

pub fn is_net_interface_up(iface: &str) -> bool {
    let base = Path::new("/sys/class/net").join(iface);
    if let Ok(state) = fs::read_to_string(base.join("operstate")) {
        let s = state.trim();
        if s == "up" {
            return true;
        }
        if s == "down" {
            return false;
        }
    }
    if let Ok(carrier) = fs::read_to_string(base.join("carrier")) {
        return carrier.trim() == "1";
    }
    iface == "lo"
}

pub fn read_net_link_meta(iface: &str) -> (Option<u32>, Option<u32>) {
    let base = Path::new("/sys/class/net").join(iface);
    let speed = fs::read_to_string(base.join("speed"))
        .ok()
        .and_then(|s| s.trim().parse::<i32>().ok())
        .filter(|&v| v > 0)
        .map(|v| v as u32);
    let mtu = fs::read_to_string(base.join("mtu"))
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok())
        .filter(|&v| v > 0);
    (speed, mtu)
}

pub struct HwmonScanner {
    max_seen: HashMap<String, f32>,
}

impl HwmonScanner {
    pub fn new() -> Self {
        Self {
            max_seen: HashMap::new(),
        }
    }

    pub fn scan(&mut self) -> Vec<SensorInfo> {
        let mut sensors = Vec::new();
        self.scan_hwmon_dir(Path::new("/sys/class/hwmon"), &mut sensors);

        if !sensors.iter().any(|s| s.sensor_type == "temp") {
            self.scan_thermal_zones(Path::new("/sys/class/thermal"), &mut sensors);
        }

        let type_order = |t: &str| -> u8 {
            match t {
                "temp" => 0,
                "fan" => 1,
                "in" => 2,
                "power" => 3,
                "curr" => 4,
                _ => 5,
            }
        };
        sensors.sort_by(|a, b| {
            type_order(&a.sensor_type)
                .cmp(&type_order(&b.sensor_type))
                .then_with(|| a.label.cmp(&b.label))
        });

        sensors
    }

    fn record_max(&mut self, key: &str, temp: f32) -> f32 {
        let entry = self.max_seen.entry(key.to_string()).or_insert(temp);
        if temp > *entry {
            *entry = temp;
        }
        *entry
    }

    pub fn scan_hwmon_dir(&mut self, hwmon_root: &Path, sensors: &mut Vec<SensorInfo>) {
        let Ok(entries) = fs::read_dir(hwmon_root) else {
            return;
        };

        for entry in entries.flatten() {
            let hwmon_path = entry.path();
            let chip_name = fs::read_to_string(hwmon_path.join("name"))
                .unwrap_or_default()
                .trim()
                .to_string();

            let Ok(files) = fs::read_dir(&hwmon_path) else {
                continue;
            };
            let mut file_names: Vec<String> = files
                .flatten()
                .map(|f| f.file_name().to_string_lossy().to_string())
                .collect();
            file_names.sort();

            for fname in &file_names {
                if fname.starts_with("temp") && fname.ends_with("_input") {
                    let idx = fname.trim_start_matches("temp").trim_end_matches("_input");
                    let Some(current) = fs::read_to_string(hwmon_path.join(fname))
                        .ok()
                        .and_then(|s| s.trim().parse::<f32>().ok())
                        .map(|v| v / 1000.0)
                    else {
                        continue;
                    };

                    let raw_label =
                        fs::read_to_string(hwmon_path.join(format!("temp{}_label", idx)))
                            .map(|s| s.trim().to_string())
                            .unwrap_or_else(|_| format!("{} temp{}", chip_name, idx));

                    let label = if !chip_name.is_empty()
                        && !raw_label.to_lowercase().contains(&chip_name.to_lowercase())
                        && (chip_name == "nvme"
                            || chip_name == "k10temp"
                            || chip_name == "coretemp"
                            || chip_name == "zenpower")
                    {
                        format!("{} {}", chip_name, raw_label)
                    } else {
                        raw_label
                    };

                    if sensors
                        .iter()
                        .any(|s| s.sensor_type == "temp" && s.label == label)
                    {
                        continue;
                    }

                    let hw_limit = fs::read_to_string(hwmon_path.join(format!("temp{}_max", idx)))
                        .ok()
                        .and_then(|s| s.trim().parse::<f32>().ok())
                        .map(|v| v / 1000.0);

                    let hw_crit = fs::read_to_string(hwmon_path.join(format!("temp{}_crit", idx)))
                        .ok()
                        .and_then(|s| s.trim().parse::<f32>().ok())
                        .map(|v| v / 1000.0);

                    let max_seen = self.record_max(&label, current);

                    sensors.push(SensorInfo {
                        label,
                        sensor_type: "temp".to_string(),
                        value: current as f64,
                        unit: "°C".to_string(),
                        temp: current,
                        max: Some(max_seen),
                        limit: hw_limit,
                        critical: hw_crit,
                    });
                    continue;
                }

                if fname.starts_with("fan") && fname.ends_with("_input") {
                    let idx = fname.trim_start_matches("fan").trim_end_matches("_input");
                    let label = fs::read_to_string(hwmon_path.join(format!("fan{}_label", idx)))
                        .map(|s| s.trim().to_string())
                        .unwrap_or_else(|_| format!("{} Fan {}", chip_name, idx));
                    if let Ok(val) = fs::read_to_string(hwmon_path.join(fname)) {
                        if let Ok(rpm) = val.trim().parse::<f64>() {
                            sensors.push(SensorInfo {
                                label,
                                sensor_type: "fan".to_string(),
                                value: rpm,
                                unit: "RPM".to_string(),
                                temp: rpm as f32,
                                max: None,
                                limit: None,
                                critical: None,
                            });
                        }
                    }
                    continue;
                }

                if fname.starts_with("in")
                    && fname.ends_with("_input")
                    && fname[2..].starts_with(|c: char| c.is_ascii_digit())
                {
                    let idx = fname.trim_start_matches("in").trim_end_matches("_input");
                    let label = fs::read_to_string(hwmon_path.join(format!("in{}_label", idx)))
                        .map(|s| s.trim().to_string())
                        .unwrap_or_else(|_| format!("{} Voltage {}", chip_name, idx));
                    if let Ok(val) = fs::read_to_string(hwmon_path.join(fname)) {
                        if let Ok(mv) = val.trim().parse::<f64>() {
                            let volts = mv / 1000.0;
                            sensors.push(SensorInfo {
                                label,
                                sensor_type: "in".to_string(),
                                value: volts,
                                unit: "V".to_string(),
                                temp: volts as f32,
                                max: None,
                                limit: None,
                                critical: None,
                            });
                        }
                    }
                    continue;
                }

                if fname.starts_with("power")
                    && (fname.ends_with("_input") || fname.ends_with("_average"))
                {
                    let suffix = if fname.ends_with("_input") {
                        "_input"
                    } else {
                        "_average"
                    };
                    let idx = fname.trim_start_matches("power").trim_end_matches(suffix);
                    let label = fs::read_to_string(hwmon_path.join(format!("power{}_label", idx)))
                        .map(|s| s.trim().to_string())
                        .unwrap_or_else(|_| format!("{} Power {}", chip_name, idx));
                    if sensors
                        .iter()
                        .any(|s| s.label == label && s.sensor_type == "power")
                    {
                        continue;
                    }
                    if let Ok(val) = fs::read_to_string(hwmon_path.join(fname)) {
                        if let Ok(uw) = val.trim().parse::<f64>() {
                            let watts = uw / 1_000_000.0;
                            sensors.push(SensorInfo {
                                label,
                                sensor_type: "power".to_string(),
                                value: watts,
                                unit: "W".to_string(),
                                temp: watts as f32,
                                max: None,
                                limit: None,
                                critical: None,
                            });
                        }
                    }
                    continue;
                }

                if fname.starts_with("curr") && fname.ends_with("_input") {
                    let idx = fname.trim_start_matches("curr").trim_end_matches("_input");
                    let label = fs::read_to_string(hwmon_path.join(format!("curr{}_label", idx)))
                        .map(|s| s.trim().to_string())
                        .unwrap_or_else(|_| format!("{} Current {}", chip_name, idx));
                    if let Ok(val) = fs::read_to_string(hwmon_path.join(fname)) {
                        if let Ok(ma) = val.trim().parse::<f64>() {
                            let amps = ma / 1000.0;
                            sensors.push(SensorInfo {
                                label,
                                sensor_type: "curr".to_string(),
                                value: amps,
                                unit: "A".to_string(),
                                temp: amps as f32,
                                max: None,
                                limit: None,
                                critical: None,
                            });
                        }
                    }
                }
            }
        }
    }

    fn scan_thermal_zones(&mut self, thermal_root: &Path, sensors: &mut Vec<SensorInfo>) {
        let Ok(entries) = fs::read_dir(thermal_root) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.starts_with("thermal_zone") {
                continue;
            }
            let path = entry.path();
            let Some(temp) = fs::read_to_string(path.join("temp"))
                .ok()
                .and_then(|s| s.trim().parse::<f32>().ok())
                .map(|v| v / 1000.0)
            else {
                continue;
            };
            let label = fs::read_to_string(path.join("type"))
                .map(|s| s.trim().to_string())
                .unwrap_or(name);
            let max_seen = self.record_max(&label, temp);
            sensors.push(SensorInfo {
                label,
                sensor_type: "temp".to_string(),
                value: temp as f64,
                unit: "°C".to_string(),
                temp,
                max: Some(max_seen),
                limit: None,
                critical: None,
            });
        }
    }
}

pub fn extract_cpu_core_temps(sensors: &[SensorInfo]) -> (Vec<(u32, f32)>, Option<f32>) {
    let mut core_sensors: Vec<(u32, f32)> = sensors
        .iter()
        .filter(|s| s.sensor_type == "temp")
        .filter_map(|s| {
            let lower = s.label.to_lowercase();
            if lower.contains("core") && !lower.contains("package") {
                let id = lower
                    .split_whitespace()
                    .filter_map(|tok| tok.parse::<u32>().ok())
                    .next()?;
                Some((id, s.temp))
            } else {
                None
            }
        })
        .collect();

    core_sensors.sort_by_key(|(id, _)| *id);

    let global_temp = sensors
        .iter()
        .filter(|s| s.sensor_type == "temp")
        .find(|s| {
            let lower = s.label.to_lowercase();
            lower.contains("tctl")
                || lower.contains("package")
                || lower.contains("tdie")
                || lower.contains("k10temp")
                || lower.contains("zenpower")
        })
        .map(|s| s.temp)
        .or_else(|| core_sensors.first().map(|(_, t)| *t))
        .or_else(|| {
            sensors
                .iter()
                .find(|s| {
                    s.sensor_type == "temp"
                        && (s.label.to_lowercase().contains("cpu")
                            || s.label.to_lowercase().contains("x86_pkg"))
                })
                .map(|s| s.temp)
        });

    (core_sensors, global_temp)
}

pub fn find_memory_temp(sensors: &[SensorInfo]) -> Option<f32> {
    sensors
        .iter()
        .find(|s| {
            s.sensor_type == "temp" && {
                let l = s.label.to_lowercase();
                l.contains("mem") || l.contains("dimm") || l.contains("dram")
            }
        })
        .map(|s| s.temp)
}

pub fn find_disk_temp(sensors: &[SensorInfo], block_dev: &str) -> Option<f32> {
    let dev_lower = block_dev.to_lowercase();
    sensors
        .iter()
        .find(|s| {
            s.sensor_type == "temp" && {
                let l = s.label.to_lowercase();
                l.contains(&dev_lower) || dev_lower.contains(&l)
            }
        })
        .map(|s| s.temp)
        .or_else(|| {
            if dev_lower.starts_with("nvme") {
                sensors
                    .iter()
                    .find(|s| s.sensor_type == "temp" && s.label.to_lowercase().contains("nvme"))
                    .map(|s| s.temp)
            } else {
                None
            }
        })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DmiMemoryInfo {
    pub form_factor: Option<String>,
    pub mem_type: Option<String>,
    pub speed: Option<String>,
}

fn smbios_form_factor(code: u8) -> Option<&'static str> {
    match code {
        0x09 => Some("DIMM"),
        0x0B => Some("RIMM"),
        0x0C => Some("SODIMM"),
        0x0D => Some("SRIMM"),
        0x0E => Some("FB-DIMM"),
        0x0F => Some("Die"),
        0x10 => Some("CAMM"),
        _ => None,
    }
}

fn smbios_memory_type(code: u8) -> Option<&'static str> {
    match code {
        0x12 => Some("DDR"),
        0x13 => Some("DDR2"),
        0x14 => Some("DDR2 FB-DIMM"),
        0x18 => Some("DDR3"),
        0x1A => Some("DDR4"),
        0x1B => Some("LPDDR"),
        0x1C => Some("LPDDR2"),
        0x1D => Some("LPDDR3"),
        0x1E => Some("LPDDR4"),
        0x22 => Some("DDR5"),
        0x23 => Some("LPDDR5"),
        0x24 => Some("LPDDR5X"),
        _ => None,
    }
}

pub fn parse_smbios_memory_table(data: &[u8]) -> Option<DmiMemoryInfo> {
    let mut offset = 0usize;
    let mut info = DmiMemoryInfo::default();

    while offset + 4 <= data.len() {
        let struct_type = data[offset];
        let struct_len = data[offset + 1] as usize;
        if struct_len < 4 || offset + struct_len > data.len() {
            break;
        }

        if struct_type == 127 {
            break;
        }

        if struct_type == 17 && struct_len >= 0x17 {
            let rec = &data[offset..offset + struct_len];
            let size_field = u16::from_le_bytes([rec[0x0C], rec[0x0D]]);
            if size_field != 0 {
                if info.form_factor.is_none() {
                    if let Some(ff) = smbios_form_factor(rec[0x0E]) {
                        info.form_factor = Some(ff.to_string());
                    }
                }
                if info.mem_type.is_none() {
                    if let Some(mt) = smbios_memory_type(rec[0x12]) {
                        info.mem_type = Some(mt.to_string());
                    }
                }
                if info.speed.is_none() {
                    let rated = u16::from_le_bytes([rec[0x15], rec[0x16]]) as u32;
                    let configured = if struct_len >= 0x22 {
                        u16::from_le_bytes([rec[0x20], rec[0x21]]) as u32
                    } else {
                        0
                    };

                    let mut speed_val = if configured > 0 && configured != 0xFFFF {
                        configured
                    } else if rated > 0 && rated != 0xFFFF {
                        rated
                    } else {
                        0
                    };

                    if speed_val == 0 && struct_len >= 0x5C {
                        let ext_cfg =
                            u32::from_le_bytes([rec[0x58], rec[0x59], rec[0x5A], rec[0x5B]]);
                        let ext_rated =
                            u32::from_le_bytes([rec[0x54], rec[0x55], rec[0x56], rec[0x57]]);
                        if ext_cfg > 0 {
                            speed_val = ext_cfg;
                        } else if ext_rated > 0 {
                            speed_val = ext_rated;
                        }
                    }

                    if speed_val > 0 {
                        info.speed = Some(format!("{} MT/s", speed_val));
                    }
                }
            }
        }

        let mut next = offset + struct_len;
        while next + 1 < data.len() {
            if data[next] == 0 && data[next + 1] == 0 {
                next += 2;
                break;
            }
            next += 1;
        }
        if next <= offset + struct_len {
            break;
        }
        offset = next;
    }

    if info.form_factor.is_some() || info.mem_type.is_some() || info.speed.is_some() {
        Some(info)
    } else {
        None
    }
}

pub fn read_dmi_memory_info() -> Option<DmiMemoryInfo> {
    let bytes = fs::read("/sys/firmware/dmi/tables/DMI").ok()?;
    parse_smbios_memory_table(&bytes)
}

pub fn parse_bracketed_option(content: &str) -> Option<String> {
    for token in content.split_whitespace() {
        if token.starts_with('[') && token.ends_with(']') && token.len() > 2 {
            return Some(token[1..token.len() - 1].to_string());
        }
    }
    content.split_whitespace().next().map(|s| s.to_string())
}

pub fn read_block_scheduler(base_dev: &str) -> Option<String> {
    let content = fs::read_to_string(format!("/sys/block/{}/queue/scheduler", base_dev)).ok()?;
    parse_bracketed_option(&content)
}

pub fn parse_zram_mm_stat(device: &str, mm_stat: &str, comp_algo: &str) -> Option<ZramInfo> {
    let cols: Vec<&str> = mm_stat.split_whitespace().collect();
    if cols.len() < 3 {
        return None;
    }
    let orig_bytes = cols[0].parse::<u64>().ok()?;
    let compr_bytes = cols[1].parse::<u64>().ok()?;
    let mem_used_bytes = cols[2].parse::<u64>().ok()?;
    if orig_bytes == 0 && mem_used_bytes == 0 {
        return None;
    }
    let algorithm = parse_bracketed_option(comp_algo).unwrap_or_else(|| "zram".to_string());
    Some(ZramInfo {
        device: device.to_string(),
        orig_bytes,
        compr_bytes,
        mem_used_bytes,
        algorithm,
    })
}

pub fn read_zram_devices() -> Vec<ZramInfo> {
    let mut devices = Vec::new();
    let Ok(entries) = fs::read_dir("/sys/block") else {
        return devices;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with("zram") {
            continue;
        }
        let path = entry.path();
        if let Ok(mm_stat) = fs::read_to_string(path.join("mm_stat")) {
            let algo = fs::read_to_string(path.join("comp_algorithm")).unwrap_or_default();
            if let Some(info) = parse_zram_mm_stat(&name, &mm_stat, &algo) {
                devices.push(info);
            }
        }
    }
    devices.sort_by(|a, b| a.device.cmp(&b.device));
    devices
}

pub fn parse_pci_id_hex(s: &str) -> Option<u16> {
    let trimmed = s.trim().trim_start_matches("0x").trim_start_matches("0X");
    u16::from_str_radix(trimmed, 16).ok()
}

pub fn parse_pci_ids_map(content: &str, allowed_vendors: &[u16]) -> HashMap<(u16, u16), String> {
    let mut map = HashMap::new();
    let mut current_vendor: Option<u16> = None;

    for line in content.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(after_tab) = line.strip_prefix('\t') {
            if after_tab.starts_with('\t') {
                continue;
            }
            if let Some(vendor) = current_vendor {
                if let (Some(hex), Some(rest)) = (after_tab.get(..4), after_tab.get(4..)) {
                    if let Ok(dev) = u16::from_str_radix(hex, 16) {
                        let name = rest.trim();
                        if !name.is_empty() {
                            map.insert((vendor, dev), name.to_string());
                        }
                    }
                }
            }
        } else if let Some(hex) = line.get(..4) {
            if let Ok(vendor) = u16::from_str_radix(hex, 16) {
                current_vendor = if allowed_vendors.contains(&vendor) {
                    Some(vendor)
                } else {
                    None
                };
            }
        }
    }

    map
}

pub fn lookup_gpu_pci_name(vendor_str: &str, device_str: &str) -> Option<String> {
    static GPU_PCI_IDS: OnceLock<HashMap<(u16, u16), String>> = OnceLock::new();
    let map = GPU_PCI_IDS.get_or_init(|| {
        let content = fs::read_to_string("/usr/share/hwdata/pci.ids")
            .or_else(|_| fs::read_to_string("/usr/share/misc/pci.ids"))
            .unwrap_or_default();
        parse_pci_ids_map(&content, &[0x1002, 0x8086, 0x10de])
    });
    let vendor = parse_pci_id_hex(vendor_str)?;
    let device = parse_pci_id_hex(device_str)?;
    map.get(&(vendor, device)).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hwmon_synthetic_scan_and_max_tracking() {
        let dir = std::env::temp_dir().join(format!("puls_hwmon_test_{}", std::process::id()));
        let hw0 = dir.join("hwmon0");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&hw0).unwrap();

        fs::write(hw0.join("name"), "coretemp\n").unwrap();
        fs::write(hw0.join("temp1_label"), "Package id 0\n").unwrap();
        fs::write(hw0.join("temp1_input"), "55000\n").unwrap();
        fs::write(hw0.join("temp1_max"), "85000\n").unwrap();
        fs::write(hw0.join("temp1_crit"), "100000\n").unwrap();
        fs::write(hw0.join("temp2_label"), "Core 0\n").unwrap();
        fs::write(hw0.join("temp2_input"), "52000\n").unwrap();
        fs::write(hw0.join("fan1_input"), "1450\n").unwrap();

        let mut scanner = HwmonScanner::new();
        let mut sensors = Vec::new();
        scanner.scan_hwmon_dir(&dir, &mut sensors);
        assert_eq!(sensors.len(), 3);

        let (cores, global) = extract_cpu_core_temps(&sensors);
        assert_eq!(cores, vec![(0, 52.0)]);
        assert_eq!(global, Some(55.0));

        fs::write(hw0.join("temp1_input"), "62000\n").unwrap();
        let mut sensors2 = Vec::new();
        scanner.scan_hwmon_dir(&dir, &mut sensors2);
        let pkg = sensors2
            .iter()
            .find(|s| s.label.contains("Package"))
            .unwrap();
        assert_eq!(pkg.temp, 62.0);
        assert_eq!(pkg.max, Some(62.0));

        fs::write(hw0.join("temp1_input"), "48000\n").unwrap();
        let mut sensors3 = Vec::new();
        scanner.scan_hwmon_dir(&dir, &mut sensors3);
        let pkg3 = sensors3
            .iter()
            .find(|s| s.label.contains("Package"))
            .unwrap();
        assert_eq!(pkg3.temp, 48.0);
        assert_eq!(pkg3.max, Some(62.0));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_is_net_interface_up_loopback() {
        assert!(is_net_interface_up("lo"));
    }

    #[test]
    fn test_parse_smbios_type17_memory_table() {
        let mut table = Vec::new();

        let mut empty_slot = vec![0u8; 0x22];
        empty_slot[0] = 17;
        empty_slot[1] = 0x22;
        empty_slot[0x0E] = 0x09;
        empty_slot[0x12] = 0x18;
        table.extend_from_slice(&empty_slot);
        table.extend_from_slice(&[0, 0]);

        let mut dimm = vec![0u8; 0x22];
        dimm[0] = 17;
        dimm[1] = 0x22;
        dimm[0x0C..0x0E].copy_from_slice(&16384u16.to_le_bytes());
        dimm[0x0E] = 0x09;
        dimm[0x12] = 0x22;
        dimm[0x15..0x17].copy_from_slice(&4800u16.to_le_bytes());
        dimm[0x20..0x22].copy_from_slice(&6000u16.to_le_bytes());
        table.extend_from_slice(&dimm);
        table.extend_from_slice(b"DIMM_A1\0\0");

        table.extend_from_slice(&[127, 4, 0, 0, 0, 0]);

        let info = parse_smbios_memory_table(&table).expect("SMBIOS parse failed");
        assert_eq!(info.form_factor.as_deref(), Some("DIMM"));
        assert_eq!(info.mem_type.as_deref(), Some("DDR5"));
        assert_eq!(info.speed.as_deref(), Some("6000 MT/s"));
    }

    #[test]
    fn test_parse_zram_mm_stat_and_scheduler() {
        assert_eq!(
            parse_bracketed_option("none [mq-deadline] kyber bfq").as_deref(),
            Some("mq-deadline")
        );

        let mm = "4294967296 1073741824 1140850688 0 1140850688 0 0 0\n";
        let algo = "lzo lzo-rle lz4 [zstd]\n";
        let z = parse_zram_mm_stat("zram0", mm, algo).expect("zram parse failed");
        assert_eq!(z.device, "zram0");
        assert_eq!(z.algorithm, "zstd");
        assert!((z.ratio() - 4.0).abs() < 0.01);
    }

    #[test]
    fn test_parse_pci_ids_map() {
        let sample = "\
# comment
1022  Advanced Micro Devices
\t1480  Starship Root Complex
1002  Advanced Micro Devices, Inc. [AMD/ATI]
\t744c  Navi 31 [Radeon RX 7900 XT/7900 XTX]
\t\t1da2 e471  Sapphire Subsys
8086  Intel Corporation
\t46a3  Alder Lake-P GT1 [UHD Graphics]
";
        let map = parse_pci_ids_map(sample, &[0x1002, 0x8086, 0x10de]);
        assert_eq!(
            map.get(&(0x8086, 0x46a3)).map(String::as_str),
            Some("Alder Lake-P GT1 [UHD Graphics]")
        );
        assert_eq!(
            map.get(&(0x1002, 0x744c)).map(String::as_str),
            Some("Navi 31 [Radeon RX 7900 XT/7900 XTX]")
        );
        assert!(!map.contains_key(&(0x1022, 0x1480)));
        assert_eq!(map.len(), 2);
    }
}
