use crate::term::widgets::TableState;
use std::collections::VecDeque;
use std::fmt;

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pid(pub u32);

impl Pid {
    pub fn as_u32(self) -> u32 {
        self.0
    }
}

impl From<u32> for Pid {
    fn from(v: u32) -> Self {
        Self(v)
    }
}

impl From<usize> for Pid {
    fn from(v: usize) -> Self {
        Self(v as u32)
    }
}

impl fmt::Display for Pid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Clone, Default, Debug)]
pub struct NetworkStats {
    pub rx: u64,
    pub tx: u64,
}

#[derive(Clone, Default, Debug)]
pub struct ContainerIoStats {
    pub net_rx: u64,
    pub net_tx: u64,
    pub disk_r: u64,
    pub disk_w: u64,
}

#[derive(Clone, Debug)]
pub struct ProcessInfo {
    pub pid: String,
    pub name: String,
    pub cpu: f32,
    pub mem: u64,
    pub disk_read: u64,
    pub disk_write: u64,
    pub user: String,
    pub status: String,
    pub parent_pid: Option<String>,
    pub tree_prefix: String,
    pub nice: i32,
    pub cgroup_unit: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IoPriorityPreset {
    pub class: u8,
    pub level: u8,
    pub label: &'static str,
    pub desc: &'static str,
}

pub const IO_PRIORITY_PRESETS: &[IoPriorityPreset] = &[
    IoPriorityPreset {
        class: 1,
        level: 0,
        label: "RT:0  Real-Time (Highest)",
        desc: "Immediate disk access (requires root)",
    },
    IoPriorityPreset {
        class: 1,
        level: 4,
        label: "RT:4  Real-Time (Normal)",
        desc: "High priority disk access (requires root)",
    },
    IoPriorityPreset {
        class: 2,
        level: 0,
        label: "BE:0  Best-Effort (High)",
        desc: "Highest standard I/O priority",
    },
    IoPriorityPreset {
        class: 2,
        level: 4,
        label: "BE:4  Best-Effort (Default)",
        desc: "Standard Linux default I/O priority",
    },
    IoPriorityPreset {
        class: 2,
        level: 7,
        label: "BE:7  Best-Effort (Low)",
        desc: "Lowest standard I/O priority",
    },
    IoPriorityPreset {
        class: 3,
        level: 0,
        label: "IDLE  Idle Class",
        desc: "Only perform disk I/O when system is idle",
    },
];

#[derive(Clone, Debug, PartialEq)]
pub struct ProcessSignal {
    pub num: i32,
    pub name: &'static str,
    pub desc: &'static str,
}

pub const POSIX_SIGNALS: &[ProcessSignal] = &[
    ProcessSignal {
        num: 15,
        name: "15) SIGTERM",
        desc: "Terminate gracefully",
    },
    ProcessSignal {
        num: 9,
        name: "9)  SIGKILL",
        desc: "Kill immediately (unblockable)",
    },
    ProcessSignal {
        num: 1,
        name: "1)  SIGHUP",
        desc: "Hangup / reload configuration",
    },
    ProcessSignal {
        num: 2,
        name: "2)  SIGINT",
        desc: "Terminal interrupt (Ctrl+C)",
    },
    ProcessSignal {
        num: 19,
        name: "19) SIGSTOP",
        desc: "Pause / freeze execution",
    },
    ProcessSignal {
        num: 18,
        name: "18) SIGCONT",
        desc: "Resume paused execution",
    },
    ProcessSignal {
        num: 10,
        name: "10) SIGUSR1",
        desc: "User-defined signal 1",
    },
    ProcessSignal {
        num: 12,
        name: "12) SIGUSR2",
        desc: "User-defined signal 2",
    },
];

#[derive(Clone, Debug)]
pub struct ContainerInfo {
    pub id: String,
    pub name: String,
    pub status: String,
    pub cpu: String,
    pub mem: String,
    pub net_down: String,
    pub net_up: String,
    pub disk_r: String,
    pub disk_w: String,
    pub image: String,
    pub ports: String,
    pub restarts: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GpuProcessInfo {
    pub pid: u32,
    pub name: String,
    pub vram_bytes: u64,
    pub gtt_bytes: u64,
    pub kind: String,
}

#[derive(Clone, Debug, Default)]
pub struct GpuInfo {
    pub name: String,
    pub brand: String,
    pub utilization: u32,
    pub memory_utilization: Option<u32>,
    pub memory_used: u64,
    pub memory_total: u64,
    pub temperature: Option<u32>,
    pub memory_temperature: Option<u32>,
    pub junction_temp: Option<u32>,
    pub power_usage: u32,
    pub graphics_clock: u32,
    pub memory_clock: u32,
    pub max_graphics_clock: Option<u32>,
    pub max_memory_clock: Option<u32>,
    pub encoder_utilization: Option<u32>,
    pub decoder_utilization: Option<u32>,
    pub pcie_tx_kbps: Option<u32>,
    pub pcie_rx_kbps: Option<u32>,
    pub voltage_mv: Option<u32>,
    pub gtt_used: Option<u64>,
    pub gtt_total: Option<u64>,
    pub pstate: Option<String>,
    pub pci_bus_id: Option<String>,
    pub runtime_suspended: bool,
    pub fan_speed: Option<u32>,
    pub fan_rpm: Option<u32>,
    pub utilization_history: Vec<u32>,
    pub memory_history: Vec<u32>,
    pub pci_link_gen: Option<u32>,
    pub pci_link_width: Option<u32>,
    pub pci_link_gen_max: Option<u32>,
    pub pci_link_width_max: Option<u32>,
    pub power_limit: Option<u32>,
    pub throttle_reasons: Option<String>,
    pub is_throttling: bool,
    pub driver_version: String,
    pub gpu_processes: Vec<GpuProcessInfo>,
}

#[derive(Clone, Debug, Default)]
pub struct ProcessFdInfo {
    pub fd: String,
    pub fd_type: String,
    pub target: String,
}

#[derive(Clone, Debug, Default)]
pub struct ProcessThreadInfo {
    pub tid: String,
    pub name: String,
    pub status: String,
}

#[derive(Clone, Debug, Default)]
pub struct DetailedProcessInfo {
    pub pid: String,
    pub name: String,
    pub user: String,
    pub status: String,
    pub cpu_usage: f32,
    pub memory_rss: u64,
    pub memory_vms: u64,
    pub command: String,
    pub start_time: String,
    pub parent: Option<String>,
    pub environ: Vec<String>,
    pub threads: u32,
    pub file_descriptors: Option<u32>,
    pub sockets_count: Option<u32>,
    pub pipes_count: Option<u32>,
    pub fds: Vec<ProcessFdInfo>,
    pub thread_list: Vec<ProcessThreadInfo>,
    pub cwd: Option<String>,
    pub nice: i32,
    pub io_read_bytes: u64,
    pub io_write_bytes: u64,
    pub cgroup_unit: Option<String>,
    pub memory_pss: Option<u64>,
    pub memory_shared: Option<u64>,
    pub memory_private_dirty: Option<u64>,
    pub memory_swap: Option<u64>,
    pub cpu_affinity: Option<String>,
    pub io_priority: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct CoreInfo {
    pub usage: f32,
    pub freq: u64,
    pub temp: Option<f32>,
}

#[derive(Clone, Debug, Default)]
pub struct DetailedDiskInfo {
    pub name: String,
    pub device: String,
    pub fs: String,
    pub total: u64,
    pub free: u64,
    pub used: u64,
    pub read_rate: u64,
    pub write_rate: u64,
    pub await_ms: f32,
    pub busy_pct: f32,
    pub is_ssd: Option<bool>,
    pub temp: Option<f32>,
    pub health_pct: Option<u8>,
    pub power_cycles: Option<u64>,
    pub inodes_total: Option<u64>,
    pub inodes_used: Option<u64>,
    pub io_scheduler: Option<String>,
    pub mount_options: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ZramInfo {
    pub device: String,
    pub orig_bytes: u64,
    pub compr_bytes: u64,
    pub mem_used_bytes: u64,
    pub algorithm: String,
}

impl ZramInfo {
    pub fn ratio(&self) -> f32 {
        if self.compr_bytes > 0 {
            self.orig_bytes as f32 / self.compr_bytes as f32
        } else {
            0.0
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct DetailedNetInfo {
    pub name: String,
    pub down_rate: u64,
    pub up_rate: u64,
    pub total_down: u64,
    pub total_up: u64,
    pub packets_rx: u64,
    pub packets_tx: u64,
    pub is_up: bool,
    pub link_speed_mbps: Option<u32>,
    pub mtu: Option<u32>,
    pub wifi_signal_dbm: Option<i32>,
    pub wifi_quality: Option<i32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SocketProtocol {
    Tcp,
    Tcp6,
    Udp,
    Udp6,
}

impl SocketProtocol {
    pub fn as_str(&self) -> &'static str {
        match self {
            SocketProtocol::Tcp => "TCP",
            SocketProtocol::Tcp6 => "TCP6",
            SocketProtocol::Udp => "UDP",
            SocketProtocol::Udp6 => "UDP6",
        }
    }
}

#[derive(Clone, Debug)]
pub struct SocketInfo {
    pub protocol: SocketProtocol,
    pub local_addr: String,
    pub local_port: u16,
    pub remote_addr: String,
    pub remote_port: u16,
    pub state: String,
    pub tx_queue: u32,
    pub rx_queue: u32,
    pub retransmits: u32,
    pub inode: u64,
    pub pid: Option<u32>,
    pub process_name: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct SystemTemperatures {
    pub cpu_temp: Option<f32>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SelfOverhead {
    pub cpu_percent: f32,
    pub rss_bytes: u64,
}

#[derive(Clone, Debug)]
pub struct GlobalUsage {
    pub cpu: f32,
    pub mem_used: u64,
    pub mem_total: u64,
    pub mem_cached: u64,
    pub swap_used: u64,
    pub swap_total: u64,
    pub gpu_util: Option<u32>,
    pub net_down: u64,
    pub net_up: u64,
    pub disk_read: u64,
    pub disk_write: u64,
    pub cpu_history: VecDeque<f32>,
    pub mem_history: VecDeque<f32>,
    pub net_down_history: VecDeque<u64>,
    pub net_up_history: VecDeque<u64>,
    pub disk_read_history: VecDeque<u64>,
    pub disk_write_history: VecDeque<u64>,
    pub gpu_history: VecDeque<u32>,
    pub load_average: (f64, f64, f64),
    pub uptime: u64,
    pub mem_details: Option<(String, String, String, String)>,
    pub self_overhead: SelfOverhead,
}

impl Default for GlobalUsage {
    fn default() -> Self {
        Self {
            cpu: 0.0,
            mem_used: 0,
            mem_total: 0,
            mem_cached: 0,
            swap_used: 0,
            swap_total: 0,
            gpu_util: None,
            net_down: 0,
            net_up: 0,
            disk_read: 0,
            disk_write: 0,
            cpu_history: VecDeque::from(vec![0.0; 60]),
            mem_history: VecDeque::from(vec![0.0; 60]),
            net_down_history: VecDeque::from(vec![0; 60]),
            net_up_history: VecDeque::from(vec![0; 60]),
            disk_read_history: VecDeque::from(vec![0; 60]),
            disk_write_history: VecDeque::from(vec![0; 60]),
            gpu_history: VecDeque::from(vec![0; 60]),
            load_average: (0.0, 0.0, 0.0),
            uptime: 0,
            mem_details: None,
            self_overhead: SelfOverhead::default(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SensorInfo {
    pub label: String,
    pub sensor_type: String,
    pub value: f64,
    pub unit: String,
    pub temp: f32,
    pub max: Option<f32>,
    pub limit: Option<f32>,
    pub critical: Option<f32>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PsiMetric {
    pub some_avg10: f32,
    pub some_avg60: f32,
    pub some_avg300: f32,
    pub full_avg10: f32,
    pub full_avg60: f32,
    pub some_total_us: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PressureStallInfo {
    pub available: bool,
    pub cpu: PsiMetric,
    pub memory: PsiMetric,
    pub io: PsiMetric,
}

#[derive(Clone, Debug)]
pub struct DynamicData {
    pub processes: Vec<ProcessInfo>,
    pub detailed_process: Option<DetailedProcessInfo>,
    pub cores: Vec<CoreInfo>,
    pub disks: Vec<DetailedDiskInfo>,
    pub networks: Vec<DetailedNetInfo>,
    pub sockets: Vec<SocketInfo>,
    pub containers: Vec<ContainerInfo>,
    pub gpus: Result<Vec<GpuInfo>, String>,
    pub global_usage: GlobalUsage,
    pub temperatures: SystemTemperatures,
    pub sensors: Vec<SensorInfo>,
    pub battery: Option<BatteryInfo>,
    pub reboot_required: bool,
    pub numa_nodes: Vec<NumaNodeInfo>,
    pub pressure: PressureStallInfo,
    pub zram_devices: Vec<ZramInfo>,
    pub docker_error: Option<String>,
    pub deep: DeepSystemData,
}

impl Default for DynamicData {
    fn default() -> Self {
        Self {
            processes: Vec::new(),
            detailed_process: None,
            cores: Vec::new(),
            disks: Vec::new(),
            networks: Vec::new(),
            sockets: Vec::new(),
            containers: Vec::new(),
            gpus: Ok(Vec::new()),
            global_usage: GlobalUsage::default(),
            temperatures: SystemTemperatures { cpu_temp: None },
            sensors: Vec::new(),
            battery: None,
            reboot_required: false,
            numa_nodes: Vec::new(),
            pressure: PressureStallInfo::default(),
            zram_devices: Vec::new(),
            docker_error: None,
            deep: DeepSystemData::default(),
        }
    }
}

#[derive(Clone, Debug, Default)]
#[allow(dead_code)]
pub struct CgroupSliceInfo {
    pub path: String,
    pub name: String,
    pub cpu_usage_usec: u64,
    pub cpu_pct: f32,
    pub cpu_quota_us: Option<u64>,
    pub cpu_period_us: u64,
    pub nr_periods: u64,
    pub nr_throttled: u64,
    pub throttled_usec: u64,
    pub mem_current: u64,
    pub mem_high: Option<u64>,
    pub mem_max: Option<u64>,
    pub io_read_bytes: u64,
    pub io_write_bytes: u64,
    pub pids_current: u64,
    pub pids_max: Option<u64>,
}

#[derive(Clone, Debug, Default)]
pub struct KernelModuleInfo {
    pub name: String,
    pub size_bytes: u64,
    pub instances: u32,
    pub used_by: String,
    pub state: String,
}

#[derive(Clone, Debug, Default)]
pub struct DmesgEntry {
    pub level: String,
    pub timestamp: String,
    pub message: String,
}

#[derive(Clone, Debug, Default)]
pub struct PortAuditEntry {
    pub proto: String,
    pub addr: String,
    pub port: u16,
    pub process: String,
    pub expected: bool,
}

#[derive(Clone, Debug, Default)]
pub struct SecuritySnapshot {
    pub selinux_status: String,
    pub apparmor_status: String,
    pub failed_logins: Vec<String>,
    pub sudo_events: Vec<String>,
    pub port_audit: Vec<PortAuditEntry>,
}

#[derive(Clone, Debug, Default)]
pub struct FirewallRule {
    pub table: String,
    pub chain: String,
    pub packets: u64,
    pub bytes: u64,
    pub summary: String,
}

#[derive(Clone, Debug, Default)]
pub struct FirewallSnapshot {
    pub backend: String,
    pub rules: Vec<FirewallRule>,
    pub note: String,
}

#[derive(Clone, Debug, Default)]
pub struct SmartDeviceInfo {
    pub device: String,
    pub model: String,
    pub health: String,
    pub temp_c: Option<u32>,
    pub power_on_hours: Option<u64>,
    pub wear_pct: Option<u32>,
    pub reallocated: Option<u64>,
    pub attributes: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default)]
pub struct StoragePoolInfo {
    pub kind: String,
    pub name: String,
    pub state: String,
    pub detail: String,
}

#[derive(Clone, Debug, Default)]
pub struct MountAuditEntry {
    pub mount_point: String,
    pub fs_type: String,
    pub options: String,
    pub issues: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct StorageHealthSnapshot {
    pub smart_devices: Vec<SmartDeviceInfo>,
    pub pools: Vec<StoragePoolInfo>,
    pub mount_audits: Vec<MountAuditEntry>,
    pub note: String,
}

#[derive(Clone, Debug, Default)]
pub struct RouteEntry {
    pub iface: String,
    pub destination: String,
    pub gateway: String,
    pub mask: String,
    pub flags: String,
    pub metric: u32,
}

#[derive(Clone, Debug, Default)]
pub struct ProcNetBwEntry {
    pub pid: u32,
    pub name: String,
    pub rx_bytes_s: u64,
    pub tx_bytes_s: u64,
    pub conn_count: usize,
    pub conn_rate_per_s: f32,
}

#[derive(Clone, Debug, Default)]
pub struct NetworkDeepSnapshot {
    pub dns_servers: Vec<String>,
    pub search_domains: Vec<String>,
    pub routes: Vec<RouteEntry>,
    pub gateway_ip: Option<String>,
    pub gateway_rtt_ms: Option<f32>,
    pub proc_net_bw: Vec<ProcNetBwEntry>,
}

#[derive(Clone, Debug, Default)]
pub struct VirtGuestInfo {
    pub hypervisor: String,
    pub name: String,
    pub state: String,
    pub detail: String,
}

#[derive(Clone, Debug, Default)]
pub struct K8sPodInfo {
    pub namespace: String,
    pub name: String,
    pub state: String,
    pub container: String,
}

#[derive(Clone, Debug, Default)]
pub struct K8sNodeSnapshot {
    pub available: bool,
    pub source: String,
    pub node_name: String,
    pub status: String,
    pub pods: Vec<K8sPodInfo>,
    pub note: String,
}

#[derive(Clone, Debug, Default)]
pub struct ProcEnergyEntry {
    pub pid: u32,
    pub name: String,
    pub cpu_pct: f32,
    pub est_watts: f64,
}

#[derive(Clone, Debug, Default)]
pub struct WakeupEntry {
    pub pid: u32,
    pub name: String,
    pub ctxt_per_s: f64,
    pub nonvol_per_s: f64,
}

#[derive(Clone, Debug, Default)]
pub struct PowerDeepSnapshot {
    pub rapl_watts: Option<f64>,
    pub rapl_domains: Vec<(String, f64)>,
    pub proc_energy: Vec<ProcEnergyEntry>,
    pub wakeups: Vec<WakeupEntry>,
}

#[derive(Clone, Debug, Default)]
pub struct CronEntry {
    pub source: String,
    pub schedule: String,
    pub user: String,
    pub command: String,
}

#[derive(Clone, Debug, Default)]
pub struct DeepSystemData {
    pub cgroup_v2_available: bool,
    pub cgroups: Vec<CgroupSliceInfo>,
    pub kernel_taint_mask: u64,
    pub kernel_taint_flags: Vec<String>,
    pub kernel_modules: Vec<KernelModuleInfo>,
    pub dmesg: Vec<DmesgEntry>,
    pub security: SecuritySnapshot,
    pub firewall: FirewallSnapshot,
    pub storage_health: StorageHealthSnapshot,
    pub network_deep: NetworkDeepSnapshot,
    pub virt_guests: Vec<VirtGuestInfo>,
    pub k8s_node: K8sNodeSnapshot,
    pub power_deep: PowerDeepSnapshot,
}

#[derive(Clone, Debug, Default)]
pub struct BootInfo {
    pub id: String,
    pub timestamp: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TableSort {
    pub column: u8,
    pub ascending: bool,
}

impl TableSort {
    pub fn toggle(&mut self, col: u8, default_asc: bool) {
        if self.column == col {
            self.ascending = !self.ascending;
        } else {
            self.column = col;
            self.ascending = default_asc;
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ProcessHistory {
    pub pid: Option<Pid>,
    pub cpu: VecDeque<u64>,
    pub rss_kib: VecDeque<u64>,
    pub io_kib_s: VecDeque<u64>,
    pub prev_io_bytes: Option<u64>,
}

impl ProcessHistory {
    pub fn clear(&mut self) {
        self.pid = None;
        self.cpu.clear();
        self.rss_kib.clear();
        self.io_kib_s.clear();
        self.prev_io_bytes = None;
    }

    pub fn push_sample(
        &mut self,
        pid: Pid,
        cpu: f32,
        rss_bytes: u64,
        io_bytes: u64,
        max_len: usize,
    ) {
        if self.pid != Some(pid) {
            self.clear();
            self.pid = Some(pid);
        }
        let cap = max_len.max(10);
        let cpu_val = (cpu.clamp(0.0, 100.0) * 10.0).round() as u64;
        let rss_val = rss_bytes / 1024;
        let io_delta_kib = match self.prev_io_bytes.replace(io_bytes) {
            Some(prev) => io_bytes.saturating_sub(prev) / 1024,
            None => 0,
        };
        self.cpu.push_back(cpu_val);
        self.rss_kib.push_back(rss_val);
        self.io_kib_s.push_back(io_delta_kib);
        while self.cpu.len() > cap {
            self.cpu.pop_front();
        }
        while self.rss_kib.len() > cap {
            self.rss_kib.pop_front();
        }
        while self.io_kib_s.len() > cap {
            self.io_kib_s.pop_front();
        }
    }
}

#[derive(Clone, Debug)]
pub struct TableHitArea {
    pub tab: usize,
    pub table_id: u8,
    pub header_row: u16,
    pub data_start_row: u16,
    pub data_end_row: u16,
    pub left: u16,
    pub right: u16,
    pub col_bounds: Vec<(u16, u16)>,
    pub row_offset: usize,
    pub data_len: usize,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ModalHitKind {
    Palette,
    Help,
    Alerts,
    Settings,
    Signal,
    Ioprio,
    Affinity,
    Viewer,
}

#[derive(Clone, Debug)]
pub struct ModalHitArea {
    pub kind: ModalHitKind,
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
    pub list_start_row: u16,
    pub row_step: u16,
    pub item_count: usize,
    pub scroll_offset: usize,
}

#[derive(Clone, Debug, Default)]
pub struct UiHitMap {
    pub compact: bool,
    pub tables: Vec<TableHitArea>,
    pub modal: Option<ModalHitArea>,
}

impl UiHitMap {
    pub fn clear(&mut self) {
        self.tables.clear();
        self.modal = None;
    }
}

#[derive(Clone, Default)]
pub struct AppState {
    pub active_tab: usize,
    pub process_table_state: TableState,
    pub container_table_state: TableState,
    pub services_table_state: TableState,
    pub logs_table_state: TableState,
    pub config_table_state: TableState,
    pub selected_pid: Option<Pid>,
    pub system_info: Vec<(String, String)>,
    pub dynamic_data: DynamicData,
    pub sort_by: ProcessSortBy,
    pub sort_ascending: bool,
    pub filter_text: String,
    pub show_system_processes: bool,
    pub paused: bool,
    pub services: Vec<ServiceInfo>,
    pub services_loaded: bool,
    pub logs: Vec<LogEntry>,
    pub logs_loaded: bool,
    pub boots: Vec<BootInfo>,
    pub boots_loaded: bool,
    pub current_boot_idx: usize,
    pub config_items: Vec<ConfigItem>,
    pub config_loaded: bool,
    pub sysctl_items: Vec<ConfigItem>,
    pub sysctl_table_state: TableState,
    pub config_subtab: usize,
    pub editing_service: Option<usize>,
    pub editing_config: Option<usize>,
    pub edit_buffer: String,
    pub has_sudo: bool,
    pub log_filter: String,
    pub service_status_modal: Option<(String, String)>,
    pub editing_filter: bool,
    pub current_theme: usize,
    pub pending_kill_pid: Option<Pid>,
    pub signal_modal: Option<(Pid, String, usize)>,
    pub affinity_modal: Option<(Pid, String, Vec<bool>, usize)>,
    pub ioprio_modal: Option<(Pid, String, usize)>,
    pub viewing_log: Option<LogEntry>,
    pub pending_config_confirmation: Option<(usize, String)>,
    pub pending_service_action: Option<(String, String)>,
    pub pending_container_action: Option<(String, String, String)>,
    pub viewing_container_logs: Option<(String, String, Vec<String>, usize)>,
    pub pending_grub_update_confirmation: bool,
    pub language: crate::language::Language,
    pub process_tree_mode: bool,
    pub process_detail_subtab: usize,
    pub process_detail_scroll: usize,
    pub network_socket_scroll: usize,
    pub socket_filter: String,
    pub timers: Vec<SystemTimerInfo>,
    pub timers_loaded: bool,
    pub timers_table_state: TableState,
    pub boot_blame: Vec<BootBlameEntry>,
    pub boot_blame_table_state: TableState,
    pub user_services_mode: bool,
    pub services_subtab: usize,
    pub user_sessions: Vec<UserSessionInfo>,
    pub user_sessions_loaded: bool,
    pub cpu_cores_scroll: usize,
    pub selected_gpu_idx: usize,
    pub show_settings_modal: bool,
    pub settings_selected_idx: usize,
    pub temp_unit_fahrenheit: bool,
    pub default_tab: usize,
    pub transparent_background: bool,
    pub refresh_rate_ms: u64,
    pub replay_status: Option<String>,
    pub replay_frames: Vec<crate::snapshot::FlightFrame>,
    pub replay_idx: usize,
    pub replay_playing: bool,
    pub replay_speed: f32,
    pub replay_range_start: Option<usize>,
    pub replay_range_end: Option<usize>,
    pub data_generation: u64,
    pub terminal_focused: bool,
    pub keymap: crate::keymap::KeyMap,
    pub show_command_palette: bool,
    pub palette_query: String,
    pub palette_selected_idx: usize,
    pub show_help_overlay: bool,
    pub help_scroll: usize,
    pub selected_pids: std::collections::BTreeSet<Pid>,
    pub batch_signal_pids: Vec<Pid>,
    pub saved_filters: Vec<(String, String)>,
    pub active_saved_filter_idx: Option<usize>,
    pub process_history: ProcessHistory,
    pub pinned_processes: Vec<String>,
    pub pinned_services: Vec<String>,
    pub compact_mode: bool,
    pub no_color: bool,
    pub custom_themes: Vec<crate::ui::colors::CustomTheme>,
    pub disk_sort: TableSort,
    pub net_sort: TableSort,
    pub socket_sort: TableSort,
    pub service_sort: TableSort,
    pub log_sort: TableSort,
    pub config_sort: TableSort,
    pub container_sort: TableSort,
    pub sensor_sort: TableSort,
    pub ui_hit_map: UiHitMap,
    pub last_mouse_click: Option<(std::time::Instant, u16, u16)>,
    pub alerts: crate::alerts::AlertSnapshot,
    pub alert_rules: crate::alerts::AlertRules,
    pub show_alerts_modal: bool,
    pub alerts_scroll: usize,
    pub alert_banner_dismissed: bool,
    pub last_seen_alert_count: u64,
    pub clear_alerts_requested: bool,
    pub disks_subtab: usize,
    pub disks_detail_scroll: usize,
    pub network_subtab: usize,
    pub network_deep_scroll: usize,
    pub net_iface_history: std::collections::HashMap<String, (VecDeque<u64>, VecDeque<u64>)>,
    pub system_subtab: usize,
    pub system_detail_scroll: usize,
    pub dmesg_level_filter: u8,
    pub containers_subtab: usize,
    pub containers_detail_scroll: usize,
    pub sensors_subtab: usize,
    pub sensors_detail_scroll: usize,
    pub cgroups_scroll: usize,
    pub cgroups_sort: TableSort,
    pub cron_entries: Vec<CronEntry>,
    pub cron_table_state: TableState,
    pub dry_run: bool,
    pub undo_stack: Vec<crate::admin::UndoEntry>,
    pub bootloader_backups: Vec<crate::admin::BootloaderBackup>,
    pub pending_bootloader_rollback: Option<crate::admin::BootloaderBackup>,
    pub pending_sudo_prompt: Option<String>,
    pub sudo_reexec_requested: bool,
}

#[derive(Clone, Debug, Default)]
pub struct NumaNodeInfo {
    pub id: usize,
    pub cpus: Vec<usize>,
    pub cpu_list_str: String,
    pub mem_total_bytes: u64,
    pub mem_used_bytes: u64,
    pub mem_free_bytes: u64,
    pub mem_cached_bytes: u64,
    pub numa_hit: Option<u64>,
    pub numa_miss: Option<u64>,
}

#[derive(Clone, Debug, Default)]
pub struct BatteryInfo {
    pub name: String,
    pub status: String,
    pub capacity: u32,
    pub power_watts: Option<f64>,
    pub voltage_volts: Option<f64>,
    pub energy_full_wh: Option<f64>,
    pub energy_design_wh: Option<f64>,
    pub cycle_count: Option<u32>,
    pub health_percent: Option<f32>,
    pub technology: Option<String>,
    pub model_name: Option<String>,
    pub ac_online: bool,
    pub cpu_governor: Option<String>,
    pub cpu_driver: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct SystemTimerInfo {
    pub next: String,
    pub left: String,
    pub last: String,
    pub passed: String,
    pub unit: String,
    pub activates: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BootBlameEntry {
    pub duration: String,
    pub unit: String,
}

#[derive(Clone, Debug, Default)]
pub struct UserSessionInfo {
    pub user: String,
    pub line: String,
    pub login_time: String,
    pub host: String,
}

#[derive(Clone, Debug)]
pub struct ServiceInfo {
    pub name: String,
    pub status: String,
    pub enabled: bool,
    pub can_start: bool,
    pub can_stop: bool,
}

impl Default for ServiceInfo {
    fn default() -> Self {
        Self {
            name: String::new(),
            status: "unknown".to_string(),
            enabled: false,
            can_start: false,
            can_stop: false,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct LogEntry {
    pub timestamp: String,
    pub level: String,
    pub service: String,
    pub message: String,
}

#[derive(Clone, Debug, Default)]
pub struct ConfigItem {
    pub key: String,
    pub value: String,
    pub original_value: String,
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub enum ProcessSortBy {
    Pid,
    Name,
    Cgroup,
    User,
    Nice,
    #[default]
    Cpu,
    Memory,
    DiskRead,
    DiskWrite,
    General,
}

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub safe_mode: bool,
    pub refresh_rate_ms: u64,
    pub history_length: usize,
    pub enable_docker: bool,
    pub enable_gpu_monitoring: bool,
    pub enable_network_monitoring: bool,
    pub language: crate::language::Language,
    pub theme: usize,
    pub telemetry: bool,
    pub temp_unit_fahrenheit: bool,
    pub default_tab: usize,
    pub process_tree_view: bool,
    pub transparent_background: bool,
    pub compact_mode: bool,
    pub no_color: bool,
    pub keybindings: std::collections::HashMap<String, String>,
    pub saved_filters: Vec<(String, String)>,
    pub pinned_processes: Vec<String>,
    pub pinned_services: Vec<String>,
    pub alert_rules: crate::alerts::AlertRules,
    pub watch_count: usize,
    pub watch_json: bool,
    pub record_path: Option<String>,
    pub record_interval_ms: u64,
    pub record_max_bytes: u64,
    pub record_rotations: usize,
    pub stream_count: usize,
    pub replay_path: Option<String>,
    pub dry_run: bool,
}
