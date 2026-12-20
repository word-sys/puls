use crate::sys::nvml::{self, NvmlClient};
use crate::sys::sysfs;
use crate::types::{GpuInfo, GpuProcessInfo};
use std::collections::{HashMap, VecDeque};
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

const NVIDIA_QUERY_EXTENDED: &str = "--query-gpu=name,utilization.gpu,utilization.memory,memory.used,memory.total,temperature.gpu,temperature.memory,power.draw,clocks.gr,clocks.mem,fan.speed,driver_version,pcie.link.gen.current,pcie.link.width.current,power.limit,pcie.link.gen.max,pcie.link.width.max,clocks_throttle_reasons.active,pstate,clocks.max.gr,clocks.max.mem,pci.bus_id,enforced.power.limit";
const NVIDIA_QUERY_BASIC: &str = "--query-gpu=name,utilization.gpu,utilization.memory,memory.used,memory.total,temperature.gpu,temperature.memory,power.draw,clocks.gr,clocks.mem,fan.speed,driver_version,pcie.link.gen.current,pcie.link.width.current,power.limit,pcie.link.gen.max,pcie.link.width.max,clocks_throttle_reasons.active";

pub struct GpuMonitor {
    gpu_history: VecDeque<Vec<u32>>,
    gpu_memory_history: VecDeque<Vec<u32>>,
    nvml: Option<NvmlClient>,
    nvidia_cache: Vec<GpuInfo>,
    last_nvidia_update: Option<Instant>,
    prev_rc6: HashMap<String, (u64, Instant)>,
    prev_energy_uj: HashMap<String, (u64, Instant)>,
    prev_drm_engines: HashMap<String, (nvml::DrmClientEngines, Instant)>,
}

impl GpuMonitor {
    pub fn new() -> Self {
        Self {
            gpu_history: VecDeque::new(),
            gpu_memory_history: VecDeque::new(),
            nvml: NvmlClient::open(),
            nvidia_cache: Vec::new(),
            last_nvidia_update: None,
            prev_rc6: HashMap::new(),
            prev_energy_uj: HashMap::new(),
            prev_drm_engines: HashMap::new(),
        }
    }

    pub fn get_gpu_info(
        &mut self,
        allow_wake: bool,
        include_processes: bool,
    ) -> Result<Vec<GpuInfo>, String> {
        let mut gpus = Vec::new();
        let mut errors = Vec::new();

        match self.get_nvidia_gpus(allow_wake, include_processes) {
            Ok(mut nvidia_gpus) => gpus.append(&mut nvidia_gpus),
            Err(e) => errors.push(format!("NVIDIA: {}", e)),
        }

        match self.get_drm_gpus(allow_wake, include_processes) {
            Ok(mut drm_gpus) => gpus.append(&mut drm_gpus),
            Err(e) => errors.push(format!("DRM: {}", e)),
        }

        if gpus.is_empty() {
            if errors.is_empty() {
                Err("No supported GPUs found".to_string())
            } else {
                Err(format!("No GPUs found. Errors: {}", errors.join(", ")))
            }
        } else {
            for (i, gpu) in gpus.iter_mut().enumerate() {
                gpu.utilization_history = self
                    .gpu_history
                    .iter()
                    .filter_map(|frame| frame.get(i).cloned())
                    .collect();

                gpu.memory_history = self
                    .gpu_memory_history
                    .iter()
                    .filter_map(|frame| frame.get(i).cloned())
                    .collect();
            }
            Ok(gpus)
        }
    }

    fn suspended_nvidia_gpus_if_all_asleep(&self) -> Option<Vec<GpuInfo>> {
        let drm_path = Path::new("/sys/class/drm");
        let entries = fs::read_dir(drm_path).ok()?;
        let mut found = Vec::new();
        let mut any_awake = false;

        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if !(name.starts_with("card")
                && !name.contains('-')
                && name.chars().skip(4).all(|c| c.is_numeric()))
            {
                continue;
            }
            let device_path = path.join("device");
            let Ok(vendor_str) = fs::read_to_string(device_path.join("vendor")) else {
                continue;
            };
            if !vendor_str.trim().eq_ignore_ascii_case("0x10de") {
                continue;
            }
            if !is_pci_device_suspended(&device_path) {
                any_awake = true;
                break;
            }
            let dev_id = fs::read_to_string(device_path.join("device"))
                .unwrap_or_default()
                .trim()
                .to_string();
            let resolved_name = sysfs::lookup_gpu_pci_name("0x10de", &dev_id)
                .map(|n| {
                    if n.starts_with("NVIDIA") {
                        n
                    } else {
                        format!("NVIDIA {}", n)
                    }
                })
                .unwrap_or_else(|| "NVIDIA GPU".to_string());
            let pci_bus_id = read_uevent_field(&device_path, "PCI_SLOT_NAME")
                .and_then(|s| nvml::normalize_pci_bus_id(&s));
            found.push(GpuInfo {
                name: resolved_name,
                brand: "NVIDIA".to_string(),
                pstate: Some("D3cold".to_string()),
                pci_bus_id,
                runtime_suspended: true,
                driver_version: "nvidia".to_string(),
                ..Default::default()
            });
        }

        if !found.is_empty() && !any_awake {
            Some(found)
        } else {
            None
        }
    }

    fn get_nvidia_gpus(
        &mut self,
        allow_wake: bool,
        include_processes: bool,
    ) -> Result<Vec<GpuInfo>, String> {
        if !allow_wake {
            if let Some(suspended) = self.suspended_nvidia_gpus_if_all_asleep() {
                return Ok(suspended);
            }
        }

        if let Some(ref client) = self.nvml {
            if let Ok(gpus) = client.query_gpus(include_processes) {
                if !gpus.is_empty() {
                    return Ok(gpus);
                }
            }
        }

        let cache_timeout = std::time::Duration::from_millis(1500);
        if let Some(last) = self.last_nvidia_update {
            if last.elapsed() < cache_timeout && !self.nvidia_cache.is_empty() {
                return Ok(self.nvidia_cache.clone());
            }
        }

        let output = Command::new("nvidia-smi")
            .arg(NVIDIA_QUERY_EXTENDED)
            .arg("--format=csv,noheader,nounits")
            .output()
            .map_err(|_| "nvidia-smi not found".to_string())?;

        let output = if output.status.success() {
            output
        } else {
            Command::new("nvidia-smi")
                .arg(NVIDIA_QUERY_BASIC)
                .arg("--format=csv,noheader,nounits")
                .output()
                .map_err(|_| "nvidia-smi not found".to_string())?
        };

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("nvidia-smi failed: {}", stderr.trim()));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut gpus = Vec::new();

        for line in stdout.lines() {
            if let Some(gpu) = parse_nvidia_smi_line(line) {
                gpus.push(gpu);
            }
        }

        if allow_wake && include_processes && !gpus.is_empty() {
            if let Ok(pmon_out) = Command::new("nvidia-smi")
                .args(["pmon", "-c", "1", "-s", "um"])
                .output()
            {
                if pmon_out.status.success() {
                    let pmon_str = String::from_utf8_lossy(&pmon_out.stdout);
                    let mut pmon_map = parse_nvidia_pmon_output(&pmon_str);
                    for (idx, gpu) in gpus.iter_mut().enumerate() {
                        if let Some((procs, enc, dec)) = pmon_map.remove(&idx) {
                            gpu.gpu_processes = procs;
                            if gpu.encoder_utilization.is_none() {
                                gpu.encoder_utilization = enc;
                            }
                            if gpu.decoder_utilization.is_none() {
                                gpu.decoder_utilization = dec;
                            }
                        }
                    }
                }
            }
        }

        self.nvidia_cache = gpus.clone();
        self.last_nvidia_update = Some(Instant::now());
        Ok(gpus)
    }

    fn get_drm_gpus(
        &mut self,
        allow_wake: bool,
        include_processes: bool,
    ) -> Result<Vec<GpuInfo>, String> {
        let mut gpus = Vec::new();
        let drm_path = Path::new("/sys/class/drm");

        if !drm_path.exists() {
            return Err("/sys/class/drm not found".to_string());
        }

        let mut entries: Vec<_> = fs::read_dir(drm_path)
            .map_err(|e| e.to_string())?
            .flatten()
            .collect();
        entries.sort_by_key(|e| e.file_name());

        for entry in entries {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();

            if name.starts_with("card")
                && !name.contains('-')
                && name.chars().skip(4).all(|c| c.is_numeric())
            {
                let device_path = path.join("device");

                if let Ok(vendor_str) = fs::read_to_string(device_path.join("vendor")) {
                    let vendor_id = vendor_str.trim().to_ascii_lowercase();
                    if vendor_id == "0x1002" {
                        if let Ok(gpu) =
                            self.parse_amd_gpu(&device_path, &name, allow_wake, include_processes)
                        {
                            gpus.push(gpu);
                        }
                    } else if vendor_id == "0x8086" {
                        if let Ok(gpu) = self.parse_intel_gpu(
                            &path,
                            &device_path,
                            &name,
                            allow_wake,
                            include_processes,
                        ) {
                            gpus.push(gpu);
                        }
                    }
                }
            }
        }

        Ok(gpus)
    }

    fn compute_energy_power_mw(&mut self, key: &str, energy_uj: u64) -> Option<u32> {
        let now = Instant::now();
        let prev = self
            .prev_energy_uj
            .insert(key.to_string(), (energy_uj, now));
        let (prev_uj, prev_time) = prev?;
        if energy_uj < prev_uj {
            return None;
        }
        let elapsed_secs = now.duration_since(prev_time).as_secs_f64();
        if elapsed_secs <= 0.05 {
            return None;
        }
        let delta_uj = (energy_uj - prev_uj) as f64;
        let mw = delta_uj / (elapsed_secs * 1000.0);
        if mw.is_finite() && mw >= 0.0 {
            Some(mw.round() as u32)
        } else {
            None
        }
    }

    fn compute_drm_engine_busy_pct(
        &mut self,
        card_key: &str,
        client_engines: &nvml::DrmClientEngines,
    ) -> (Option<u32>, Option<u32>, Option<u32>) {
        if client_engines.is_empty() {
            return (None, None, None);
        }
        let now = Instant::now();
        let prev = self
            .prev_drm_engines
            .insert(card_key.to_string(), (client_engines.clone(), now));
        let Some((prev_map, prev_time)) = prev else {
            return (None, None, None);
        };
        let elapsed_ns = now.duration_since(prev_time).as_secs_f64() * 1_000_000_000.0;
        compute_client_engine_deltas(&prev_map, client_engines, elapsed_ns)
    }

    fn parse_amd_gpu(
        &mut self,
        device_path: &Path,
        card_name: &str,
        allow_wake: bool,
        include_processes: bool,
    ) -> Result<GpuInfo, String> {
        let dev_id = fs::read_to_string(device_path.join("device"))
            .unwrap_or_default()
            .trim()
            .to_string();
        let name = read_nonempty_trimmed(device_path.join("product_name"))
            .or_else(|| {
                sysfs::lookup_gpu_pci_name("0x1002", &dev_id).map(|n| {
                    if n.starts_with("AMD") || n.starts_with("ATI") || n.starts_with("Radeon") {
                        n
                    } else {
                        format!("AMD {}", n)
                    }
                })
            })
            .or_else(|| read_nonempty_trimmed(device_path.join("product_number")))
            .unwrap_or_else(|| format!("AMD GPU ({})", card_name));

        let pci_bus_id = read_uevent_field(device_path, "PCI_SLOT_NAME")
            .and_then(|s| nvml::normalize_pci_bus_id(&s));
        let driver_name =
            read_uevent_field(device_path, "DRIVER").unwrap_or_else(|| "amdgpu".to_string());
        let driver_ver = read_nonempty_trimmed(device_path.join("driver_version"))
            .or_else(|| {
                read_nonempty_trimmed(Path::new("/sys/module").join(&driver_name).join("version"))
                    .map(|v| format!("{} {}", driver_name, v))
            })
            .unwrap_or_else(|| driver_name.clone());

        if !allow_wake && is_pci_device_suspended(device_path) {
            return Ok(GpuInfo {
                name,
                brand: "AMD".to_string(),
                pstate: Some("D3cold".to_string()),
                pci_bus_id,
                runtime_suspended: true,
                driver_version: driver_ver,
                ..Default::default()
            });
        }

        let utilization = fs::read_to_string(device_path.join("gpu_busy_percent"))
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok())
            .or_else(|| {
                fs::read_to_string(device_path.join("busy_percent"))
                    .ok()
                    .and_then(|s| s.trim().parse::<u32>().ok())
            })
            .or_else(|| {
                fs::read_to_string(device_path.join("device/gpu_busy_percent"))
                    .ok()
                    .and_then(|s| s.trim().parse::<u32>().ok())
            })
            .or_else(|| {
                fs::read_to_string(device_path.join("device/load"))
                    .ok()
                    .and_then(|s| s.trim().parse::<u32>().ok())
            })
            .or_else(|| self.find_hwmon_utilization(device_path))
            .unwrap_or(0);

        let (memory_used, memory_total) = self.read_amd_memory(device_path);
        let gtt_total = fs::read_to_string(device_path.join("mem_info_gtt_total"))
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .filter(|&v| v > 0);
        let gtt_used = fs::read_to_string(device_path.join("mem_info_gtt_used"))
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .filter(|_| gtt_total.is_some());

        let power_usage = self
            .find_hwmon_power(device_path)
            .or_else(|| {
                self.find_hwmon_energy_uj(device_path).and_then(|uj| {
                    self.compute_energy_power_mw(&format!("amd_hwmon_{}", card_name), uj)
                })
            })
            .unwrap_or(0);

        let (sclk_cur, sclk_max) = fs::read_to_string(device_path.join("pp_dpm_sclk"))
            .ok()
            .map(|c| parse_amd_dpm_clocks(&c))
            .unwrap_or((None, None));
        let mut graphics_clock = sclk_cur.unwrap_or(0);
        if graphics_clock == 0 {
            graphics_clock = self
                .find_hwmon_clock(device_path, "freq1_input")
                .unwrap_or(0);
        }

        let (mclk_cur, mclk_max) = fs::read_to_string(device_path.join("pp_dpm_mclk"))
            .ok()
            .map(|c| parse_amd_dpm_clocks(&c))
            .unwrap_or((None, None));
        let mut memory_clock = mclk_cur.unwrap_or(0);
        if memory_clock == 0 {
            memory_clock = self
                .find_hwmon_clock(device_path, "freq2_input")
                .unwrap_or(0);
        }

        let dpm_level =
            read_nonempty_trimmed(device_path.join("power_dpm_force_performance_level"));
        let profile = fs::read_to_string(device_path.join("pp_power_profile_mode"))
            .ok()
            .and_then(|c| parse_amd_power_profile(&c));
        let pstate = match (dpm_level, profile) {
            (Some(lvl), Some(prof)) => Some(format!("{} ({})", lvl, prof)),
            (Some(lvl), None) => Some(lvl),
            (None, Some(prof)) => Some(prof),
            (None, None) => None,
        };

        let voltage_mv = self.find_hwmon_voltage_mv(device_path);

        let pci_link_gen = fs::read_to_string(device_path.join("current_link_speed"))
            .ok()
            .and_then(|s| parse_pci_link_speed_from_str(&s));

        let pci_link_width = fs::read_to_string(device_path.join("current_link_width"))
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok());

        let pci_link_gen_max = fs::read_to_string(device_path.join("max_link_speed"))
            .ok()
            .and_then(|s| parse_pci_link_speed_from_str(&s));

        let pci_link_width_max = fs::read_to_string(device_path.join("max_link_width"))
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok());

        let power_limit = self.find_hwmon_power_limit(device_path);
        let (throttle_reasons, is_throttling) = self.find_amd_throttling(device_path);

        let memory_utilization = fs::read_to_string(device_path.join("mem_busy_percent"))
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok())
            .or_else(|| {
                fs::read_to_string(device_path.join("device/mem_busy_percent"))
                    .ok()
                    .and_then(|s| s.trim().parse::<u32>().ok())
            });

        let (fan_rpm, fan_percent) = self.find_hwmon_fan(device_path);

        let (edge_temp, junction_temp, vram_temp) = self.find_amd_hwmon_temps(device_path);
        let temperature = edge_temp.or_else(|| self.find_hwmon_temp(device_path));

        let (scan, enc_util, fd_dec_util) = if include_processes {
            let scan = nvml::scan_drm_gpu_clients(&[&driver_name], pci_bus_id.as_deref());
            let (_fd_util, enc_util, fd_dec_util) = self
                .compute_drm_engine_busy_pct(&format!("amd_{}", card_name), &scan.client_engines);
            (scan, enc_util, fd_dec_util)
        } else {
            (nvml::DrmScanResult::default(), None, None)
        };
        let dec_util = fd_dec_util.or_else(|| {
            fs::read_to_string(device_path.join("vcn_busy_percent"))
                .ok()
                .and_then(|s| s.trim().parse::<u32>().ok())
        });

        Ok(GpuInfo {
            name,
            brand: "AMD".to_string(),
            utilization,
            memory_utilization,
            memory_used,
            memory_total,
            temperature,
            memory_temperature: vram_temp,
            junction_temp,
            power_usage,
            graphics_clock,
            memory_clock,
            max_graphics_clock: sclk_max,
            max_memory_clock: mclk_max,
            encoder_utilization: enc_util,
            decoder_utilization: dec_util,
            pcie_tx_kbps: None,
            pcie_rx_kbps: None,
            voltage_mv,
            gtt_used: gtt_used.or((scan.total_gtt_bytes > 0).then_some(scan.total_gtt_bytes)),
            gtt_total,
            pstate,
            pci_bus_id,
            runtime_suspended: false,
            fan_speed: fan_percent,
            fan_rpm,
            pci_link_gen,
            pci_link_width,
            pci_link_gen_max,
            pci_link_width_max,
            power_limit,
            throttle_reasons,
            is_throttling,
            driver_version: driver_ver,
            utilization_history: Vec::new(),
            memory_history: Vec::new(),
            gpu_processes: scan.processes,
        })
    }

    fn read_amd_memory(&self, device_path: &Path) -> (u64, u64) {
        let mut total = fs::read_to_string(device_path.join("mem_info_vram_total"))
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .unwrap_or(0);

        let mut used = fs::read_to_string(device_path.join("mem_info_vram_used"))
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .unwrap_or(0);

        if total == 0 {
            total = fs::read_to_string(device_path.join("vram_total"))
                .ok()
                .and_then(|s| s.trim().parse::<u64>().ok())
                .unwrap_or(0);
            used = fs::read_to_string(device_path.join("vram_used"))
                .ok()
                .and_then(|s| s.trim().parse::<u64>().ok())
                .unwrap_or(0);
        }

        if total == 0 {
            total = fs::read_to_string(device_path.join("mem_info_vis_vram_total"))
                .ok()
                .and_then(|s| s.trim().parse::<u64>().ok())
                .unwrap_or(0);
            used = fs::read_to_string(device_path.join("mem_info_vis_vram_used"))
                .ok()
                .and_then(|s| s.trim().parse::<u64>().ok())
                .unwrap_or(0);
        }

        (used, total)
    }

    fn find_hwmon_clock(&self, device_path: &Path, filename: &str) -> Option<u32> {
        let hwmon_dir = device_path.join("hwmon");
        if let Ok(entries) = fs::read_dir(hwmon_dir) {
            for entry in entries.flatten() {
                let hwmon_path = entry.path();

                let path = hwmon_path.join(filename);
                if path.exists() {
                    if let Ok(s) = fs::read_to_string(&path) {
                        if let Ok(val) = s.trim().parse::<u64>() {
                            return Some((val / 1_000_000) as u32);
                        }
                    }
                }

                if filename.starts_with("freq") {
                    for i in 1..=3 {
                        let alt_path = hwmon_path.join(format!("freq{}_input", i));
                        if alt_path.exists() {
                            if let Ok(s) = fs::read_to_string(&alt_path) {
                                if let Ok(val) = s.trim().parse::<u64>() {
                                    let mhz = (val / 1_000_000) as u32;
                                    if mhz > 100 {
                                        return Some(mhz);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        None
    }

    fn find_hwmon_utilization(&self, device_path: &Path) -> Option<u32> {
        let hwmon_dir = device_path.join("hwmon");
        if let Ok(entries) = fs::read_dir(hwmon_dir) {
            for entry in entries.flatten() {
                let hwmon_path = entry.path();
                for util_file in ["device/gpu_busy_percent", "busy_percent", "utilization"] {
                    let path = hwmon_path.join(util_file);
                    if let Ok(s) = fs::read_to_string(path) {
                        if let Ok(val) = s.trim().parse::<u32>() {
                            return Some(val);
                        }
                    }
                }
            }
        }
        None
    }

    fn find_hwmon_voltage_mv(&self, device_path: &Path) -> Option<u32> {
        let hwmon_dir = device_path.join("hwmon");
        let mut fallback: Option<u32> = None;
        if let Ok(entries) = fs::read_dir(hwmon_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                if let Ok(files) = fs::read_dir(&path) {
                    for f in files.flatten() {
                        let fname = f.file_name().to_string_lossy().into_owned();
                        let Some(idx) = fname
                            .strip_prefix("in")
                            .and_then(|r| r.strip_suffix("_input"))
                        else {
                            continue;
                        };
                        if !idx.chars().all(|c| c.is_ascii_digit()) {
                            continue;
                        }
                        let Ok(mv_str) = fs::read_to_string(f.path()) else {
                            continue;
                        };
                        let Ok(mv) = mv_str.trim().parse::<u32>() else {
                            continue;
                        };
                        let label = fs::read_to_string(path.join(format!("in{}_label", idx)))
                            .unwrap_or_default()
                            .trim()
                            .to_ascii_lowercase();
                        if label.contains("vddgfx") {
                            return Some(mv);
                        }
                        if idx == "0" && fallback.is_none() {
                            fallback = Some(mv);
                        }
                    }
                }
            }
        }
        fallback
    }

    fn parse_intel_gpu(
        &mut self,
        card_path: &Path,
        device_path: &Path,
        card_name: &str,
        allow_wake: bool,
        include_processes: bool,
    ) -> Result<GpuInfo, String> {
        let dev_id = fs::read_to_string(device_path.join("device"))
            .unwrap_or_default()
            .trim()
            .to_string();
        let name = sysfs::lookup_gpu_pci_name("0x8086", &dev_id)
            .map(|n| {
                if n.starts_with("Intel") {
                    n
                } else {
                    format!("Intel {}", n)
                }
            })
            .unwrap_or_else(|| {
                if !dev_id.is_empty() {
                    format!("Intel Graphics ({})", dev_id)
                } else {
                    format!("Intel GPU ({})", card_name)
                }
            });

        let pci_bus_id = read_uevent_field(device_path, "PCI_SLOT_NAME")
            .and_then(|s| nvml::normalize_pci_bus_id(&s));
        let driver_name =
            read_uevent_field(device_path, "DRIVER").unwrap_or_else(|| "i915".to_string());
        let driver_version =
            read_nonempty_trimmed(Path::new("/sys/module").join(&driver_name).join("version"))
                .map(|v| format!("{} {}", driver_name, v))
                .unwrap_or_else(|| driver_name.clone());

        if !allow_wake && is_pci_device_suspended(device_path) {
            return Ok(GpuInfo {
                name,
                brand: "Intel".to_string(),
                pstate: Some("D3cold".to_string()),
                pci_bus_id,
                runtime_suspended: true,
                driver_version,
                ..Default::default()
            });
        }

        let act_freq_paths = [
            device_path.join("tile0/gt0/freq0/act_freq"),
            device_path.join("tile0/gt0/freq0/cur_freq"),
            card_path.join("gt/gt0/rps_act_freq_mhz"),
            card_path.join("gt/gt0/gt_act_freq_mhz"),
            card_path.join("gt_act_freq_mhz"),
            device_path.join("gt_act_freq_mhz"),
            card_path.join("gt/gt0/rps_cur_freq_mhz"),
            card_path.join("gt/gt0/gt_cur_freq_mhz"),
            card_path.join("gt_cur_freq_mhz"),
            device_path.join("gt_cur_freq_mhz"),
        ];
        let graphics_clock = read_first_positive_u32(&act_freq_paths).unwrap_or(0);

        let max_freq_paths = [
            device_path.join("tile0/gt0/freq0/max_freq"),
            device_path.join("tile0/gt0/freq0/rp0_freq"),
            card_path.join("gt/gt0/rps_max_freq_mhz"),
            card_path.join("gt/gt0/rps_RP0_freq_mhz"),
            card_path.join("gt_max_freq_mhz"),
            card_path.join("gt_RP0_freq_mhz"),
        ];
        let max_graphics_clock = read_first_positive_u32(&max_freq_paths);

        let mem_clock_paths = [
            device_path.join("mem_act_freq_mhz"),
            device_path.join("imc_cr_current_channel0_freq"),
        ];
        let memory_clock = read_first_positive_u32(&mem_clock_paths).unwrap_or(0);

        let idle_paths = [
            device_path.join("tile0/gt0/gtidle/idle_residency_ms"),
            card_path.join("gt/gt0/rc6_residency_ms"),
        ];
        let rc6_util = read_first_u64(&idle_paths).and_then(|curr_ms| {
            let now = Instant::now();
            let prev = self.prev_rc6.insert(card_name.to_string(), (curr_ms, now));
            let (prev_ms, prev_time) = prev?;
            let elapsed_ms = now.duration_since(prev_time).as_secs_f64() * 1000.0;
            if elapsed_ms <= 50.0 {
                return None;
            }
            Some(compute_idle_residency_utilization(
                prev_ms, curr_ms, elapsed_ms,
            ))
        });

        let (scan, fd_util, enc_util, dec_util) = if include_processes {
            let scan = nvml::scan_drm_gpu_clients(&[&driver_name], pci_bus_id.as_deref());
            let (fd_util, enc_util, dec_util) = self
                .compute_drm_engine_busy_pct(&format!("intel_{}", card_name), &scan.client_engines);
            (scan, fd_util, enc_util, dec_util)
        } else {
            (nvml::DrmScanResult::default(), None, None, None)
        };

        let utilization = fd_util
            .or(rc6_util)
            .or_else(|| {
                fs::read_to_string(device_path.join("gt/gt0/engines/rcs0/busy"))
                    .or_else(|_| {
                        fs::read_to_string(
                            Path::new("/sys/kernel/debug/dri")
                                .join(card_name)
                                .join("i915_forcewake_user"),
                        )
                    })
                    .ok()
                    .and_then(|s| s.trim().parse::<u32>().ok())
            })
            .unwrap_or(0);

        let memory_total = read_first_u64(&[
            device_path.join("mem_info_vram_total"),
            device_path.join("tile0/memory_region/vram0/total"),
        ])
        .unwrap_or(0);
        let memory_used = read_first_u64(&[
            device_path.join("mem_info_vram_used"),
            device_path.join("tile0/memory_region/vram0/used"),
        ])
        .unwrap_or(0);

        let temperature = self.find_hwmon_temp(device_path);
        let power_usage = self
            .find_hwmon_power(device_path)
            .or_else(|| {
                self.find_hwmon_energy_uj(device_path).and_then(|uj| {
                    self.compute_energy_power_mw(&format!("intel_hwmon_{}", card_name), uj)
                })
            })
            .or_else(|| {
                if memory_total == 0 {
                    read_intel_rapl_uncore_energy_uj()
                        .and_then(|uj| self.compute_energy_power_mw("intel_rapl_uncore", uj))
                } else {
                    None
                }
            })
            .unwrap_or(0);
        let power_limit = self.find_hwmon_power_limit(device_path);
        let (throttle_reasons, is_throttling) = self.find_intel_throttling(card_path, device_path);

        let pci_link_gen = fs::read_to_string(device_path.join("current_link_speed"))
            .ok()
            .and_then(|s| parse_pci_link_speed_from_str(&s));
        let pci_link_width = fs::read_to_string(device_path.join("current_link_width"))
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok())
            .filter(|&w| w > 0);
        let pci_link_gen_max = fs::read_to_string(device_path.join("max_link_speed"))
            .ok()
            .and_then(|s| parse_pci_link_speed_from_str(&s));
        let pci_link_width_max = fs::read_to_string(device_path.join("max_link_width"))
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok())
            .filter(|&w| w > 0 && w < 255);

        Ok(GpuInfo {
            name,
            brand: "Intel".to_string(),
            utilization,
            memory_utilization: None,
            memory_used,
            memory_total,
            temperature,
            memory_temperature: None,
            junction_temp: None,
            power_usage,
            graphics_clock,
            memory_clock,
            max_graphics_clock,
            max_memory_clock: None,
            encoder_utilization: enc_util,
            decoder_utilization: dec_util,
            pcie_tx_kbps: None,
            pcie_rx_kbps: None,
            voltage_mv: self.find_hwmon_voltage_mv(device_path),
            gtt_used: (scan.total_gtt_bytes > 0).then_some(scan.total_gtt_bytes),
            gtt_total: None,
            pstate: None,
            pci_bus_id,
            runtime_suspended: false,
            fan_speed: None,
            fan_rpm: self.find_hwmon_fan(device_path).0,
            pci_link_gen,
            pci_link_width,
            pci_link_gen_max,
            pci_link_width_max,
            power_limit,
            throttle_reasons,
            is_throttling,
            driver_version,
            utilization_history: Vec::new(),
            memory_history: Vec::new(),
            gpu_processes: scan.processes,
        })
    }

    fn find_hwmon_temp(&self, device_path: &Path) -> Option<u32> {
        let hwmon_dir = device_path.join("hwmon");
        if let Ok(entries) = fs::read_dir(hwmon_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if let Ok(hwmon_entries) = fs::read_dir(&path) {
                        for hwmon_entry in hwmon_entries.flatten() {
                            let file_name = hwmon_entry.file_name().to_string_lossy().to_string();
                            if file_name.starts_with("temp") && file_name.ends_with("_input") {
                                if let Ok(s) = fs::read_to_string(hwmon_entry.path()) {
                                    if let Ok(val) = s.trim().parse::<u32>() {
                                        return Some(val / 1000);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        None
    }

    fn find_amd_hwmon_temps(&self, device_path: &Path) -> (Option<u32>, Option<u32>, Option<u32>) {
        let hwmon_dir = device_path.join("hwmon");
        let mut edge: Option<u32> = None;
        let mut junction: Option<u32> = None;
        let mut vram: Option<u32> = None;
        if let Ok(entries) = fs::read_dir(&hwmon_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                if let Ok(files) = fs::read_dir(&path) {
                    let mut unlabeled: Vec<(String, u32)> = Vec::new();
                    for f in files.flatten() {
                        let fname = f.file_name().to_string_lossy().into_owned();
                        let Some(idx) = fname
                            .strip_prefix("temp")
                            .and_then(|r| r.strip_suffix("_input"))
                        else {
                            continue;
                        };
                        if !idx.chars().all(|c| c.is_ascii_digit()) {
                            continue;
                        }
                        let Ok(s) = fs::read_to_string(f.path()) else {
                            continue;
                        };
                        let Ok(val) = s.trim().parse::<u32>() else {
                            continue;
                        };
                        let deg = val / 1000;
                        let label = fs::read_to_string(path.join(format!("temp{}_label", idx)))
                            .unwrap_or_default()
                            .trim()
                            .to_ascii_lowercase();
                        if label.contains("edge") {
                            edge = Some(deg);
                        } else if label.contains("junction") || label.contains("hotspot") {
                            junction = Some(deg);
                        } else if label.contains("mem") || label.contains("vram") {
                            vram = Some(deg);
                        } else if label.is_empty() {
                            unlabeled.push((idx.to_string(), deg));
                        }
                    }
                    for (idx, deg) in unlabeled {
                        match idx.as_str() {
                            "1" if edge.is_none() => edge = Some(deg),
                            "2" if junction.is_none() => junction = Some(deg),
                            "3" if vram.is_none() => vram = Some(deg),
                            _ => {}
                        }
                    }
                }
            }
        }
        (edge, junction, vram)
    }

    fn find_hwmon_fan(&self, device_path: &Path) -> (Option<u32>, Option<u32>) {
        let hwmon_dir = device_path.join("hwmon");
        let mut fan_rpm: Option<u32> = None;
        let mut fan_pct: Option<u32> = None;
        if let Ok(entries) = fs::read_dir(&hwmon_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                if fan_rpm.is_none() {
                    if let Ok(s) = fs::read_to_string(path.join("fan1_input")) {
                        fan_rpm = s.trim().parse::<u32>().ok();
                    }
                }
                if fan_pct.is_none() {
                    if let Ok(s) = fs::read_to_string(path.join("pwm1")) {
                        if let Ok(pwm) = s.trim().parse::<u32>() {
                            let pwm_max = fs::read_to_string(path.join("pwm1_max"))
                                .ok()
                                .and_then(|m| m.trim().parse::<u32>().ok())
                                .filter(|&m| m > 0)
                                .unwrap_or(255);
                            fan_pct = Some(((pwm.saturating_mul(100)) / pwm_max).min(100));
                        }
                    }
                }
            }
        }
        (fan_rpm, fan_pct)
    }

    fn find_hwmon_power(&self, device_path: &Path) -> Option<u32> {
        let hwmon_dir = device_path.join("hwmon");
        if let Ok(entries) = fs::read_dir(hwmon_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if let Ok(hwmon_entries) = fs::read_dir(&path) {
                        for hwmon_entry in hwmon_entries.flatten() {
                            let file_name = hwmon_entry.file_name().to_string_lossy().to_string();
                            if file_name.starts_with("power")
                                && (file_name.ends_with("_average")
                                    || file_name.ends_with("_input"))
                            {
                                if let Ok(s) = fs::read_to_string(hwmon_entry.path()) {
                                    if let Ok(val) = s.trim().parse::<u64>() {
                                        return Some((val / 1000) as u32);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        None
    }

    fn find_hwmon_energy_uj(&self, device_path: &Path) -> Option<u64> {
        let hwmon_dir = device_path.join("hwmon");
        if let Ok(entries) = fs::read_dir(hwmon_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if let Ok(s) = fs::read_to_string(path.join("energy1_input")) {
                        if let Ok(val) = s.trim().parse::<u64>() {
                            return Some(val);
                        }
                    }
                }
            }
        }
        None
    }

    fn find_hwmon_power_limit(&self, device_path: &Path) -> Option<u32> {
        let hwmon_dir = device_path.join("hwmon");
        if let Ok(entries) = fs::read_dir(hwmon_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if let Ok(hwmon_entries) = fs::read_dir(&path) {
                        for hwmon_entry in hwmon_entries.flatten() {
                            let file_name = hwmon_entry.file_name().to_string_lossy().to_string();
                            if file_name == "power1_cap" || file_name == "power1_max" {
                                if let Ok(s) = fs::read_to_string(hwmon_entry.path()) {
                                    if let Ok(val) = s.trim().parse::<u64>() {
                                        return Some((val / 1000) as u32);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        None
    }

    fn find_amd_throttling(&self, device_path: &Path) -> (Option<String>, bool) {
        let hwmon_dir = device_path.join("hwmon");
        let mut reasons = Vec::new();
        let mut throttled = false;

        if let Ok(entries) = fs::read_dir(&hwmon_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }

                for alarm in [
                    "temp1_crit_alarm",
                    "temp2_crit_alarm",
                    "temp3_crit_alarm",
                    "temp1_emergency_alarm",
                    "temp1_alarm",
                ] {
                    if let Ok(s) = fs::read_to_string(path.join(alarm)) {
                        if s.trim() == "1" {
                            reasons.push("Thermal");
                            throttled = true;
                            break;
                        }
                    }
                }

                if let Ok(s) = fs::read_to_string(path.join("power1_cap_alarm")) {
                    if s.trim() == "1" {
                        reasons.push("Power Cap");
                        throttled = true;
                    }
                }
            }
        }

        if throttled {
            (Some(reasons.join(", ")), true)
        } else {
            (Some("None".to_string()), false)
        }
    }

    fn find_intel_throttling(
        &self,
        card_path: &Path,
        device_path: &Path,
    ) -> (Option<String>, bool) {
        let mut reasons = Vec::new();
        let mut throttled = false;

        let check_dirs = [
            device_path.join("tile0/gt0/freq0/throttle"),
            card_path.join("gt/gt0"),
            card_path.join("gt"),
            device_path.join("gt/gt0"),
            device_path.join("gt"),
        ];

        let flags = [
            ("throttle_reason_thermal", "reason_thermal", "Thermal"),
            ("throttle_reason_prochot", "reason_prochot", "PROCHOT"),
            ("throttle_reason_pl1", "reason_pl1", "Power PL1"),
            ("throttle_reason_pl2", "reason_pl2", "Power PL2"),
            ("throttle_reason_pl4", "reason_pl4", "Power PL4"),
            ("throttle_reason_ratl", "reason_ratl", "RATL"),
            ("throttle_reason_vr_tdc", "reason_vr_tdc", "VR TDC"),
            (
                "throttle_reason_vr_thermalert",
                "reason_vr_thermalert",
                "VR Thermal",
            ),
        ];

        for dir in &check_dirs {
            if !dir.is_dir() {
                continue;
            }
            for (i915_file, xe_file, label) in flags {
                let hit = fs::read_to_string(dir.join(i915_file))
                    .or_else(|_| fs::read_to_string(dir.join(xe_file)))
                    .map(|s| s.trim() == "1")
                    .unwrap_or(false);
                if hit {
                    reasons.push(label);
                    throttled = true;
                }
            }
            let status_hit = fs::read_to_string(dir.join("throttle_reason_status"))
                .or_else(|_| fs::read_to_string(dir.join("status")))
                .map(|s| s.trim() == "1")
                .unwrap_or(false);
            if status_hit && reasons.is_empty() {
                reasons.push("Throttled");
                throttled = true;
            }
            if throttled {
                break;
            }
        }

        if throttled {
            (Some(reasons.join(", ")), true)
        } else {
            (Some("None".to_string()), false)
        }
    }

    pub fn get_primary_gpu_utilization(&self, gpus: &[GpuInfo]) -> Option<u32> {
        if gpus.is_empty() {
            None
        } else {
            Some(gpus.iter().map(|g| g.utilization).max().unwrap_or(0))
        }
    }

    pub fn update_gpu_history(&mut self, gpus: &[GpuInfo], max_history: usize) {
        let utilizations: Vec<u32> = gpus.iter().map(|g| g.utilization).collect();
        let memory_usage: Vec<u32> = gpus
            .iter()
            .map(|g| {
                if g.memory_total > 0 {
                    ((g.memory_used as f64 / g.memory_total as f64) * 100.0) as u32
                } else {
                    0
                }
            })
            .collect();

        self.gpu_history.push_back(utilizations);
        self.gpu_memory_history.push_back(memory_usage);

        while self.gpu_history.len() > max_history {
            self.gpu_history.pop_front();
        }
        while self.gpu_memory_history.len() > max_history {
            self.gpu_memory_history.pop_front();
        }
    }

    pub fn is_available(&self) -> bool {
        true
    }
}

fn read_nonempty_trimmed<P: AsRef<Path>>(path: P) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn read_first_positive_u32(paths: &[std::path::PathBuf]) -> Option<u32> {
    for p in paths {
        if let Ok(s) = fs::read_to_string(p) {
            if let Ok(val) = s.trim().parse::<u32>() {
                if val > 0 {
                    return Some(val);
                }
            }
        }
    }
    None
}

fn read_first_u64(paths: &[std::path::PathBuf]) -> Option<u64> {
    for p in paths {
        if let Ok(s) = fs::read_to_string(p) {
            if let Ok(val) = s.trim().parse::<u64>() {
                return Some(val);
            }
        }
    }
    None
}

fn read_uevent_field(device_path: &Path, key: &str) -> Option<String> {
    let content = fs::read_to_string(device_path.join("uevent")).ok()?;
    for line in content.lines() {
        if let Some((k, v)) = line.split_once('=') {
            if k.trim() == key {
                let val = v.trim();
                if !val.is_empty() {
                    return Some(val.to_string());
                }
            }
        }
    }
    None
}

fn read_intel_rapl_uncore_energy_uj() -> Option<u64> {
    let base = Path::new("/sys/class/powercap");
    let entries = fs::read_dir(base).ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with("intel-rapl:0:") {
            continue;
        }
        let path = entry.path();
        if let Ok(domain) = fs::read_to_string(path.join("name")) {
            if domain.trim() == "uncore" {
                if let Ok(s) = fs::read_to_string(path.join("energy_uj")) {
                    if let Ok(val) = s.trim().parse::<u64>() {
                        return Some(val);
                    }
                }
            }
        }
    }
    None
}

pub fn is_pci_device_suspended(device_path: &Path) -> bool {
    fs::read_to_string(device_path.join("power/runtime_status"))
        .map(|s| s.trim() == "suspended")
        .unwrap_or(false)
}

pub fn compute_idle_residency_utilization(prev_ms: u64, curr_ms: u64, elapsed_ms: f64) -> u32 {
    if elapsed_ms <= 0.0 {
        return 0;
    }
    let idle_delta = curr_ms.saturating_sub(prev_ms) as f64;
    let idle_frac = (idle_delta / elapsed_ms).clamp(0.0, 1.0);
    ((1.0 - idle_frac) * 100.0).round() as u32
}

pub fn parse_amd_dpm_clocks(content: &str) -> (Option<u32>, Option<u32>) {
    let mut active = None;
    let mut max_mhz: Option<u32> = None;
    for line in content.lines() {
        let is_active = line.contains('*');
        for part in line.split_whitespace() {
            let trimmed = part.trim_end_matches('*');
            let num_str =
                if trimmed.len() > 3 && trimmed[trimmed.len() - 3..].eq_ignore_ascii_case("mhz") {
                    &trimmed[..trimmed.len() - 3]
                } else {
                    continue;
                };
            if let Ok(mhz) = num_str.parse::<u32>() {
                max_mhz = Some(max_mhz.map_or(mhz, |cur| cur.max(mhz)));
                if is_active {
                    active = Some(mhz);
                }
            }
        }
    }
    (active, max_mhz)
}

pub fn parse_amd_power_profile(content: &str) -> Option<String> {
    for line in content.lines() {
        if let Some((prefix, _)) = line.split_once('*') {
            let mut parts = prefix.split_whitespace();
            let _idx = parts.next();
            if let Some(name) = parts.next() {
                if !name.is_empty() {
                    return Some(name.trim_end_matches(':').to_string());
                }
            }
        }
    }
    None
}

pub fn parse_pci_link_speed_from_str(s: &str) -> Option<u32> {
    let s = s.trim();
    if s.contains("GT/s") {
        if s.contains("2.5") {
            Some(1)
        } else if s.contains("5.0") {
            Some(2)
        } else if s.contains("8.0") {
            Some(3)
        } else if s.contains("16.0") {
            Some(4)
        } else if s.contains("32.0") {
            Some(5)
        } else if s.contains("64.0") {
            Some(6)
        } else {
            None
        }
    } else {
        s.parse::<u32>().ok()
    }
}

pub fn parse_nvidia_throttle_mask(mask: u64) -> (Option<String>, bool) {
    let mut reasons = Vec::new();

    let has_hw_thermal = (mask & 0x0040) != 0;
    let has_sw_thermal = (mask & 0x0020) != 0;
    let has_sw_power_cap = (mask & 0x0004) != 0;
    let has_hw_power_brake = (mask & 0x0080) != 0;
    let has_hw_slowdown = (mask & 0x0008) != 0;

    if has_hw_thermal {
        reasons.push("HW Thermal");
    } else if has_sw_thermal {
        reasons.push("SW Thermal");
    }

    if has_sw_power_cap {
        reasons.push("Power Cap");
    }
    if has_hw_power_brake {
        reasons.push("Power Brake");
    }

    if has_hw_slowdown && !has_hw_thermal && !has_sw_thermal && !has_hw_power_brake {
        reasons.push("HW Slowdown");
    }

    let is_throttling = has_hw_thermal
        || has_sw_thermal
        || has_sw_power_cap
        || has_hw_power_brake
        || has_hw_slowdown;

    if reasons.is_empty() {
        if (mask & 0x0001) != 0 {
            (Some("Idle".to_string()), false)
        } else if mask == 0 {
            (Some("None".to_string()), false)
        } else {
            (Some("Normal".to_string()), false)
        }
    } else {
        (Some(reasons.join(", ")), is_throttling)
    }
}

fn parse_nvidia_rounded_u32(raw: &str) -> Option<u32> {
    let s = raw.trim();
    if s.is_empty() || s == "[N/A]" || s == "N/A" || s == "[Not Supported]" {
        return None;
    }
    if let Ok(v) = s.parse::<u32>() {
        return Some(v);
    }
    let v = s.parse::<f32>().ok()?;
    if v.is_finite() && v >= 0.0 {
        Some(v.round() as u32)
    } else {
        None
    }
}

fn parse_nvidia_opt_str(raw: Option<&&str>) -> Option<String> {
    let s = raw?.trim();
    if s.is_empty() || s == "[N/A]" || s == "N/A" || s == "[Not Supported]" {
        None
    } else {
        Some(s.to_string())
    }
}

fn parse_nvidia_opt_power_mw(raw: Option<&&str>) -> Option<u32> {
    let s = raw?.trim();
    if s.is_empty() || s == "[N/A]" || s == "N/A" || s == "[Not Supported]" {
        return None;
    }
    s.parse::<f32>()
        .ok()
        .filter(|w| w.is_finite() && *w >= 0.0)
        .map(|w| (w * 1000.0) as u32)
}

pub fn parse_nvidia_smi_line(line: &str) -> Option<GpuInfo> {
    let parts: Vec<&str> = line.split(", ").collect();
    if parts.len() < 13 {
        return None;
    }

    let name = parts[0].trim().to_string();
    let utilization = parse_nvidia_rounded_u32(parts[1]).unwrap_or(0);
    let mem_util = parse_nvidia_rounded_u32(parts[2]);
    let memory_used = parts[3].trim().parse::<u64>().unwrap_or(0) * 1024 * 1024;
    let memory_total = parts[4].trim().parse::<u64>().unwrap_or(0) * 1024 * 1024;
    let temperature = parse_nvidia_rounded_u32(parts[5]);
    let mem_temp = parse_nvidia_rounded_u32(parts[6]);
    let raw_power_usage = parse_nvidia_opt_power_mw(parts.get(7)).unwrap_or(0);
    let graphics_clock = parse_nvidia_rounded_u32(parts[8]).unwrap_or(0);
    let memory_clock = parse_nvidia_rounded_u32(parts[9]).unwrap_or(0);
    let fan_speed = parse_nvidia_rounded_u32(parts[10]);
    let driver_version = parts.get(11).unwrap_or(&"Unknown").trim().to_string();
    let pci_link_gen = parts.get(12).and_then(|s| parse_nvidia_rounded_u32(s));
    let pci_link_width = parts.get(13).and_then(|s| parse_nvidia_rounded_u32(s));

    let power_limit = parse_nvidia_opt_power_mw(parts.get(14))
        .or_else(|| parse_nvidia_opt_power_mw(parts.get(22)));

    let power_usage = if raw_power_usage > 2_000_000
        || power_limit.is_some_and(|l| l > 0 && raw_power_usage > l.saturating_mul(3))
    {
        0
    } else {
        raw_power_usage
    };

    let pci_link_gen_max = parts.get(15).and_then(|s| parse_nvidia_rounded_u32(s));
    let pci_link_width_max = parts.get(16).and_then(|s| parse_nvidia_rounded_u32(s));

    let (throttle_reasons, is_throttling) = if let Some(raw) = parts.get(17) {
        let s = raw.trim();
        if s == "[N/A]" || s == "N/A" || s == "[Not Supported]" {
            (None, false)
        } else {
            let hex_str = s.trim_start_matches("0x").trim_start_matches("0X");
            if let Ok(mask) = u64::from_str_radix(hex_str, 16) {
                parse_nvidia_throttle_mask(mask)
            } else {
                (None, false)
            }
        }
    } else {
        (None, false)
    };

    let pstate = parse_nvidia_opt_str(parts.get(18));
    let max_graphics_clock = parts.get(19).and_then(|s| parse_nvidia_rounded_u32(s));
    let max_memory_clock = parts.get(20).and_then(|s| parse_nvidia_rounded_u32(s));
    let pci_bus_id = parts.get(21).and_then(|s| nvml::normalize_pci_bus_id(s));

    Some(GpuInfo {
        name,
        brand: "NVIDIA".to_string(),
        utilization,
        memory_utilization: mem_util,
        memory_used,
        memory_total,
        temperature,
        memory_temperature: mem_temp,
        junction_temp: None,
        power_usage,
        graphics_clock,
        memory_clock,
        max_graphics_clock,
        max_memory_clock,
        encoder_utilization: None,
        decoder_utilization: None,
        pcie_tx_kbps: None,
        pcie_rx_kbps: None,
        voltage_mv: None,
        gtt_used: None,
        gtt_total: None,
        pstate,
        pci_bus_id,
        runtime_suspended: false,
        fan_speed,
        fan_rpm: None,
        pci_link_gen,
        pci_link_width,
        pci_link_gen_max,
        pci_link_width_max,
        power_limit,
        throttle_reasons,
        is_throttling,
        driver_version,
        utilization_history: Vec::new(),
        memory_history: Vec::new(),
        gpu_processes: Vec::new(),
    })
}

pub type PmonGpuEntry = (Vec<GpuProcessInfo>, Option<u32>, Option<u32>);

pub fn parse_nvidia_pmon_output(stdout: &str) -> HashMap<usize, PmonGpuEntry> {
    let mut gpu_col = None;
    let mut pid_col = None;
    let mut type_col = None;
    let mut enc_col = None;
    let mut dec_col = None;
    let mut fb_col = None;
    let mut cmd_col = None;

    let mut result: HashMap<usize, PmonGpuEntry> = HashMap::new();

    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix('#') {
            let cols: Vec<&str> = rest.split_whitespace().collect();
            if cols.contains(&"gpu") && cols.contains(&"pid") {
                for (i, c) in cols.iter().enumerate() {
                    match *c {
                        "gpu" => gpu_col = Some(i),
                        "pid" => pid_col = Some(i),
                        "type" => type_col = Some(i),
                        "enc" => enc_col = Some(i),
                        "dec" => dec_col = Some(i),
                        "fb" => fb_col = Some(i),
                        "command" => cmd_col = Some(i),
                        _ => {}
                    }
                }
            }
            continue;
        }
        let (Some(gi), Some(pi)) = (gpu_col, pid_col) else {
            continue;
        };
        let cols: Vec<&str> = trimmed.split_whitespace().collect();
        let (Some(gpu_s), Some(pid_s)) = (cols.get(gi), cols.get(pi)) else {
            continue;
        };
        if *pid_s == "-" {
            continue;
        }
        let (Ok(gpu_idx), Ok(pid)) = (gpu_s.parse::<usize>(), pid_s.parse::<u32>()) else {
            continue;
        };
        let kind = type_col
            .and_then(|i| cols.get(i))
            .filter(|s| **s != "-")
            .map(|s| s.to_string())
            .unwrap_or_else(|| "G".to_string());
        let vram_bytes = fb_col
            .and_then(|i| cols.get(i))
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0)
            .saturating_mul(1024 * 1024);
        let name = cmd_col
            .and_then(|i| cols.get(i))
            .filter(|s| **s != "-")
            .map(|s| s.to_string())
            .unwrap_or_else(|| nvml::read_proc_comm(pid));
        let enc = enc_col
            .and_then(|i| cols.get(i))
            .and_then(|s| s.parse::<u32>().ok());
        let dec = dec_col
            .and_then(|i| cols.get(i))
            .and_then(|s| s.parse::<u32>().ok());

        let entry = result
            .entry(gpu_idx)
            .or_insert_with(|| (Vec::new(), None, None));
        entry.0.push(GpuProcessInfo {
            pid,
            name,
            vram_bytes,
            gtt_bytes: 0,
            kind,
        });
        if let Some(e) = enc {
            entry.1 = Some(entry.1.unwrap_or(0).saturating_add(e).min(100));
        }
        if let Some(d) = dec {
            entry.2 = Some(entry.2.unwrap_or(0).saturating_add(d).min(100));
        }
    }

    for (procs, _, _) in result.values_mut() {
        procs.sort_by(|a, b| {
            b.vram_bytes
                .cmp(&a.vram_bytes)
                .then_with(|| a.pid.cmp(&b.pid))
        });
    }

    result
}

pub fn compute_client_engine_deltas(
    prev_map: &nvml::DrmClientEngines,
    curr_map: &nvml::DrmClientEngines,
    elapsed_ns: f64,
) -> (Option<u32>, Option<u32>, Option<u32>) {
    if elapsed_ns <= 1_000_000.0 {
        return (None, None, None);
    }

    let mut overall_ns = 0u64;
    let mut has_overall = false;
    let mut enc_ns = 0u64;
    let mut has_enc = false;
    let mut dec_ns = 0u64;
    let mut has_dec = false;

    for (client_key, curr_engines) in curr_map {
        let Some(prev_engines) = prev_map.get(client_key) else {
            continue;
        };
        for (eng, &curr) in curr_engines {
            let Some(&prev_val) = prev_engines.get(eng) else {
                continue;
            };
            if curr < prev_val {
                continue;
            }
            let delta = curr - prev_val;
            let lower = eng.to_ascii_lowercase();
            if lower.contains("vcn_enc") || lower.contains("enc") {
                enc_ns = enc_ns.saturating_add(delta);
                has_enc = true;
            } else if lower.contains("vcn_dec")
                || lower.contains("dec")
                || lower.contains("video")
                || lower.contains("vcs")
            {
                dec_ns = dec_ns.saturating_add(delta);
                has_dec = true;
            } else if lower.contains("render")
                || lower.contains("gfx")
                || lower.contains("3d")
                || lower.contains("rcs")
                || lower.contains("compute")
                || lower.contains("ccs")
            {
                overall_ns = overall_ns.saturating_add(delta);
                has_overall = true;
            }
        }
    }

    let to_pct = |delta: u64| -> u32 {
        ((delta as f64 / elapsed_ns) * 100.0)
            .clamp(0.0, 100.0)
            .round() as u32
    };

    (
        has_overall.then(|| to_pct(overall_ns)),
        has_enc.then(|| to_pct(enc_ns)),
        has_dec.then(|| to_pct(dec_ns)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_pci_link_speed() {
        assert_eq!(parse_pci_link_speed_from_str("2.5 GT/s PCIe"), Some(1));
        assert_eq!(parse_pci_link_speed_from_str("5.0 GT/s PCIe"), Some(2));
        assert_eq!(parse_pci_link_speed_from_str("8.0 GT/s PCIe"), Some(3));
        assert_eq!(parse_pci_link_speed_from_str("16.0 GT/s PCIe"), Some(4));
        assert_eq!(parse_pci_link_speed_from_str("32.0 GT/s PCIe"), Some(5));
        assert_eq!(parse_pci_link_speed_from_str("64.0 GT/s PCIe"), Some(6));
        assert_eq!(parse_pci_link_speed_from_str("unknown"), None);
    }

    #[test]
    fn test_parse_nvidia_throttle_mask() {
        let (reason, throttling) = parse_nvidia_throttle_mask(0x1);
        assert_eq!(reason.as_deref(), Some("Idle"));
        assert!(!throttling);

        let (reason, throttling) = parse_nvidia_throttle_mask(0x0);
        assert_eq!(reason.as_deref(), Some("None"));
        assert!(!throttling);

        let (reason, throttling) = parse_nvidia_throttle_mask(0x4);
        assert_eq!(reason.as_deref(), Some("Power Cap"));
        assert!(throttling);

        let (reason, throttling) = parse_nvidia_throttle_mask(0x40);
        assert_eq!(reason.as_deref(), Some("HW Thermal"));
        assert!(throttling);

        let (reason, throttling) = parse_nvidia_throttle_mask(0x24);
        assert_eq!(reason.as_deref(), Some("SW Thermal, Power Cap"));
        assert!(throttling);
    }

    #[test]
    fn test_parse_nvidia_smi_line() {
        let line = "NVIDIA GeForce RTX 4090, 42, 18, 2048, 24564, 55, 60, 120.50, 1800, 10500, 35, 550.54.14, 4, 16, 450.00, 4, 16, 0x0000000000000004";
        let gpu = parse_nvidia_smi_line(line).expect("parse failed");
        assert_eq!(gpu.name, "NVIDIA GeForce RTX 4090");
        assert_eq!(gpu.brand, "NVIDIA");
        assert_eq!(gpu.utilization, 42);
        assert_eq!(gpu.memory_utilization, Some(18));
        assert_eq!(gpu.memory_used, 2048 * 1024 * 1024);
        assert_eq!(gpu.memory_total, 24564 * 1024 * 1024);
        assert_eq!(gpu.temperature, Some(55));
        assert_eq!(gpu.memory_temperature, Some(60));
        assert_eq!(gpu.power_usage, 120500);
        assert_eq!(gpu.graphics_clock, 1800);
        assert_eq!(gpu.memory_clock, 10500);
        assert_eq!(gpu.fan_speed, Some(35));
        assert_eq!(gpu.driver_version, "550.54.14");
        assert_eq!(gpu.pci_link_gen, Some(4));
        assert_eq!(gpu.pci_link_width, Some(16));
        assert_eq!(gpu.power_limit, Some(450000));
        assert_eq!(gpu.pci_link_gen_max, Some(4));
        assert_eq!(gpu.pci_link_width_max, Some(16));
        assert_eq!(gpu.throttle_reasons.as_deref(), Some("Power Cap"));
        assert!(gpu.is_throttling);
    }

    #[test]
    fn test_parse_nvidia_smi_line_with_na() {
        let line = "NVIDIA GeForce RTX 4060 Laptop GPU, 0, 0, 15, 8188, 44, N/A, 15.91, 2250, 7825, [N/A], 580.178.04, 4, 8, [N/A], 4, 8, 0x0000000000000001";
        let gpu = parse_nvidia_smi_line(line).expect("parse failed");
        assert_eq!(gpu.name, "NVIDIA GeForce RTX 4060 Laptop GPU");
        assert_eq!(gpu.power_limit, None);
        assert_eq!(gpu.pci_link_gen, Some(4));
        assert_eq!(gpu.pci_link_width, Some(8));
        assert_eq!(gpu.pci_link_gen_max, Some(4));
        assert_eq!(gpu.pci_link_width_max, Some(8));
        assert_eq!(gpu.throttle_reasons.as_deref(), Some("Idle"));
        assert!(!gpu.is_throttling);
    }

    #[test]
    fn test_parse_nvidia_smi_line_with_float_temps() {
        let line = "NVIDIA GeForce RTX 4060 Laptop GPU, 0, 0, 11, 8188, 31.67, 60.4, 14.94, 2250, 7825, [N/A], 620.73.04, 4, 8, [N/A], 4, 8, 0x0000000000000001";
        let gpu = parse_nvidia_smi_line(line).expect("parse failed");
        assert_eq!(gpu.temperature, Some(32));
        assert_eq!(gpu.memory_temperature, Some(60));
        assert_eq!(gpu.power_usage, 14940);
        assert_eq!(gpu.driver_version, "620.73.04");
        assert_eq!(gpu.fan_speed, None);
        assert_eq!(parse_nvidia_rounded_u32("-5.0"), None);
        assert_eq!(parse_nvidia_rounded_u32("NaN"), None);
        assert_eq!(parse_nvidia_rounded_u32("inf"), None);
    }

    #[test]
    fn test_parse_nvidia_smi_extended_and_spike_guard() {
        let line = "NVIDIA GeForce RTX 4060 Laptop GPU, 0, 0, 11, 8188, 32.88, N/A, 590.01, 1380, 7825, [N/A], 620.73.04, 4, 8, [N/A], 4, 8, 0x0000000000000001, P0, 3105, 7825, 00000000:01:00.0, 80.00";
        let gpu = parse_nvidia_smi_line(line).expect("parse failed");
        assert_eq!(gpu.temperature, Some(33));
        assert_eq!(gpu.power_limit, Some(80000));
        assert_eq!(gpu.power_usage, 0);
        assert_eq!(gpu.pstate.as_deref(), Some("P0"));
        assert_eq!(gpu.max_graphics_clock, Some(3105));
        assert_eq!(gpu.max_memory_clock, Some(7825));
        assert_eq!(gpu.pci_bus_id.as_deref(), Some("0000:01:00.0"));
    }

    #[test]
    fn test_parse_nvidia_pmon_output() {
        let pmon = "\
# gpu         pid   type     sm    mem    enc    dec    jpg    ofa     fb   ccpm    command
# Idx           #    C/G      %      %      %      %      %      %     MB     MB    name
    0        1234     G       5      2     10     25      -      -    512      -    blender
    0        5678     C      12      4      0      0      -      -   1024      -    python3
    1           -     -       -      -      -      -      -      -      -      -    -
";
        let map = parse_nvidia_pmon_output(pmon);
        let (procs, enc, dec) = map.get(&0).expect("gpu 0 missing");
        assert_eq!(procs.len(), 2);
        assert_eq!(procs[0].pid, 5678);
        assert_eq!(procs[0].name, "python3");
        assert_eq!(procs[0].kind, "C");
        assert_eq!(procs[0].vram_bytes, 1024 * 1024 * 1024);
        assert_eq!(procs[1].pid, 1234);
        assert_eq!(*enc, Some(10));
        assert_eq!(*dec, Some(25));
        assert!(!map.contains_key(&1));
    }

    #[test]
    fn test_amd_sysfs_synthetic() {
        let dir = std::env::temp_dir().join(format!("puls_amd_test_{}", std::process::id()));
        let hw0 = dir.join("hwmon/hwmon0");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&hw0).unwrap();

        fs::write(dir.join("device"), "0x744c\n").unwrap();
        fs::write(
            dir.join("uevent"),
            "DRIVER=amdgpu\nPCI_SLOT_NAME=0000:03:00.0\n",
        )
        .unwrap();
        fs::write(dir.join("gpu_busy_percent"), "65\n").unwrap();
        fs::write(dir.join("mem_info_vram_total"), "21474836480\n").unwrap();
        fs::write(dir.join("mem_info_vram_used"), "4294967296\n").unwrap();
        fs::write(dir.join("mem_info_gtt_total"), "17179869184\n").unwrap();
        fs::write(dir.join("mem_info_gtt_used"), "536870912\n").unwrap();
        fs::write(
            dir.join("pp_dpm_sclk"),
            "0: 500Mhz\n1: 1800MHz *\n2: 2500MHz\n",
        )
        .unwrap();
        fs::write(dir.join("pp_dpm_mclk"), "0: 96Mhz\n1: 1249Mhz *\n").unwrap();
        fs::write(dir.join("power_dpm_force_performance_level"), "auto\n").unwrap();
        fs::write(
            dir.join("pp_power_profile_mode"),
            "NUM MODE_NAME\n0 BOOTUP_DEFAULT\n1 3D_FULL_SCREEN *:\n",
        )
        .unwrap();
        fs::write(dir.join("vcn_busy_percent"), "18\n").unwrap();

        fs::write(hw0.join("temp1_label"), "junction\n").unwrap();
        fs::write(hw0.join("temp1_input"), "78000\n").unwrap();
        fs::write(hw0.join("temp2_label"), "mem\n").unwrap();
        fs::write(hw0.join("temp2_input"), "72000\n").unwrap();
        fs::write(hw0.join("temp3_label"), "edge\n").unwrap();
        fs::write(hw0.join("temp3_input"), "61000\n").unwrap();
        fs::write(hw0.join("in0_label"), "vddgfx\n").unwrap();
        fs::write(hw0.join("in0_input"), "975\n").unwrap();
        fs::write(hw0.join("pwm1"), "100\n").unwrap();
        fs::write(hw0.join("pwm1_max"), "200\n").unwrap();
        fs::write(hw0.join("power1_average"), "145000000\n").unwrap();
        fs::write(hw0.join("power1_cap"), "300000000\n").unwrap();

        let mut monitor = GpuMonitor::new();
        let gpu = monitor
            .parse_amd_gpu(&dir, "card99", true, true)
            .expect("amd parse failed");
        assert_eq!(gpu.temperature, Some(61));
        assert_eq!(gpu.junction_temp, Some(78));
        assert_eq!(gpu.memory_temperature, Some(72));
        assert_eq!(gpu.graphics_clock, 1800);
        assert_eq!(gpu.max_graphics_clock, Some(2500));
        assert_eq!(gpu.memory_clock, 1249);
        assert_eq!(gpu.max_memory_clock, Some(1249));
        assert_eq!(gpu.pstate.as_deref(), Some("auto (3D_FULL_SCREEN)"));
        assert_eq!(gpu.voltage_mv, Some(975));
        assert_eq!(gpu.fan_speed, Some(50));
        assert_eq!(gpu.power_usage, 145_000);
        assert_eq!(gpu.power_limit, Some(300_000));
        assert_eq!(gpu.gtt_total, Some(17_179_869_184));
        assert_eq!(gpu.gtt_used, Some(536_870_912));
        assert_eq!(gpu.decoder_utilization, Some(18));
        assert_eq!(gpu.pci_bus_id.as_deref(), Some("0000:03:00.0"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_intel_i915_and_xe_sysfs_synthetic() {
        assert_eq!(compute_idle_residency_utilization(1000, 1700, 1000.0), 30);
        assert_eq!(compute_idle_residency_utilization(1000, 1000, 1000.0), 100);
        assert_eq!(compute_idle_residency_utilization(1000, 2500, 1000.0), 0);

        let dir = std::env::temp_dir().join(format!("puls_xe_test_{}", std::process::id()));
        let card = dir.join("card98");
        let dev = card.join("device");
        let freq0 = dev.join("tile0/gt0/freq0");
        let throttle = freq0.join("throttle");
        let vram0 = dev.join("tile0/memory_region/vram0");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&throttle).unwrap();
        fs::create_dir_all(&vram0).unwrap();

        fs::write(dev.join("device"), "0x56a0\n").unwrap();
        fs::write(
            dev.join("uevent"),
            "DRIVER=xe\nPCI_SLOT_NAME=0000:04:00.0\n",
        )
        .unwrap();
        fs::write(freq0.join("act_freq"), "1200\n").unwrap();
        fs::write(freq0.join("max_freq"), "2400\n").unwrap();
        fs::write(throttle.join("reason_ratl"), "1\n").unwrap();
        fs::write(vram0.join("total"), "17179869184\n").unwrap();
        fs::write(vram0.join("used"), "1073741824\n").unwrap();

        let mut monitor = GpuMonitor::new();
        let gpu = monitor
            .parse_intel_gpu(&card, &dev, "card98", true, true)
            .expect("xe parse failed");
        assert_eq!(gpu.driver_version, "xe");
        assert_eq!(gpu.graphics_clock, 1200);
        assert_eq!(gpu.max_graphics_clock, Some(2400));
        assert_eq!(gpu.memory_clock, 0);
        assert_eq!(gpu.memory_total, 17_179_869_184);
        assert_eq!(gpu.memory_used, 1_073_741_824);
        assert_eq!(gpu.temperature, None);
        assert!(gpu.is_throttling);
        assert_eq!(gpu.throttle_reasons.as_deref(), Some("RATL"));
        assert_eq!(gpu.pci_bus_id.as_deref(), Some("0000:04:00.0"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_drm_engine_per_client_delta_handles_exit_and_idle() {
        let mut prev: nvml::DrmClientEngines = HashMap::new();
        let mut curr: nvml::DrmClientEngines = HashMap::new();

        let mut c1_prev = HashMap::new();
        c1_prev.insert("render".to_string(), 1_000_000_000u64);
        c1_prev.insert("video".to_string(), 500_000_000u64);
        prev.insert((100, "1".to_string()), c1_prev);

        let mut c_exit = HashMap::new();
        c_exit.insert("render".to_string(), 9_000_000_000u64);
        prev.insert((200, "2".to_string()), c_exit);

        let mut c1_curr = HashMap::new();
        c1_curr.insert("render".to_string(), 1_250_000_000u64);
        c1_curr.insert("video".to_string(), 500_000_000u64);
        curr.insert((100, "1".to_string()), c1_curr);

        let mut c_new = HashMap::new();
        c_new.insert("render".to_string(), 5_000_000_000u64);
        curr.insert((300, "3".to_string()), c_new);

        let (util, enc, dec) = compute_client_engine_deltas(&prev, &curr, 1_000_000_000.0);
        assert_eq!(util, Some(25));
        assert_eq!(enc, None);
        assert_eq!(dec, Some(0));

        let (idle_util, _, _) = compute_client_engine_deltas(&curr, &curr, 1_000_000_000.0);
        assert_eq!(idle_util, Some(0));
    }

    #[test]
    fn test_gpu_monitor_query() {
        let mut monitor = GpuMonitor::new();
        if let Ok(gpus) = monitor.get_gpu_info(true, true) {
            for gpu in gpus {
                assert!(!gpu.name.is_empty());
                assert!(!gpu.brand.is_empty());
            }
        }
    }
}
