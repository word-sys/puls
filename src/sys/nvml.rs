use std::collections::HashMap;
use std::fs;

use crate::types::{GpuInfo, GpuProcessInfo};

#[cfg(not(target_env = "musl"))]
use std::ffi::{c_char, c_int, c_uint, c_void, CStr, CString};

#[cfg(not(target_env = "musl"))]
const RTLD_LAZY: c_int = 1;
#[cfg(not(target_env = "musl"))]
const NVML_SUCCESS: c_uint = 0;
#[cfg(not(target_env = "musl"))]
const NVML_ERROR_INSUFFICIENT_SIZE: c_uint = 7;
#[cfg(not(target_env = "musl"))]
const NVML_TEMPERATURE_GPU: c_uint = 0;
#[cfg(not(target_env = "musl"))]
const NVML_CLOCK_GRAPHICS: c_uint = 0;
#[cfg(not(target_env = "musl"))]
const NVML_CLOCK_MEM: c_uint = 2;
#[cfg(not(target_env = "musl"))]
const NVML_PCIE_UTIL_TX_BYTES: c_uint = 0;
#[cfg(not(target_env = "musl"))]
const NVML_PCIE_UTIL_RX_BYTES: c_uint = 1;

#[cfg(not(target_env = "musl"))]
type NvmlDevice = *mut c_void;

#[cfg(not(target_env = "musl"))]
#[repr(C)]
#[derive(Default)]
struct NvmlUtilization {
    gpu: c_uint,
    memory: c_uint,
}

#[cfg(not(target_env = "musl"))]
#[repr(C)]
#[derive(Default)]
struct NvmlMemory {
    total: u64,
    free: u64,
    used: u64,
}

#[cfg(not(target_env = "musl"))]
#[repr(C)]
#[derive(Default)]
struct NvmlMemoryV2 {
    version: c_uint,
    total: u64,
    reserved: u64,
    free: u64,
    used: u64,
}

#[cfg(not(target_env = "musl"))]
#[repr(C)]
#[derive(Default)]
struct NvmlPciInfo {
    bus_id_legacy: [c_char; 16],
    domain: c_uint,
    bus: c_uint,
    device: c_uint,
    pci_device_id: c_uint,
    pci_sub_system_id: c_uint,
    bus_id: [c_char; 32],
}

#[cfg(not(target_env = "musl"))]
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct NvmlProcessInfoV2 {
    pid: c_uint,
    used_gpu_memory: u64,
    gpu_instance_id: c_uint,
    compute_instance_id: c_uint,
}

#[cfg(not(target_env = "musl"))]
#[link(name = "dl")]
extern "C" {
    fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> c_int;
}

#[cfg(not(target_env = "musl"))]
pub struct NvmlClient {
    lib_handle: *mut c_void,
    shutdown_fn: unsafe extern "C" fn() -> c_uint,
    driver_ver_fn: unsafe extern "C" fn(*mut c_char, c_uint) -> c_uint,
    device_count_fn: unsafe extern "C" fn(*mut c_uint) -> c_uint,
    device_handle_fn: unsafe extern "C" fn(c_uint, *mut NvmlDevice) -> c_uint,
    device_name_fn: unsafe extern "C" fn(NvmlDevice, *mut c_char, c_uint) -> c_uint,
    util_rates_fn: unsafe extern "C" fn(NvmlDevice, *mut NvmlUtilization) -> c_uint,
    mem_info_fn: unsafe extern "C" fn(NvmlDevice, *mut NvmlMemory) -> c_uint,
    mem_info_v2_fn: Option<unsafe extern "C" fn(NvmlDevice, *mut NvmlMemoryV2) -> c_uint>,
    temp_fn: unsafe extern "C" fn(NvmlDevice, c_uint, *mut c_uint) -> c_uint,
    power_usage_fn: Option<unsafe extern "C" fn(NvmlDevice, *mut c_uint) -> c_uint>,
    power_limit_fn: Option<unsafe extern "C" fn(NvmlDevice, *mut c_uint) -> c_uint>,
    enforced_power_limit_fn: Option<unsafe extern "C" fn(NvmlDevice, *mut c_uint) -> c_uint>,
    clock_info_fn: Option<unsafe extern "C" fn(NvmlDevice, c_uint, *mut c_uint) -> c_uint>,
    max_clock_info_fn: Option<unsafe extern "C" fn(NvmlDevice, c_uint, *mut c_uint) -> c_uint>,
    pstate_fn: Option<unsafe extern "C" fn(NvmlDevice, *mut c_uint) -> c_uint>,
    enc_util_fn: Option<unsafe extern "C" fn(NvmlDevice, *mut c_uint, *mut c_uint) -> c_uint>,
    dec_util_fn: Option<unsafe extern "C" fn(NvmlDevice, *mut c_uint, *mut c_uint) -> c_uint>,
    pcie_throughput_fn: Option<unsafe extern "C" fn(NvmlDevice, c_uint, *mut c_uint) -> c_uint>,
    fan_speed_fn: Option<unsafe extern "C" fn(NvmlDevice, *mut c_uint) -> c_uint>,
    num_fans_fn: Option<unsafe extern "C" fn(NvmlDevice, *mut c_uint) -> c_uint>,
    fan_speed_v2_fn: Option<unsafe extern "C" fn(NvmlDevice, c_uint, *mut c_uint) -> c_uint>,
    pcie_curr_gen_fn: Option<unsafe extern "C" fn(NvmlDevice, *mut c_uint) -> c_uint>,
    pcie_curr_width_fn: Option<unsafe extern "C" fn(NvmlDevice, *mut c_uint) -> c_uint>,
    pcie_max_gen_fn: Option<unsafe extern "C" fn(NvmlDevice, *mut c_uint) -> c_uint>,
    pcie_max_width_fn: Option<unsafe extern "C" fn(NvmlDevice, *mut c_uint) -> c_uint>,
    pci_info_fn: Option<unsafe extern "C" fn(NvmlDevice, *mut NvmlPciInfo) -> c_uint>,
    throttle_fn: Option<unsafe extern "C" fn(NvmlDevice, *mut u64) -> c_uint>,
    compute_procs_fn:
        Option<unsafe extern "C" fn(NvmlDevice, *mut c_uint, *mut NvmlProcessInfoV2) -> c_uint>,
    graphics_procs_fn:
        Option<unsafe extern "C" fn(NvmlDevice, *mut c_uint, *mut NvmlProcessInfoV2) -> c_uint>,
}

#[cfg(not(target_env = "musl"))]
unsafe impl Send for NvmlClient {}

#[cfg(not(target_env = "musl"))]
unsafe fn load_sym<T: Copy>(handle: *mut c_void, name: &str) -> Option<T> {
    let c_name = CString::new(name).ok()?;
    let ptr = dlsym(handle, c_name.as_ptr());
    if ptr.is_null() {
        None
    } else {
        Some(std::mem::transmute_copy(&ptr))
    }
}

#[cfg(not(target_env = "musl"))]
impl NvmlClient {
    pub fn open() -> Option<Self> {
        let mut handle = std::ptr::null_mut();
        for lib in ["libnvidia-ml.so.1", "libnvidia-ml.so"] {
            if let Ok(c_lib) = CString::new(lib) {
                handle = unsafe { dlopen(c_lib.as_ptr(), RTLD_LAZY) };
                if !handle.is_null() {
                    break;
                }
            }
        }
        if handle.is_null() {
            return None;
        }

        unsafe {
            let init_fn: unsafe extern "C" fn() -> c_uint = match load_sym(handle, "nvmlInit_v2") {
                Some(f) => f,
                None => {
                    dlclose(handle);
                    return None;
                }
            };
            if init_fn() != NVML_SUCCESS {
                dlclose(handle);
                return None;
            }

            let shutdown_fn = match load_sym(handle, "nvmlShutdown") {
                Some(f) => f,
                None => {
                    dlclose(handle);
                    return None;
                }
            };
            let driver_ver_fn = match load_sym(handle, "nvmlSystemGetDriverVersion") {
                Some(f) => f,
                None => {
                    dlclose(handle);
                    return None;
                }
            };
            let device_count_fn = match load_sym(handle, "nvmlDeviceGetCount_v2") {
                Some(f) => f,
                None => {
                    dlclose(handle);
                    return None;
                }
            };
            let device_handle_fn = match load_sym(handle, "nvmlDeviceGetHandleByIndex_v2") {
                Some(f) => f,
                None => {
                    dlclose(handle);
                    return None;
                }
            };
            let device_name_fn = match load_sym(handle, "nvmlDeviceGetName") {
                Some(f) => f,
                None => {
                    dlclose(handle);
                    return None;
                }
            };
            let util_rates_fn = match load_sym(handle, "nvmlDeviceGetUtilizationRates") {
                Some(f) => f,
                None => {
                    dlclose(handle);
                    return None;
                }
            };
            let mem_info_fn = match load_sym(handle, "nvmlDeviceGetMemoryInfo") {
                Some(f) => f,
                None => {
                    dlclose(handle);
                    return None;
                }
            };
            let temp_fn = match load_sym(handle, "nvmlDeviceGetTemperature") {
                Some(f) => f,
                None => {
                    dlclose(handle);
                    return None;
                }
            };

            let pci_info_fn = load_sym(handle, "nvmlDeviceGetPciInfo_v3")
                .or_else(|| load_sym(handle, "nvmlDeviceGetPciInfo_v2"));
            let compute_procs_fn = load_sym(handle, "nvmlDeviceGetComputeRunningProcesses_v3")
                .or_else(|| load_sym(handle, "nvmlDeviceGetComputeRunningProcesses_v2"));
            let graphics_procs_fn = load_sym(handle, "nvmlDeviceGetGraphicsRunningProcesses_v3")
                .or_else(|| load_sym(handle, "nvmlDeviceGetGraphicsRunningProcesses_v2"));

            Some(Self {
                lib_handle: handle,
                shutdown_fn,
                driver_ver_fn,
                device_count_fn,
                device_handle_fn,
                device_name_fn,
                util_rates_fn,
                mem_info_fn,
                mem_info_v2_fn: load_sym(handle, "nvmlDeviceGetMemoryInfo_v2"),
                temp_fn,
                power_usage_fn: load_sym(handle, "nvmlDeviceGetPowerUsage"),
                power_limit_fn: load_sym(handle, "nvmlDeviceGetPowerManagementLimit"),
                enforced_power_limit_fn: load_sym(handle, "nvmlDeviceGetEnforcedPowerLimit"),
                clock_info_fn: load_sym(handle, "nvmlDeviceGetClockInfo"),
                max_clock_info_fn: load_sym(handle, "nvmlDeviceGetMaxClockInfo"),
                pstate_fn: load_sym(handle, "nvmlDeviceGetPerformanceState"),
                enc_util_fn: load_sym(handle, "nvmlDeviceGetEncoderUtilization"),
                dec_util_fn: load_sym(handle, "nvmlDeviceGetDecoderUtilization"),
                pcie_throughput_fn: load_sym(handle, "nvmlDeviceGetPcieThroughput"),
                fan_speed_fn: load_sym(handle, "nvmlDeviceGetFanSpeed"),
                num_fans_fn: load_sym(handle, "nvmlDeviceGetNumFans"),
                fan_speed_v2_fn: load_sym(handle, "nvmlDeviceGetFanSpeed_v2"),
                pcie_curr_gen_fn: load_sym(handle, "nvmlDeviceGetCurrPcieLinkGeneration"),
                pcie_curr_width_fn: load_sym(handle, "nvmlDeviceGetCurrPcieLinkWidth"),
                pcie_max_gen_fn: load_sym(handle, "nvmlDeviceGetMaxPcieLinkGeneration"),
                pcie_max_width_fn: load_sym(handle, "nvmlDeviceGetMaxPcieLinkWidth"),
                pci_info_fn,
                throttle_fn: load_sym(handle, "nvmlDeviceGetCurrentClocksThrottleReasons"),
                compute_procs_fn,
                graphics_procs_fn,
            })
        }
    }

    pub fn query_gpus(&self, include_processes: bool) -> Result<Vec<GpuInfo>, String> {
        let mut count: c_uint = 0;
        if unsafe { (self.device_count_fn)(&mut count) } != NVML_SUCCESS {
            return Err("nvmlDeviceGetCount_v2 failed".to_string());
        }

        let mut ver_buf = [0 as c_char; 80];
        let driver_version =
            if unsafe { (self.driver_ver_fn)(ver_buf.as_mut_ptr(), ver_buf.len() as c_uint) }
                == NVML_SUCCESS
            {
                unsafe {
                    CStr::from_ptr(ver_buf.as_ptr())
                        .to_string_lossy()
                        .into_owned()
                }
            } else {
                "Unknown".to_string()
            };

        let mut gpus = Vec::with_capacity(count as usize);

        for i in 0..count {
            let mut dev: NvmlDevice = std::ptr::null_mut();
            if unsafe { (self.device_handle_fn)(i, &mut dev) } != NVML_SUCCESS || dev.is_null() {
                continue;
            }

            let mut name_buf = [0 as c_char; 96];
            let name = if unsafe {
                (self.device_name_fn)(dev, name_buf.as_mut_ptr(), name_buf.len() as c_uint)
            } == NVML_SUCCESS
            {
                unsafe {
                    CStr::from_ptr(name_buf.as_ptr())
                        .to_string_lossy()
                        .into_owned()
                }
            } else {
                format!("NVIDIA GPU {}", i)
            };

            let mut util = NvmlUtilization::default();
            let (utilization, memory_utilization) =
                if unsafe { (self.util_rates_fn)(dev, &mut util) } == NVML_SUCCESS {
                    (util.gpu, Some(util.memory))
                } else {
                    (0, None)
                };

            let (memory_used, memory_total) = if let Some(f) = self.mem_info_v2_fn {
                let mut mem2 = NvmlMemoryV2 {
                    version: (2u32 << 24) | (std::mem::size_of::<NvmlMemoryV2>() as u32),
                    ..Default::default()
                };
                if unsafe { f(dev, &mut mem2) } == NVML_SUCCESS {
                    (mem2.used, mem2.total)
                } else {
                    let mut mem = NvmlMemory::default();
                    if unsafe { (self.mem_info_fn)(dev, &mut mem) } == NVML_SUCCESS {
                        (mem.used, mem.total)
                    } else {
                        (0, 0)
                    }
                }
            } else {
                let mut mem = NvmlMemory::default();
                if unsafe { (self.mem_info_fn)(dev, &mut mem) } == NVML_SUCCESS {
                    (mem.used, mem.total)
                } else {
                    (0, 0)
                }
            };

            let mut temp: c_uint = 0;
            let temperature = if unsafe { (self.temp_fn)(dev, NVML_TEMPERATURE_GPU, &mut temp) }
                == NVML_SUCCESS
            {
                Some(temp)
            } else {
                None
            };

            let power_limit = self
                .power_limit_fn
                .and_then(|f| {
                    let mut mw: c_uint = 0;
                    if unsafe { f(dev, &mut mw) } == NVML_SUCCESS {
                        Some(mw)
                    } else {
                        None
                    }
                })
                .or_else(|| {
                    self.enforced_power_limit_fn.and_then(|f| {
                        let mut mw: c_uint = 0;
                        if unsafe { f(dev, &mut mw) } == NVML_SUCCESS {
                            Some(mw)
                        } else {
                            None
                        }
                    })
                });

            let raw_power_usage = self
                .power_usage_fn
                .and_then(|f| {
                    let mut mw: c_uint = 0;
                    if unsafe { f(dev, &mut mw) } == NVML_SUCCESS {
                        Some(mw)
                    } else {
                        None
                    }
                })
                .unwrap_or(0);
            let power_usage = if raw_power_usage > 2_000_000
                || power_limit.is_some_and(|l| l > 0 && raw_power_usage > l.saturating_mul(3))
            {
                0
            } else {
                raw_power_usage
            };

            let graphics_clock = self
                .clock_info_fn
                .and_then(|f| {
                    let mut mhz: c_uint = 0;
                    if unsafe { f(dev, NVML_CLOCK_GRAPHICS, &mut mhz) } == NVML_SUCCESS {
                        Some(mhz)
                    } else {
                        None
                    }
                })
                .unwrap_or(0);

            let memory_clock = self
                .clock_info_fn
                .and_then(|f| {
                    let mut mhz: c_uint = 0;
                    if unsafe { f(dev, NVML_CLOCK_MEM, &mut mhz) } == NVML_SUCCESS {
                        Some(mhz)
                    } else {
                        None
                    }
                })
                .unwrap_or(0);

            let max_graphics_clock = self.max_clock_info_fn.and_then(|f| {
                let mut mhz: c_uint = 0;
                if unsafe { f(dev, NVML_CLOCK_GRAPHICS, &mut mhz) } == NVML_SUCCESS {
                    Some(mhz)
                } else {
                    None
                }
            });

            let max_memory_clock = self.max_clock_info_fn.and_then(|f| {
                let mut mhz: c_uint = 0;
                if unsafe { f(dev, NVML_CLOCK_MEM, &mut mhz) } == NVML_SUCCESS {
                    Some(mhz)
                } else {
                    None
                }
            });

            let pstate = self.pstate_fn.and_then(|f| {
                let mut p: c_uint = 0;
                if unsafe { f(dev, &mut p) } == NVML_SUCCESS && p <= 15 {
                    Some(format!("P{}", p))
                } else {
                    None
                }
            });

            let encoder_utilization = self.enc_util_fn.and_then(|f| {
                let mut pct: c_uint = 0;
                let mut period: c_uint = 0;
                if unsafe { f(dev, &mut pct, &mut period) } == NVML_SUCCESS {
                    Some(pct)
                } else {
                    None
                }
            });

            let decoder_utilization = self.dec_util_fn.and_then(|f| {
                let mut pct: c_uint = 0;
                let mut period: c_uint = 0;
                if unsafe { f(dev, &mut pct, &mut period) } == NVML_SUCCESS {
                    Some(pct)
                } else {
                    None
                }
            });

            let pcie_tx_kbps = self.pcie_throughput_fn.and_then(|f| {
                let mut kbps: c_uint = 0;
                if unsafe { f(dev, NVML_PCIE_UTIL_TX_BYTES, &mut kbps) } == NVML_SUCCESS {
                    Some(kbps)
                } else {
                    None
                }
            });

            let pcie_rx_kbps = self.pcie_throughput_fn.and_then(|f| {
                let mut kbps: c_uint = 0;
                if unsafe { f(dev, NVML_PCIE_UTIL_RX_BYTES, &mut kbps) } == NVML_SUCCESS {
                    Some(kbps)
                } else {
                    None
                }
            });

            let fan_speed = match (self.num_fans_fn, self.fan_speed_v2_fn) {
                (Some(num_fn), Some(fan_v2_fn)) => {
                    let mut num_fans: c_uint = 0;
                    if unsafe { num_fn(dev, &mut num_fans) } == NVML_SUCCESS && num_fans > 0 {
                        let mut max_pct: Option<u32> = None;
                        for fan_idx in 0..num_fans {
                            let mut pct: c_uint = 0;
                            if unsafe { fan_v2_fn(dev, fan_idx, &mut pct) } == NVML_SUCCESS {
                                max_pct = Some(max_pct.map_or(pct, |cur| cur.max(pct)));
                            }
                        }
                        max_pct
                    } else {
                        self.fan_speed_fn.and_then(|f| {
                            let mut pct: c_uint = 0;
                            if unsafe { f(dev, &mut pct) } == NVML_SUCCESS {
                                Some(pct)
                            } else {
                                None
                            }
                        })
                    }
                }
                _ => self.fan_speed_fn.and_then(|f| {
                    let mut pct: c_uint = 0;
                    if unsafe { f(dev, &mut pct) } == NVML_SUCCESS {
                        Some(pct)
                    } else {
                        None
                    }
                }),
            };

            let pci_link_gen = self.pcie_curr_gen_fn.and_then(|f| {
                let mut g: c_uint = 0;
                if unsafe { f(dev, &mut g) } == NVML_SUCCESS {
                    Some(g)
                } else {
                    None
                }
            });
            let pci_link_width = self.pcie_curr_width_fn.and_then(|f| {
                let mut w: c_uint = 0;
                if unsafe { f(dev, &mut w) } == NVML_SUCCESS {
                    Some(w)
                } else {
                    None
                }
            });
            let pci_link_gen_max = self.pcie_max_gen_fn.and_then(|f| {
                let mut g: c_uint = 0;
                if unsafe { f(dev, &mut g) } == NVML_SUCCESS {
                    Some(g)
                } else {
                    None
                }
            });
            let pci_link_width_max = self.pcie_max_width_fn.and_then(|f| {
                let mut w: c_uint = 0;
                if unsafe { f(dev, &mut w) } == NVML_SUCCESS {
                    Some(w)
                } else {
                    None
                }
            });

            let pci_bus_id = self.pci_info_fn.and_then(|f| {
                let mut info = NvmlPciInfo::default();
                if unsafe { f(dev, &mut info) } == NVML_SUCCESS {
                    let raw = unsafe { CStr::from_ptr(info.bus_id.as_ptr()).to_string_lossy() };
                    normalize_pci_bus_id(&raw)
                } else {
                    None
                }
            });

            let (throttle_reasons, is_throttling) = self
                .throttle_fn
                .map(|f| {
                    let mut mask: u64 = 0;
                    if unsafe { f(dev, &mut mask) } == NVML_SUCCESS {
                        crate::monitors::gpu_monitor::parse_nvidia_throttle_mask(mask)
                    } else {
                        (None, false)
                    }
                })
                .unwrap_or((None, false));

            let gpu_processes = if include_processes {
                self.query_device_processes(dev)
            } else {
                Vec::new()
            };

            gpus.push(GpuInfo {
                name,
                brand: "NVIDIA".to_string(),
                utilization,
                memory_utilization,
                memory_used,
                memory_total,
                temperature,
                memory_temperature: None,
                junction_temp: None,
                power_usage,
                graphics_clock,
                memory_clock,
                max_graphics_clock,
                max_memory_clock,
                encoder_utilization,
                decoder_utilization,
                pcie_tx_kbps,
                pcie_rx_kbps,
                voltage_mv: None,
                gtt_used: None,
                gtt_total: None,
                pstate,
                pci_bus_id,
                runtime_suspended: false,
                fan_speed,
                fan_rpm: None,
                utilization_history: Vec::new(),
                memory_history: Vec::new(),
                pci_link_gen,
                pci_link_width,
                pci_link_gen_max,
                pci_link_width_max,
                power_limit,
                throttle_reasons,
                is_throttling,
                driver_version: driver_version.clone(),
                gpu_processes,
            });
        }

        Ok(gpus)
    }

    fn query_device_processes(&self, dev: NvmlDevice) -> Vec<GpuProcessInfo> {
        let mut by_pid: HashMap<u32, (u64, bool, bool)> = HashMap::new();
        for (is_compute, maybe_func) in [
            (true, self.compute_procs_fn),
            (false, self.graphics_procs_fn),
        ] {
            let Some(func) = maybe_func else {
                continue;
            };
            let mut count: c_uint = 32;
            let mut buf = vec![NvmlProcessInfoV2::default(); 32];
            let mut status = unsafe { func(dev, &mut count, buf.as_mut_ptr()) };
            if status == NVML_ERROR_INSUFFICIENT_SIZE && count > 0 {
                let needed = (count as usize).min(1024);
                buf.resize(needed, NvmlProcessInfoV2::default());
                count = needed as c_uint;
                status = unsafe { func(dev, &mut count, buf.as_mut_ptr()) };
            }
            if status == NVML_SUCCESS {
                for entry in buf.iter().take((count as usize).min(buf.len())) {
                    let mem = if entry.used_gpu_memory == u64::MAX {
                        0
                    } else {
                        entry.used_gpu_memory
                    };
                    let slot = by_pid.entry(entry.pid).or_insert((0, false, false));
                    if mem > slot.0 {
                        slot.0 = mem;
                    }
                    if is_compute {
                        slot.1 = true;
                    } else {
                        slot.2 = true;
                    }
                }
            }
        }
        let mut list: Vec<GpuProcessInfo> = by_pid
            .into_iter()
            .map(|(pid, (vram_bytes, has_c, has_g))| {
                let kind = match (has_c, has_g) {
                    (true, true) => "C+G",
                    (true, false) => "C",
                    _ => "G",
                }
                .to_string();
                GpuProcessInfo {
                    pid,
                    name: read_proc_comm(pid),
                    vram_bytes,
                    gtt_bytes: 0,
                    kind,
                }
            })
            .collect();
        list.sort_by(|a, b| {
            b.vram_bytes
                .cmp(&a.vram_bytes)
                .then_with(|| a.pid.cmp(&b.pid))
        });
        list
    }
}

#[cfg(not(target_env = "musl"))]
impl Drop for NvmlClient {
    fn drop(&mut self) {
        unsafe {
            (self.shutdown_fn)();
            dlclose(self.lib_handle);
        }
    }
}

#[cfg(target_env = "musl")]
pub struct NvmlClient;

#[cfg(target_env = "musl")]
impl NvmlClient {
    pub fn open() -> Option<Self> {
        None
    }

    pub fn query_gpus(&self, _include_processes: bool) -> Result<Vec<GpuInfo>, String> {
        Err("NVML dlopen unavailable on static musl".to_string())
    }
}

pub fn read_proc_comm(pid: u32) -> String {
    fs::read_to_string(format!("/proc/{}/comm", pid))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("pid-{}", pid))
}

pub fn normalize_pci_bus_id(raw: &str) -> Option<String> {
    let s = raw.trim().to_ascii_lowercase();
    if s.is_empty() || s == "n/a" || s == "[n/a]" || s == "[not supported]" {
        return None;
    }
    if s.len() >= 16 && s.starts_with("0000") && s.as_bytes().get(8) == Some(&b':') {
        Some(s[4..].to_string())
    } else {
        Some(s)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DrmFdInfo {
    pub driver: String,
    pub pdev: Option<String>,
    pub client_id: Option<String>,
    pub vram_bytes: u64,
    pub gtt_bytes: u64,
    pub engine_ns: HashMap<String, u64>,
}

pub type DrmClientEngines = HashMap<(u32, String), HashMap<String, u64>>;

#[derive(Clone, Debug, Default)]
pub struct DrmScanResult {
    pub processes: Vec<GpuProcessInfo>,
    pub total_gtt_bytes: u64,
    pub client_engines: DrmClientEngines,
}

pub fn classify_drm_engine_kind(engines: &HashMap<String, u64>) -> &'static str {
    let mut has_video = false;
    let mut has_compute = false;
    for (eng, &ns) in engines {
        if ns == 0 {
            continue;
        }
        let lower = eng.to_ascii_lowercase();
        if lower.contains("video")
            || lower.contains("dec")
            || lower.contains("enc")
            || lower.contains("vcs")
        {
            has_video = true;
        }
        if lower.contains("compute") || lower.contains("ccs") {
            has_compute = true;
        }
    }
    if has_video {
        "V"
    } else if has_compute {
        "C"
    } else {
        "G"
    }
}

fn parse_size_to_bytes(val_str: &str) -> Option<u64> {
    let mut parts = val_str.split_whitespace();
    let num = parts.next()?.parse::<u64>().ok()?;
    let unit = parts.next().unwrap_or("B");
    let mult = match unit {
        "KiB" | "KB" | "kB" => 1024,
        "MiB" | "MB" => 1024 * 1024,
        "GiB" | "GB" => 1024 * 1024 * 1024,
        _ => 1,
    };
    Some(num.saturating_mul(mult))
}

fn parse_engine_time_ns(val_str: &str) -> Option<u64> {
    let mut parts = val_str.split_whitespace();
    let num = parts.next()?.parse::<u64>().ok()?;
    let unit = parts.next().unwrap_or("ns");
    let mult = match unit {
        "ns" => 1u64,
        "us" | "µs" => 1_000,
        "ms" => 1_000_000,
        "s" => 1_000_000_000,
        _ => return None,
    };
    Some(num.saturating_mul(mult))
}

pub fn parse_drm_fdinfo(content: &str) -> Option<DrmFdInfo> {
    let mut driver = None;
    let mut pdev = None;
    let mut client_id = None;
    let mut vram_bytes = 0u64;
    let mut gtt_bytes = 0u64;
    let mut engine_ns: HashMap<String, u64> = HashMap::new();

    for line in content.lines() {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        match key {
            "drm-driver" => driver = Some(val.to_string()),
            "drm-pdev" => pdev = normalize_pci_bus_id(val),
            "drm-client-id" if !val.is_empty() => client_id = Some(val.to_string()),
            "drm-memory-vram" | "drm-resident-vram" | "drm-total-vram" => {
                if let Some(bytes) = parse_size_to_bytes(val) {
                    if bytes > vram_bytes {
                        vram_bytes = bytes;
                    }
                }
            }
            "drm-memory-gtt"
            | "drm-resident-gtt"
            | "drm-total-gtt"
            | "drm-memory-system"
            | "drm-resident-system" => {
                if let Some(bytes) = parse_size_to_bytes(val) {
                    if bytes > gtt_bytes {
                        gtt_bytes = bytes;
                    }
                }
            }
            _ if key.starts_with("drm-engine-") => {
                if let Some(engine) = key.strip_prefix("drm-engine-") {
                    if !engine.is_empty() {
                        if let Some(ns) = parse_engine_time_ns(val) {
                            let slot = engine_ns.entry(engine.to_string()).or_insert(0);
                            if ns > *slot {
                                *slot = ns;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    driver.map(|d| DrmFdInfo {
        driver: d,
        pdev,
        client_id,
        vram_bytes,
        gtt_bytes,
        engine_ns,
    })
}

#[cfg(test)]
pub fn parse_drm_fdinfo_vram(content: &str) -> Option<(String, u64)> {
    let info = parse_drm_fdinfo(content)?;
    Some((info.driver, info.vram_bytes))
}

#[derive(Default)]
struct ClientAccum {
    vram_bytes: u64,
    gtt_bytes: u64,
    engine_ns: HashMap<String, u64>,
}

pub fn scan_drm_gpu_clients(driver_filters: &[&str], pdev_filter: Option<&str>) -> DrmScanResult {
    let wanted_pdev = pdev_filter.and_then(normalize_pci_bus_id);
    let mut clients: HashMap<(u32, String), ClientAccum> = HashMap::new();
    let Ok(entries) = fs::read_dir("/proc") else {
        return DrmScanResult::default();
    };

    for entry in entries.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let Ok(pid) = name.parse::<u32>() else {
            continue;
        };

        let fdinfo_dir = entry.path().join("fdinfo");
        let Ok(fd_entries) = fs::read_dir(fdinfo_dir) else {
            continue;
        };

        for fd_entry in fd_entries.flatten() {
            let Ok(content) = fs::read_to_string(fd_entry.path()) else {
                continue;
            };
            if !content.contains("drm-driver:") {
                continue;
            }
            let Some(info) = parse_drm_fdinfo(&content) else {
                continue;
            };
            if !driver_filters
                .iter()
                .any(|f| info.driver.eq_ignore_ascii_case(f))
            {
                continue;
            }
            if let (Some(ref want), Some(ref got)) = (&wanted_pdev, &info.pdev) {
                if want != got {
                    continue;
                }
            }
            let client_key = info
                .client_id
                .unwrap_or_else(|| fd_entry.file_name().to_string_lossy().into_owned());
            let slot = clients.entry((pid, client_key)).or_default();
            if info.vram_bytes > slot.vram_bytes {
                slot.vram_bytes = info.vram_bytes;
            }
            if info.gtt_bytes > slot.gtt_bytes {
                slot.gtt_bytes = info.gtt_bytes;
            }
            for (eng, ns) in info.engine_ns {
                let eng_slot = slot.engine_ns.entry(eng).or_insert(0);
                if ns > *eng_slot {
                    *eng_slot = ns;
                }
            }
        }
    }

    let mut by_pid: HashMap<u32, ClientAccum> = HashMap::new();
    let mut total_gtt_bytes = 0u64;
    let mut client_engines: DrmClientEngines = HashMap::new();

    for ((pid, client_key), client) in clients {
        total_gtt_bytes = total_gtt_bytes.saturating_add(client.gtt_bytes);
        if !client.engine_ns.is_empty() {
            client_engines.insert((pid, client_key), client.engine_ns.clone());
        }
        let pid_slot = by_pid.entry(pid).or_default();
        pid_slot.vram_bytes = pid_slot.vram_bytes.saturating_add(client.vram_bytes);
        pid_slot.gtt_bytes = pid_slot.gtt_bytes.saturating_add(client.gtt_bytes);
        for (eng, ns) in client.engine_ns {
            let ps = pid_slot.engine_ns.entry(eng).or_insert(0);
            *ps = ps.saturating_add(ns);
        }
    }

    let mut processes: Vec<GpuProcessInfo> = by_pid
        .into_iter()
        .filter(|(_, acc)| acc.vram_bytes > 0 || acc.gtt_bytes > 0 || !acc.engine_ns.is_empty())
        .map(|(pid, acc)| {
            let kind = classify_drm_engine_kind(&acc.engine_ns).to_string();
            GpuProcessInfo {
                pid,
                name: read_proc_comm(pid),
                vram_bytes: acc.vram_bytes,
                gtt_bytes: acc.gtt_bytes,
                kind,
            }
        })
        .collect();

    processes.sort_by(|a, b| {
        b.vram_bytes
            .saturating_add(b.gtt_bytes)
            .cmp(&a.vram_bytes.saturating_add(a.gtt_bytes))
            .then_with(|| a.pid.cmp(&b.pid))
    });

    DrmScanResult {
        processes,
        total_gtt_bytes,
        client_engines,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_drm_fdinfo_amd_and_intel() {
        let amd_fdinfo = "\
pos:\t0
flags:\t02100002
drm-driver:\tamdgpu
drm-client-id:\t42
drm-memory-vram:\t1536 MiB
drm-memory-gtt:\t256 MiB
";
        let (drv, vram) = parse_drm_fdinfo_vram(amd_fdinfo).expect("amdgpu fdinfo parse failed");
        assert_eq!(drv, "amdgpu");
        assert_eq!(vram, 1536 * 1024 * 1024);

        let intel_fdinfo = "\
drm-driver:\txe
drm-resident-vram:\t524288 KiB
";
        let (drv2, vram2) = parse_drm_fdinfo_vram(intel_fdinfo).expect("xe fdinfo parse failed");
        assert_eq!(drv2, "xe");
        assert_eq!(vram2, 524288 * 1024);
    }

    #[test]
    fn test_parse_drm_fdinfo_full_and_bus_id() {
        assert_eq!(
            normalize_pci_bus_id("00000000:01:00.0").as_deref(),
            Some("0000:01:00.0")
        );
        assert_eq!(
            normalize_pci_bus_id("0000:00:02.0").as_deref(),
            Some("0000:00:02.0")
        );
        assert_eq!(normalize_pci_bus_id("[N/A]"), None);
        assert_eq!(normalize_pci_bus_id("N/A"), None);

        let sample = "\
drm-driver:\ti915
drm-pdev:\t0000:00:02.0
drm-client-id:\t99
drm-memory-system:\t128 MiB
drm-memory-gtt:\t64 MiB
drm-memory-vram:\t256 MiB
drm-engine-render:\t12345 ns
drm-engine-video:\t42 us
";
        let info = parse_drm_fdinfo(sample).expect("parse failed");
        assert_eq!(info.driver, "i915");
        assert_eq!(info.pdev.as_deref(), Some("0000:00:02.0"));
        assert_eq!(info.client_id.as_deref(), Some("99"));
        assert_eq!(info.vram_bytes, 256 * 1024 * 1024);
        assert_eq!(info.gtt_bytes, 128 * 1024 * 1024);
        assert_eq!(info.engine_ns.get("render"), Some(&12345));
        assert_eq!(info.engine_ns.get("video"), Some(&42_000));

        let mut g_engines = HashMap::new();
        g_engines.insert("video".to_string(), 0);
        g_engines.insert("render".to_string(), 5000);
        assert_eq!(classify_drm_engine_kind(&g_engines), "G");

        let mut v_engines = HashMap::new();
        v_engines.insert("video".to_string(), 1000);
        v_engines.insert("render".to_string(), 5000);
        assert_eq!(classify_drm_engine_kind(&v_engines), "V");

        let mut c_engines = HashMap::new();
        c_engines.insert("compute".to_string(), 2500);
        c_engines.insert("video".to_string(), 0);
        assert_eq!(classify_drm_engine_kind(&c_engines), "C");
    }

    #[test]
    fn test_nvml_open_graceful() {
        if let Some(client) = NvmlClient::open() {
            let _ = client.query_gpus(true);
        }
    }
}
