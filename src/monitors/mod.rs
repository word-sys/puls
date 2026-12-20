pub mod container_monitor;
pub mod deep_system;
pub mod gpu_monitor;
pub mod network_sockets;
pub mod numa_monitor;
pub mod power_monitor;
pub mod system_monitor;

pub use container_monitor::ContainerMonitor;
pub use deep_system::DeepSystemMonitor;
pub use gpu_monitor::GpuMonitor;
pub use numa_monitor::NumaMonitor;
pub use power_monitor::PowerMonitor;
pub use system_monitor::SystemMonitor;

use std::sync::{Arc, Mutex};

use crate::types::{AppConfig, DynamicData, GlobalUsage};
use crate::utils::update_history;

pub struct DataCollector {
    system_monitor: SystemMonitor,
    gpu_monitor: GpuMonitor,
    container_monitor: ContainerMonitor,
    power_monitor: PowerMonitor,
    numa_monitor: NumaMonitor,
    deep_monitor: DeepSystemMonitor,
    config: AppConfig,
    gpu_skip_counter: u8,
    cached_gpu_util: Option<u32>,
}

impl DataCollector {
    pub fn new(config: AppConfig) -> Self {
        Self {
            system_monitor: SystemMonitor::new(),
            gpu_monitor: GpuMonitor::new(),
            container_monitor: ContainerMonitor::new(),
            power_monitor: PowerMonitor::new(),
            numa_monitor: NumaMonitor::new(),
            deep_monitor: DeepSystemMonitor::new(),
            config,
            gpu_skip_counter: 0,
            cached_gpu_util: None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn collect_data(
        &mut self,
        selected_pid: Option<crate::types::Pid>,
        show_system_processes: bool,
        filter: &str,
        sort_by: &crate::types::ProcessSortBy,
        sort_ascending: bool,
        tree_mode: bool,
        mut prev_global_usage: GlobalUsage,
        active_tab: usize,
        active_subtab: usize,
    ) -> DynamicData {
        self.system_monitor.refresh_core_metrics();

        let need_procs = active_tab == 0
            || active_tab == 1
            || active_tab == 7
            || (active_tab == 12 && active_subtab == 1);
        let processes = if need_procs {
            let mut procs = self
                .system_monitor
                .update_processes(show_system_processes, filter);
            if tree_mode && active_tab == 1 {
                crate::monitors::system_monitor::build_process_tree(
                    &mut procs,
                    sort_by,
                    sort_ascending,
                    self.system_monitor.get_total_memory(),
                );
            } else {
                crate::monitors::system_monitor::sort_processes(
                    &mut procs,
                    sort_by,
                    sort_ascending,
                    self.system_monitor.get_total_memory(),
                );
            }
            procs
        } else {
            Vec::new()
        };

        let detailed_process = if active_tab == 1 && selected_pid.is_some() {
            selected_pid.and_then(|pid| self.system_monitor.get_detailed_process(pid))
        } else {
            None
        };

        let cores = if active_tab == 1 || active_tab == 2 {
            self.system_monitor.get_cores()
        } else {
            Vec::new()
        };

        let (disks, total_disk_read, total_disk_write) = self
            .system_monitor
            .collect_disk_metrics(active_tab == 4 || active_tab == 0);

        let (networks, total_net_down, total_net_up) = if self.config.enable_network_monitoring {
            if active_tab == 0 || active_tab == 5 {
                let nets = self.system_monitor.get_networks();
                let (down, up) = self.system_monitor.calculate_total_network_io(&nets);
                (nets, down, up)
            } else {
                let (down, up) = self.system_monitor.collect_network_totals_only();
                (Vec::new(), down, up)
            }
        } else {
            (Vec::new(), 0, 0)
        };

        let need_sockets = (active_tab == 5 || (active_tab == 7 && active_subtab == 2))
            && self.config.enable_network_monitoring;
        let sockets = if need_sockets {
            network_sockets::get_active_sockets()
        } else {
            Vec::new()
        };

        let (containers, docker_error) =
            if self.config.enable_docker && (active_tab == 11 || active_tab == 0) {
                if self.container_monitor.is_available() {
                    match self
                        .container_monitor
                        .get_containers(self.config.get_operation_timeout().as_millis() as u64)
                    {
                        Ok(containers) => (containers, None),
                        Err(e) => (Vec::new(), Some(e)),
                    }
                } else {
                    (Vec::new(), self.container_monitor.init_error.clone())
                }
            } else {
                (Vec::new(), None)
            };

        let gpu_visible = active_tab == 0 || active_tab == 1 || active_tab == 6;
        let (gpus, gpu_util) = if !self.config.enable_gpu_monitoring {
            (
                Err("GPU monitoring disabled by configuration".to_string()),
                None,
            )
        } else if !self.gpu_monitor.is_available() {
            (Err("GPU monitoring unavailable".to_string()), None)
        } else if gpu_visible {
            self.gpu_skip_counter = 0;
            let res = self
                .gpu_monitor
                .get_gpu_info(active_tab == 6, active_tab == 6 || active_tab == 0);
            let util = match &res {
                Ok(gpu_list) => {
                    self.gpu_monitor
                        .update_gpu_history(gpu_list, self.config.history_length);
                    self.gpu_monitor.get_primary_gpu_utilization(gpu_list)
                }
                Err(_) => None,
            };
            self.cached_gpu_util = util;
            (res, util)
        } else {
            #[allow(clippy::manual_is_multiple_of)]
            let refresh_now = self.gpu_skip_counter % 3 == 0;
            self.gpu_skip_counter = self.gpu_skip_counter.wrapping_add(1);
            if refresh_now {
                if let Ok(gpu_list) = self.gpu_monitor.get_gpu_info(false, false) {
                    self.gpu_monitor
                        .update_gpu_history(&gpu_list, self.config.history_length);
                    self.cached_gpu_util = self.gpu_monitor.get_primary_gpu_utilization(&gpu_list);
                }
            }
            (Err("Not on GPU tab".to_string()), self.cached_gpu_util)
        };

        let temperatures = self.system_monitor.get_temperatures();
        let sensors = if active_tab == 12 {
            self.system_monitor.get_sensors()
        } else {
            Vec::new()
        };

        let mut global_usage = self.system_monitor.get_global_usage(
            total_net_down,
            total_net_up,
            total_disk_read,
            total_disk_write,
            gpu_util,
        );

        update_history(
            &mut prev_global_usage.cpu_history,
            global_usage.cpu,
            self.config.history_length,
        );
        update_history(
            &mut prev_global_usage.mem_history,
            (global_usage.mem_used as f64 / global_usage.mem_total as f64 * 100.0) as f32,
            self.config.history_length,
        );
        update_history(
            &mut prev_global_usage.net_down_history,
            total_net_down,
            self.config.history_length,
        );
        update_history(
            &mut prev_global_usage.net_up_history,
            total_net_up,
            self.config.history_length,
        );
        update_history(
            &mut prev_global_usage.disk_read_history,
            total_disk_read,
            self.config.history_length,
        );
        update_history(
            &mut prev_global_usage.disk_write_history,
            total_disk_write,
            self.config.history_length,
        );

        if let Some(gpu_util_val) = gpu_util {
            update_history(
                &mut prev_global_usage.gpu_history,
                gpu_util_val,
                self.config.history_length,
            );
        }

        global_usage.cpu_history = prev_global_usage.cpu_history;
        global_usage.mem_history = prev_global_usage.mem_history;
        global_usage.net_down_history = prev_global_usage.net_down_history;
        global_usage.net_up_history = prev_global_usage.net_up_history;
        global_usage.disk_read_history = prev_global_usage.disk_read_history;
        global_usage.disk_write_history = prev_global_usage.disk_write_history;
        global_usage.gpu_history = prev_global_usage.gpu_history;

        let battery = if matches!(active_tab, 0 | 1 | 12) {
            self.power_monitor.get_battery_info()
        } else {
            None
        };
        let reboot_required = if matches!(active_tab, 0 | 1 | 7) {
            std::path::Path::new("/var/run/reboot-required").exists()
                || std::path::Path::new("/run/reboot-required").exists()
        } else {
            false
        };
        let numa_nodes = if active_tab == 2 {
            self.numa_monitor.get_numa_nodes()
        } else {
            Vec::new()
        };
        let pressure = if matches!(active_tab, 0 | 2 | 3 | 4) {
            crate::sys::procfs::read_pressure_stall_info()
        } else {
            crate::types::PressureStallInfo::default()
        };
        let zram_devices = if matches!(active_tab, 0 | 3 | 4) {
            crate::sys::sysfs::read_zram_devices()
        } else {
            Vec::new()
        };

        let deep =
            self.deep_monitor
                .collect_for_view(active_tab, active_subtab, &sockets, &processes);

        DynamicData {
            processes,
            detailed_process,
            cores,
            disks,
            networks,
            sockets,
            containers,
            gpus,
            global_usage,
            temperatures,
            sensors,
            battery,
            reboot_required,
            numa_nodes,
            pressure,
            zram_devices,
            docker_error,
            deep,
        }
    }

    pub fn get_system_info(&self) -> Vec<(String, String)> {
        let mut info = self.system_monitor.get_system_info();

        if self.config.safe_mode {
            info.push(("Mode".to_string(), "Safe Mode".to_string()));
        }

        if let Some(ref bat) = self.power_monitor.get_battery_info() {
            if let Some(ref gov) = bat.cpu_governor {
                let driver_str = bat.cpu_driver.as_deref().unwrap_or("unknown");
                info.push((
                    "CPU Governor".to_string(),
                    format!("{} ({})", gov, driver_str),
                ));
            }
            let ac_str = if bat.ac_online {
                "Connected"
            } else {
                "Disconnected"
            };
            info.push((
                "Power Source".to_string(),
                format!("Battery {} (AC: {})", bat.name, ac_str),
            ));
        }

        let numa_nodes = self.numa_monitor.get_numa_nodes();
        if !numa_nodes.is_empty() {
            info.push((
                "NUMA Nodes".to_string(),
                format!("{} Node(s)", numa_nodes.len()),
            ));
            for n in &numa_nodes {
                let mem_str = format!(
                    "{} / {}",
                    crate::utils::format_size(n.mem_used_bytes),
                    crate::utils::format_size(n.mem_total_bytes)
                );
                let cpus_summary = if n.cpu_list_str.is_empty() {
                    format!("{} cores", n.cpus.len())
                } else {
                    format!("cores {} ({} total)", n.cpu_list_str, n.cpus.len())
                };
                let hit_str = if let (Some(h), Some(m)) = (n.numa_hit, n.numa_miss) {
                    let total = h + m;
                    if total > 0 {
                        format!(" | Hits: {:.1}%", (h as f64 / total as f64) * 100.0)
                    } else {
                        String::new()
                    }
                } else {
                    String::new()
                };
                info.push((
                    format!("  └─ Node {}", n.id),
                    format!("{} | RAM: {}{}", cpus_summary, mem_str, hit_str),
                ));
            }
        }

        let mut features = Vec::new();
        if self.config.enable_docker && self.container_monitor.is_available() {
            features.push("Docker");
        }
        if self.config.enable_gpu_monitoring && self.gpu_monitor.is_available() {
            features.push("GPU");
        }
        if self.config.enable_network_monitoring {
            features.push("Network");
        }

        if !features.is_empty() {
            info.push(("Features".to_string(), features.join(", ")));
        }

        info
    }

    pub fn logical_core_count(&self) -> usize {
        self.system_monitor.logical_core_count()
    }

    pub fn collect_watch_data(&mut self, prev_global_usage: GlobalUsage) -> DynamicData {
        let mut data = self.collect_data(
            None,
            true,
            "",
            &crate::types::ProcessSortBy::Cpu,
            false,
            false,
            prev_global_usage,
            0,
            0,
        );
        data.disks = self.system_monitor.collect_disk_metrics(true).0;
        if self.config.enable_docker && self.container_monitor.is_available() {
            if let Ok(containers) = self
                .container_monitor
                .get_containers(self.config.get_operation_timeout().as_millis() as u64)
            {
                data.containers = containers;
            }
        }
        data
    }

    pub fn start_container(&self, id: &str) -> Result<(), String> {
        self.container_monitor.start_container(id)
    }

    pub fn stop_container(&self, id: &str) -> Result<(), String> {
        self.container_monitor.stop_container(id)
    }

    pub fn restart_container(&self, id: &str) -> Result<(), String> {
        self.container_monitor.restart_container(id)
    }

    pub fn pause_container(&self, id: &str) -> Result<(), String> {
        self.container_monitor.pause_container(id)
    }

    pub fn unpause_container(&self, id: &str) -> Result<(), String> {
        self.container_monitor.unpause_container(id)
    }

    pub fn get_container_logs(&self, id: &str) -> Result<Vec<String>, String> {
        self.container_monitor.get_container_logs(id)
    }
}

pub type SharedDataCollector = Arc<Mutex<DataCollector>>;
