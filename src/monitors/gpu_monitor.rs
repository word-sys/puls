use crate::sys::nvml::{self, NvmlClient};
use crate::types::GpuInfo;
use std::collections::VecDeque;
use std::fs;
use std::path::Path;
use std::process::Command;

pub struct GpuMonitor {
    gpu_history: VecDeque<Vec<u32>>,
    gpu_memory_history: VecDeque<Vec<u32>>,
    nvml: Option<NvmlClient>,
    nvidia_cache: Vec<GpuInfo>,
    last_nvidia_update: Option<std::time::Instant>,
}

impl GpuMonitor {
    pub fn new() -> Self {
        Self {
            gpu_history: VecDeque::new(),
            gpu_memory_history: VecDeque::new(),
            nvml: NvmlClient::open(),
            nvidia_cache: Vec::new(),
            last_nvidia_update: None,
        }
    }

    pub fn get_gpu_info(&mut self) -> Result<Vec<GpuInfo>, String> {
        let mut gpus = Vec::new();
        let mut errors = Vec::new();

        match self.get_nvidia_gpus() {
            Ok(mut nvidia_gpus) => gpus.append(&mut nvidia_gpus),
            Err(e) => errors.push(format!("NVIDIA: {}", e)),
        }

        match self.get_drm_gpus() {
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

    fn get_nvidia_gpus(&mut self) -> Result<Vec<GpuInfo>, String> {
        if let Some(ref client) = self.nvml {
            if let Ok(gpus) = client.query_gpus() {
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
            .arg("--query-gpu=name,utilization.gpu,utilization.memory,memory.used,memory.total,temperature.gpu,temperature.memory,power.draw,clocks.gr,clocks.mem,fan.speed,driver_version,pcie.link.gen.current,pcie.link.width.current,power.limit,pcie.link.gen.max,pcie.link.width.max,clocks_throttle_reasons.active")
            .arg("--format=csv,noheader,nounits")
            .output();

        let output = match output {
            Ok(o) => o,
            Err(_) => return Err("nvidia-smi not found".to_string()),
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

        self.nvidia_cache = gpus.clone();
        self.last_nvidia_update = Some(std::time::Instant::now());
        Ok(gpus)
    }

    fn get_drm_gpus(&self) -> Result<Vec<GpuInfo>, String> {
        let mut gpus = Vec::new();
        let drm_path = Path::new("/sys/class/drm");

        if !drm_path.exists() {
            return Err("/sys/class/drm not found".to_string());
        }

        for entry in fs::read_dir(drm_path).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();

            if name.starts_with("card")
                && !name.contains("-")
                && name.chars().skip(4).all(|c| c.is_numeric())
            {
                let device_path = path.join("device");

                if let Ok(vendor_str) = fs::read_to_string(device_path.join("vendor")) {
                    let vendor_id = vendor_str.trim();
                    if vendor_id == "0x1002" {
                        if let Ok(gpu) = self.parse_amd_gpu(&device_path, &name) {
                            gpus.push(gpu);
                        }
                    } else if vendor_id == "0x8086" {
                        if let Ok(gpu) = self.parse_intel_gpu(&path, &device_path, &name) {
                            gpus.push(gpu);
                        }
                    }
                }
            }
        }

        Ok(gpus)
    }

    fn parse_amd_gpu(&self, device_path: &Path, card_name: &str) -> Result<GpuInfo, String> {
        let name = fs::read_to_string(device_path.join("product_name"))
            .or_else(|_| fs::read_to_string(device_path.join("product_number")))
            .or_else(|_| fs::read_to_string(device_path.join("device")))
            .unwrap_or_else(|_| format!("AMD GPU ({})", card_name))
            .trim()
            .to_string();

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
        let temperature = self.find_hwmon_temp(device_path).unwrap_or(0);
        let power_usage = self.find_hwmon_power(device_path).unwrap_or(0);

        let mut graphics_clock = self.read_amd_clock(device_path, "pp_dpm_sclk").unwrap_or(0);
        if graphics_clock == 0 {
            graphics_clock = self
                .find_hwmon_clock(device_path, "freq1_input")
                .unwrap_or(0);
        }

        let mut memory_clock = self.read_amd_clock(device_path, "pp_dpm_mclk").unwrap_or(0);
        if memory_clock == 0 {
            memory_clock = self
                .find_hwmon_clock(device_path, "freq2_input")
                .unwrap_or(0);
        }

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
        let temperature = edge_temp.unwrap_or(temperature);
        let memory_temperature = vram_temp;
        let vram_temp_val = junction_temp;

        let driver_ver = fs::read_to_string(device_path.join("driver_version"))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| "amdgpu".to_string());

        Ok(GpuInfo {
            name,
            brand: "AMD".to_string(),
            utilization,
            memory_utilization,
            memory_used,
            memory_total,
            temperature,
            memory_temperature,
            vram_temp: vram_temp_val,
            power_usage,
            graphics_clock,
            memory_clock,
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
            gpu_processes: nvml::scan_drm_gpu_processes("amdgpu"),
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

        (used, total)
    }

    fn read_amd_clock(&self, device_path: &Path, file_name: &str) -> Option<u32> {
        if let Ok(content) = fs::read_to_string(device_path.join(file_name)) {
            for line in content.lines() {
                if line.contains('*') {
                    for part in line.split_whitespace() {
                        if let Some(num_str) = part.strip_suffix("Mhz") {
                            return num_str.parse::<u32>().ok();
                        }
                    }
                }
            }
        }
        None
    }

    fn find_hwmon_clock(&self, device_path: &Path, filename: &str) -> Option<u32> {
        let hwmon_dir = device_path.join("hwmon");
        if let Ok(entries) = fs::read_dir(hwmon_dir) {
            for entry in entries.flatten() {
                let hwmon_path = entry.path();

                let path = hwmon_path.join(filename);
                if path.exists() {
                    if let Ok(s) = fs::read_to_string(&path) {
                        if let Ok(val) = s.trim().parse::<u32>() {
                            return Some(val / 1_000_000);
                        }
                    }
                }

                if filename.starts_with("freq") {
                    for i in 1..=3 {
                        let alt_path = hwmon_path.join(format!("freq{}_input", i));
                        if alt_path.exists() {
                            if let Ok(s) = fs::read_to_string(&alt_path) {
                                if let Ok(val) = s.trim().parse::<u32>() {
                                    let mhz = val / 1_000_000;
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

    fn parse_intel_gpu(
        &self,
        card_path: &Path,
        device_path: &Path,
        card_name: &str,
    ) -> Result<GpuInfo, String> {
        let name = fs::read_to_string(device_path.join("device"))
            .map(|id| format!("Intel Graphics ({})", id.trim()))
            .unwrap_or_else(|_| format!("Intel GPU ({})", card_name));

        let act_freq_paths = [
            card_path.join("gt/gt0/rps_act_freq_mhz"),
            card_path.join("gt/gt0/gt_act_freq_mhz"),
            card_path.join("gt_act_freq_mhz"),
            device_path.join("gt_act_freq_mhz"),
        ];
        let cur_freq_paths = [
            card_path.join("gt/gt0/rps_cur_freq_mhz"),
            card_path.join("gt/gt0/gt_cur_freq_mhz"),
            card_path.join("gt_cur_freq_mhz"),
            device_path.join("gt_cur_freq_mhz"),
        ];

        let mut graphics_clock = 0u32;
        for path in act_freq_paths.iter().chain(cur_freq_paths.iter()) {
            if let Ok(s) = fs::read_to_string(path) {
                if let Ok(val) = s.trim().parse::<u32>() {
                    if val > 0 {
                        graphics_clock = val;
                        break;
                    }
                }
            }
        }

        let mem_clock_paths = [
            card_path.join("gt/gt0/rps_act_freq_mhz"),
            device_path.join("mem_act_freq_mhz"),
            device_path.join("imc_cr_current_channel0_freq"),
        ];
        let mut memory_clock = 0u32;
        for path in &mem_clock_paths {
            if let Ok(s) = fs::read_to_string(path) {
                if let Ok(val) = s.trim().parse::<u32>() {
                    if val > 0 && val != graphics_clock {
                        memory_clock = val;
                        break;
                    }
                }
            }
        }

        let utilization = fs::read_to_string(device_path.join("gt/gt0/engines/rcs0/busy"))
            .or_else(|_| {
                fs::read_to_string(
                    Path::new("/sys/kernel/debug/dri")
                        .join(card_name)
                        .join("i915_forcewake_user"),
                )
            })
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok())
            .unwrap_or(0);

        let memory_total = fs::read_to_string(device_path.join("mem_info_vram_total"))
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .unwrap_or(0);
        let memory_used = fs::read_to_string(device_path.join("mem_info_vram_used"))
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .unwrap_or(0);

        let temperature = self.find_hwmon_temp(device_path).unwrap_or(0);
        let power_usage = self.find_hwmon_power(device_path).unwrap_or(0);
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
            vram_temp: None,
            power_usage,
            graphics_clock,
            memory_clock,
            fan_speed: None,
            fan_rpm: self.find_hwmon_fan(device_path).0,
            pci_link_gen,
            pci_link_width,
            pci_link_gen_max,
            pci_link_width_max,
            power_limit,
            throttle_reasons,
            is_throttling,
            driver_version: "i915/xe".to_string(),
            utilization_history: Vec::new(),
            memory_history: Vec::new(),
            gpu_processes: {
                let mut procs = nvml::scan_drm_gpu_processes("i915");
                procs.extend(nvml::scan_drm_gpu_processes("xe"));
                procs
            },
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
                if edge.is_none() {
                    if let Ok(s) = fs::read_to_string(path.join("temp1_input")) {
                        if let Ok(val) = s.trim().parse::<u32>() {
                            edge = Some(val / 1000);
                        }
                    }
                }
                if junction.is_none() {
                    if let Ok(s) = fs::read_to_string(path.join("temp2_input")) {
                        if let Ok(val) = s.trim().parse::<u32>() {
                            junction = Some(val / 1000);
                        }
                    }
                }
                if vram.is_none() {
                    if let Ok(s) = fs::read_to_string(path.join("temp3_input")) {
                        if let Ok(val) = s.trim().parse::<u32>() {
                            vram = Some(val / 1000);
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
                            fan_pct = Some((pwm * 100) / 255);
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
            card_path.join("gt/gt0"),
            card_path.join("gt"),
            device_path.join("gt/gt0"),
            device_path.join("gt"),
        ];

        for dir in &check_dirs {
            if dir.is_dir() {
                if let Ok(s) = fs::read_to_string(dir.join("throttle_reason_thermal")) {
                    if s.trim() == "1" {
                        reasons.push("Thermal");
                        throttled = true;
                    }
                }
                if let Ok(s) = fs::read_to_string(dir.join("throttle_reason_prochot")) {
                    if s.trim() == "1" {
                        reasons.push("PROCHOT");
                        throttled = true;
                    }
                }
                if let Ok(s) = fs::read_to_string(dir.join("throttle_reason_pl1")) {
                    if s.trim() == "1" {
                        reasons.push("Power PL1");
                        throttled = true;
                    }
                }
                if let Ok(s) = fs::read_to_string(dir.join("throttle_reason_pl2")) {
                    if s.trim() == "1" {
                        reasons.push("Power PL2");
                        throttled = true;
                    }
                }
                if let Ok(s) = fs::read_to_string(dir.join("throttle_reason_pl4")) {
                    if s.trim() == "1" {
                        reasons.push("Power PL4");
                        throttled = true;
                    }
                }
                if let Ok(s) = fs::read_to_string(dir.join("throttle_reason_vr_thermalert")) {
                    if s.trim() == "1" {
                        reasons.push("VR Thermal");
                        throttled = true;
                    }
                }
                if let Ok(s) = fs::read_to_string(dir.join("throttle_reason_status")) {
                    if s.trim() == "1" && reasons.is_empty() {
                        reasons.push("Throttled");
                        throttled = true;
                    }
                }
                if throttled {
                    break;
                }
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
    let temperature = parse_nvidia_rounded_u32(parts[5]).unwrap_or(0);
    let mem_temp = parse_nvidia_rounded_u32(parts[6]);
    let power_usage = parts[7]
        .trim()
        .parse::<f32>()
        .ok()
        .filter(|w| w.is_finite() && *w >= 0.0)
        .map(|w| (w * 1000.0) as u32)
        .unwrap_or(0);
    let graphics_clock = parts[8].trim().parse::<u32>().unwrap_or(0);
    let memory_clock = parts[9].trim().parse::<u32>().unwrap_or(0);
    let fan_speed = parse_nvidia_rounded_u32(parts[10]);
    let driver_version = parts.get(11).unwrap_or(&"Unknown").trim().to_string();
    let pci_link_gen = parts.get(12).and_then(|s| s.trim().parse::<u32>().ok());
    let pci_link_width = parts.get(13).and_then(|s| s.trim().parse::<u32>().ok());

    let power_limit = parts.get(14).and_then(|s| {
        let s = s.trim();
        if s == "[N/A]" || s == "N/A" || s == "[Not Supported]" {
            None
        } else {
            s.parse::<f32>().ok().map(|w| (w * 1000.0) as u32)
        }
    });

    let pci_link_gen_max = parts.get(15).and_then(|s| {
        let s = s.trim();
        if s == "[N/A]" || s == "N/A" || s == "[Not Supported]" {
            None
        } else {
            s.parse::<u32>().ok()
        }
    });

    let pci_link_width_max = parts.get(16).and_then(|s| {
        let s = s.trim();
        if s == "[N/A]" || s == "N/A" || s == "[Not Supported]" {
            None
        } else {
            s.parse::<u32>().ok()
        }
    });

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

    Some(GpuInfo {
        name,
        brand: "NVIDIA".to_string(),
        utilization,
        memory_utilization: mem_util,
        memory_used,
        memory_total,
        temperature,
        memory_temperature: mem_temp,
        vram_temp: None,
        power_usage,
        graphics_clock,
        memory_clock,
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
        assert_eq!(parse_pci_link_speed_from_str("4"), Some(4));
        assert_eq!(parse_pci_link_speed_from_str("Unknown"), None);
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
        let line = "NVIDIA GeForce RTX 4090, 45, 20, 4096, 24576, 55, 60, 220.5, 2520, 10500, 40, 550.54, 4, 16, 450.0, 4, 16, 0x0000000000000004";
        let gpu = parse_nvidia_smi_line(line).expect("parse failed");
        assert_eq!(gpu.name, "NVIDIA GeForce RTX 4090");
        assert_eq!(gpu.brand, "NVIDIA");
        assert_eq!(gpu.utilization, 45);
        assert_eq!(gpu.memory_utilization, Some(20));
        assert_eq!(gpu.memory_used, 4096 * 1024 * 1024);
        assert_eq!(gpu.memory_total, 24576 * 1024 * 1024);
        assert_eq!(gpu.temperature, 55);
        assert_eq!(gpu.memory_temperature, Some(60));
        assert_eq!(gpu.power_usage, 220500);
        assert_eq!(gpu.graphics_clock, 2520);
        assert_eq!(gpu.memory_clock, 10500);
        assert_eq!(gpu.fan_speed, Some(40));
        assert_eq!(gpu.driver_version, "550.54");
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
        assert_eq!(gpu.temperature, 32);
        assert_eq!(gpu.memory_temperature, Some(60));
        assert_eq!(gpu.power_usage, 14940);
        assert_eq!(gpu.driver_version, "620.73.04");
        assert_eq!(gpu.fan_speed, None);
        assert_eq!(parse_nvidia_rounded_u32("-5.0"), None);
        assert_eq!(parse_nvidia_rounded_u32("NaN"), None);
        assert_eq!(parse_nvidia_rounded_u32("inf"), None);
    }

    #[test]
    fn test_gpu_monitor_query() {
        let mut monitor = GpuMonitor::new();
        if let Ok(gpus) = monitor.get_gpu_info() {
            for gpu in gpus {
                assert!(!gpu.name.is_empty());
                assert!(!gpu.brand.is_empty());
            }
        }
    }
}
