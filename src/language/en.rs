use std::collections::HashMap;

pub(super) fn dict() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    map.insert("tab.dashboard", "1:Dashboard");
    map.insert("tab.process", "2:Processes");
    map.insert("tab.cpu", "3:CPU");
    map.insert("tab.memory", "4:Memory");
    map.insert("tab.disks", "5:Disks");
    map.insert("tab.network", "6:Network");
    map.insert("tab.gpu", "7:GPU");
    map.insert("tab.system", "8:System");
    map.insert("tab.services", "9:Services");
    map.insert("tab.logs", "0:Logs");
    map.insert("tab.config", "-:Config");
    map.insert("tab.containers", "=:Docker");
    map.insert("tab.sensors", "+:Sensors");
    map.insert("tab.cgroups", "\\:Cgroups");
    map.insert("title.cgroups", "cgroup v2 Slices");
    map.insert(
        "help.cgroups",
        "q: Quit | Up/Down/PgUp/PgDn: Scroll | Click Header: Sort",
    );
    map.insert("title.config", "Configuration");
    map.insert("title.puls", "PULS - System Monitor & Admin Tool");
    map.insert("title.cpu", "CPU");
    map.insert("title.memory", "Memory");
    map.insert("title.gpu", "GPU");
    map.insert("title.network", "Network I/O");
    map.insert("title.disk", "Disk I/O");
    map.insert("title.processes", "Processes");
    map.insert("title.system_overview", "System Overview");
    map.insert("title.system_info", "System Information");
    map.insert("title.process_stats", "Process Statistics");
    map.insert("title.containers", "Containers");
    map.insert("title.sensors", "Sensors");
    map.insert("title.cpu_cores", "CPU Cores");
    map.insert("title.disks", "Disks");
    map.insert("title.networks", "Networks");
    map.insert("title.gpus", "GPUs");
    map.insert("title.services", "System Services");
    map.insert("title.logs", "System Logs");
    map.insert("title.grub", "GRUB Settings");
    map.insert("title.network_config", "Network Configuration");
    map.insert("title.kernel", "Kernel Parameters");
    map.insert("header.pid", "PID");
    map.insert("header.name", "Name");
    map.insert("header.user", "User");
    map.insert("header.cpu", "CPU %");
    map.insert("header.memory", "Memory");
    map.insert("header.disk_read", "Disk Read");
    map.insert("header.disk_write", "Disk Write");
    map.insert("header.service", "Service");
    map.insert("header.status", "Status");
    map.insert("header.enabled", "Enabled");
    map.insert("header.uptime", "Uptime");
    map.insert("header.timestamp", "Timestamp");
    map.insert("header.level", "Level");
    map.insert("header.message", "Message");
    map.insert("status.running", "Running");
    map.insert("status.stopped", "Stopped");
    map.insert("status.failed", "Failed");
    map.insert("status.inactive", "Inactive");
    map.insert("status.activating", "Activating");
    map.insert("status.deactivating", "Deactivating");
    map.insert("status.enabled", "Enabled");
    map.insert("status.disabled", "Disabled");
    map.insert("status.active", "Active");
    map.insert("status.paused", "[PAUSED]");
    map.insert("health.idle", "IDLE");
    map.insert("health.normal", "NORMAL");
    map.insert("health.high", "HIGH");
    map.insert("health.overload", "OVERLOAD");
    map.insert("health.critical", "CRITICAL");
    map.insert("health.healthy", "HEALTHY");
    map.insert("health.moderate", "MODERATE");
    map.insert("alert.title", "ALERTS");
    map.insert("alert.high_cpu", "HIGH CPU!");
    map.insert("alert.high_memory", "HIGH MEMORY!");
    map.insert("alert.critical_memory", "CRITICAL MEMORY!");
    map.insert("alert.disk_critical", "DISK CRITICAL!");
    map.insert("alert.service_down", "SERVICE DOWN!");
    map.insert(
        "help.main",
        "q:Quit | Tab/1-9:Navigate | ↑↓:Select | p:Pause | t:Theme | L:Lang | k:Kill | /:Search",
    );
    map.insert(
        "help.paused",
        "[PAUSED] Resume: p | Quit: q | Tabs: 1-9,0 | Navigate: ↑↓ | Details: Enter",
    );
    map.insert("help.services", "↑↓: Navigate | Start: s | Stop: x | Restart: r | Enable: e | Disable: d | Edit: v | Quit: q");
    map.insert(
        "help.logs",
        "↑↓: Navigate | Filter: f | Clear: c | Export: e | Search: / | Quit: q",
    );
    map.insert(
        "help.config",
        "↑↓: Navigate | Edit: e | Save: Ctrl+S | Revert: R | Quit: q",
    );
    map.insert("log.debug", "DEBUG");
    map.insert("log.info", "INFO");
    map.insert("log.warning", "WARNING");
    map.insert("log.error", "ERROR");
    map.insert("log.critical", "CRITICAL");
    map.insert("action.start", "Start");
    map.insert("action.stop", "Stop");
    map.insert("action.restart", "Restart");
    map.insert("action.reload", "Reload");
    map.insert("action.enable", "Enable");
    map.insert("action.disable", "Disable");
    map.insert("action.status", "Status");
    map.insert("action.logs", "View Logs");
    map.insert("action.edit", "Edit");
    map.insert("action.save", "Save");
    map.insert("action.cancel", "Cancel");
    map.insert("info.hostname", "Hostname");
    map.insert("info.kernel", "Kernel");
    map.insert("info.uptime", "Uptime");
    map.insert("info.load", "Load Average");
    map.insert("info.cores", "CPU Cores");
    map.insert("info.threads", "Threads");
    map.insert("info.memory_total", "Total Memory");
    map.insert("info.memory_used", "Used Memory");
    map.insert("info.memory_available", "Available Memory");
    map.insert("info.swap_total", "Swap Total");
    map.insert("info.swap_used", "Swap Used");
    map.insert("config.grub_timeout", "GRUB Timeout");
    map.insert("config.grub_default", "GRUB Default Entry");
    map.insert("config.grub_cmd", "Kernel Command Line");
    map.insert("config.hostname", "Hostname");
    map.insert("config.timezone", "Timezone");
    map.insert("config.dns", "DNS Servers");
    map.insert("config.ntp", "NTP Service");
    map.insert("msg.success", "Success");
    map.insert("msg.error", "Error");
    map.insert("msg.warning", "Warning");
    map.insert("msg.confirm", "Confirm");
    map.insert("msg.loading", "Loading...");
    map.insert("msg.saved", "Configuration saved");
    map.insert("msg.failed", "Operation failed");
    map.insert("msg.unsaved", "Unsaved changes");
    map.insert("msg.container_disabled", "Container monitoring is disabled");
    map.insert("msg.no_containers", "No containers running");
    map.insert("status.sleeping", "Sleeping");
    map.insert("status.zombie", "Zombie");
    map.insert("status.other", "Other");
    map.insert("memory.healthy", "HEALTHY");
    map.insert("memory.moderate", "MODERATE");
    map.insert("memory.high", "HIGH");
    map.insert("memory.critical", "CRITICAL");
    map.insert("memory.comfortable", "COMFORTABLE");
    map.insert("memory.tight", "TIGHT");
    map.insert("efficiency.optimal", "OPTIMAL");
    map.insert("efficiency.good", "GOOD");
    map.insert("efficiency.fair", "FAIR");
    map.insert("efficiency.poor", "POOR");
    map.insert("label.load", "Load");
    map.insert("label.efficiency", "Eff");
    map.insert("label.available", "Available");
    map.insert("label.na", "N/A");
    map.insert("msg.no_cpu_info", "No CPU core information available");
    map.insert(
        "msg.network_disabled_safe",
        "Network monitoring is disabled in safe mode",
    );
    map.insert(
        "msg.docker_disabled_or_none",
        "No containers running or Docker not detected",
    );
    map.insert("msg.docker_unavailable", "Docker Unavailable");
    map.insert(
        "msg.gpu_disabled_safe",
        "GPU monitoring is disabled in safe mode",
    );
    map.insert("msg.no_gpus_found", "No supported GPUs found");
    map.insert("msg.no_services", "No services available");
    map.insert("msg.no_logs", "No logs available");
    map.insert("msg.no_config", "No configuration items available");
    map.insert("msg.no_sensors", "No sensor data available");
    map.insert("msg.loading_process_details", "Loading process details...");
    map.insert(
        "title.confirm_config_change",
        "Confirm Configuration Change",
    );
    map.insert(
        "title.process_filter",
        "Process Filter (Press Esc to Clear)",
    );
    map.insert("title.network_interfaces", "Network Interfaces");
    map.insert("title.ram_usage", "RAM Usage");
    map.insert("title.swap_usage", "Swap Usage");
    map.insert("title.details", "Details");
    map.insert("title.hardware_sensors", "Hardware Sensors");
    map.insert("title.diagnostics", "Diagnostics");
    map.insert(
        "msg.diagnostics_nominal",
        "All parameters nominal. No active issues detected.",
    );
    map.insert("msg.failed_service", "Failed Service");
    map.insert("msg.critical_storage", "Critical Storage");
    map.insert("msg.high_cpu_temp", "High CPU Temperature");
    map.insert("msg.high_mem_pressure", "High Memory Pressure");
    map.insert(
        "help.dashboard",
        "q: Quit | Tab/1-9: Navigate | p: Pause | t: Theme",
    );
    map.insert(
        "help.process",
        "q: Quit | ↑↓: Select | t: Tree | k: Signal | [/]: Renice | Enter: Details | /: Filter",
    );
    map.insert(
        "help.logs",
        "q: Quit | ↑↓: Navigate | Enter: View | /: Filter | </>: Switch Boot",
    );
    map.insert(
        "help.config",
        "q: Quit | ↑↓: Navigate | Enter: Edit | u: Update GRUB | Esc: Cancel",
    );
    map.insert("help.containers", "q: Quit | ↑↓: Navigate | l: View Logs");
    map.insert(
        "help.sensors",
        "q: Quit | Tab/1-9: Navigate | p: Pause | t: Theme",
    );
    map.insert("settings.title", "Application Settings (F2)");
    map.insert(
        "settings.auto_save",
        "Preferences are automatically saved to ~/.config/puls/config.ini",
    );
    map.insert(
        "settings.help",
        "↑↓/Wheel: Select | ←→/Enter: Change | Esc/F2/S: Close",
    );
    map.insert("settings.refresh_interval", "Refresh Interval");
    map.insert("settings.temp_units", "Temperature Units");
    map.insert("settings.active_theme", "Active Theme");
    map.insert("settings.default_tab", "Default Startup Tab");
    map.insert("settings.process_hierarchy", "Process Hierarchy");
    map.insert("settings.interface_language", "Interface Language");
    map.insert("settings.tree_hierarchy", "Tree Hierarchy");
    map.insert("settings.flat_list", "Flat List");
    map.insert("modal.kill_title", "[*] Kill Process");
    map.insert(
        "modal.kill_confirm",
        "Kill process {}?\\n\\ny: Yes  |  n/Esc: Cancel",
    );
    map.insert("modal.signal_title", "Send Signal");
    map.insert("modal.signal_target", "Target: {} (PID {})");
    map.insert(
        "modal.signal_help",
        "Select signal (↑↓: Move | Enter: Send | Esc: Cancel):",
    );
    map.insert("modal.service_title", "[*] {} Service");
    map.insert(
        "modal.service_confirm",
        "{} service '{}'?\\n\\ny: Yes  |  n/Esc: Cancel",
    );
    map.insert("modal.container_title", "[*] {} Container");
    map.insert(
        "modal.container_confirm",
        "{} container '{}' ({})?\\n\\ny: Confirm  |  n/Esc: Cancel",
    );
    map.insert(
        "modal.container_logs_title",
        "Container Logs: {} [{}] (Esc to close)",
    );
    map.insert("modal.status_title", "Status: {} (Esc to close)");
    map.insert("modal.log_details_title", "Log Entry Details");
    map.insert(
        "modal.grub_warning",
        "[*] WARNING: System Configuration Changes Pending",
    );
    map.insert("modal.grub_desc1", "You are about to write changes directly to system files and rebuild the bootloader config.");
    map.insert(
        "modal.grub_desc2",
        "Please review the proposed parameter transformations below:",
    );
    map.insert("modal.grub_pending", "Pending Transformations:");
    map.insert("modal.grub_no_changes", "  (No changes detected)");
    map.insert(
        "modal.grub_confirm_q",
        "Are you sure you want to write these changes and rebuild GRUB?",
    );
    map.insert("modal.grub_yes", "[y] Yes, Apply & Rebuild");
    map.insert("modal.grub_cancel", "[n/Esc] Cancel");
    map.insert(
        "modal.grub_root_required",
        "Root/Sudo privileges are required to apply these changes.",
    );
    map.insert("modal.grub_close", "[Esc] Close");
    map.insert("modal.grub_title", "Rebuild & Update Bootloader (GRUB)");
    map.insert("modal.config_current", "Current Value:");
    map.insert("modal.config_new", "New Value:");
    map.insert("modal.config_confirm", "[Enter/Y] Confirm");
    map.insert("modal.config_cancel", "[Esc/N] Cancel");
    map.insert("modal.close_hint", "[Enter / Esc] Close");
    map.insert("modal.read_only", "(Read-Only)");
    map.insert("dashboard.cpu_history", "CPU History (60s)");
    map.insert("dashboard.mem_history", "Memory History (60s)");
    map.insert("dashboard.top_processes", "Top Processes");
    map.insert("dashboard.storage", "Storage");
    map.insert("overview.status", "Status");
    map.insert("overview.load", "Load");
    map.insert("overview.eff", "Eff");
    map.insert("overview.free", "FREE");
    map.insert("overview.up", "Up");
    map.insert("overview.procs", "Procs");
    map.insert("overview.reboot_required", "[REBOOT REQUIRED]");
    map.insert("overview.throttled", "THROTTLED");
    map.insert("cpu.overview", "CPU Overview");
    map.insert("cpu.usage_history", "Usage History (60s)");
    map.insert("cpu.total_usage", "Total Usage");
    map.insert("cpu.frequency", "Frequency:");
    map.insert("cpu.bogomips", "BogoMIPS:");
    map.insert("cpu.l1_cache", "L1 Cache:");
    map.insert("cpu.l2_cache", "L2 Cache:");
    map.insert("cpu.l3_cache", "L3 Cache:");
    map.insert("cpu.virtualization", "Virtualization:");
    map.insert("cpu.package", "Package:");
    map.insert("cpu.avg_core", "Avg Core:");
    map.insert("cpu.max_core", "Max Core:");
    map.insert("cpu.load_avg", "Load Average:");
    map.insert("cpu.uptime", "Uptime:");
    map.insert("cpu.numa_locality", "NUMA & Memory Locality");
    map.insert("cpu.numa_arch", "NUMA Architecture");
    map.insert("cpu.smp_mode", "SMP / Uniform Memory");
    map.insert("cpu.locality", "Locality");
    map.insert("cpu.hits", "Hits:");
    map.insert("cpu.cache", "Cache:");
    map.insert("cpu.free", "Free:");
    map.insert("cpu.detailed_cores", "Detailed Core Usage");
    map.insert("cpu.scroll_hint", "↑↓ to scroll");
    map.insert("cpu.idle", "Idle");
    map.insert("cpu.normal", "Normal");
    map.insert("cpu.heavy_load", "Heavy Load");
    map.insert("memory.metric", "Metric");
    map.insert("memory.value", "Value");
    map.insert("memory.total_mem", "Total Memory");
    map.insert("memory.used_mem", "Used Memory");
    map.insert("memory.cached_buffers", "Cached / Buffers");
    map.insert("memory.free_available", "Free / Available");
    map.insert("memory.type", "Type");
    map.insert("memory.generation", "Generation");
    map.insert("memory.speed", "Speed");
    map.insert("memory.temperature", "Temperature");
    map.insert("memory.unknown", "Unknown");
    map.insert("disks.title", "Disk Usage & Filesystems");
    map.insert("disks.mount", "Mount");
    map.insert("disks.device", "Device");
    map.insert("disks.fs", "FS");
    map.insert("disks.total", "Total");
    map.insert("disks.used", "Used");
    map.insert("disks.free", "Free");
    map.insert("disks.use_pct", "Use%");
    map.insert("disks.inodes", "Inodes (U/T)");
    map.insert("disks.ino_pct", "Ino%");
    map.insert("disks.read_rate", "Read");
    map.insert("disks.write_rate", "Write");
    map.insert("disks.temp", "Temp");
    map.insert("disks.health", "Health");
    map.insert("disks.cycles", "Cycles");
    map.insert("disks.type", "Type");
    map.insert("disks.mount_options", "Mount Options");
    map.insert("network.iface", "Interface");
    map.insert("network.status", "Status");
    map.insert("network.down_rate", "Download/s");
    map.insert("network.up_rate", "Upload/s");
    map.insert("network.total_down", "Total Down");
    map.insert("network.total_up", "Total Up");
    map.insert("network.packets", "Packets Rx/Tx");
    map.insert("network.active_sockets", "Active Sockets & Connections");
    map.insert("network.proto", "Proto");
    map.insert("network.local_addr", "Local Address");
    map.insert("network.remote_addr", "Remote Address");
    map.insert("network.state", "State");
    map.insert("network.pid_prog", "PID/Program");
    map.insert("network.inode", "Inode");
    map.insert("gpu.util_history", "Utilization History");
    map.insert("gpu.mem_history", "Memory Usage History");
    map.insert("gpu.utilization", "Utilization");
    map.insert("gpu.mem_usage", "Memory Usage:");
    map.insert("gpu.core_clock", "Core Clock:");
    map.insert("gpu.mem_engine", "Mem Engine:");
    map.insert("gpu.mem_clock", "Mem Clock:");
    map.insert("gpu.power_draw_lim", "Power (Draw/Lim):");
    map.insert("gpu.pcie_link", "PCIe Link:");
    map.insert("gpu.throttling", "Throttling:");
    map.insert("gpu.fan_speed", "Fan Speed:");
    map.insert("gpu.driver", "Driver:");
    map.insert("gpu.brand", "Brand:");
    map.insert("gpu.vram_temp", "VRAM Temp:");
    map.insert("gpu.junction_temp", "Junction Temp:");
    map.insert("gpu.pstate", "P-State / Profile:");
    map.insert("gpu.enc_dec", "Enc / Dec:");
    map.insert("gpu.voltage", "Core Voltage:");
    map.insert("gpu.shared_mem", "Shared / GTT:");
    map.insert("gpu.processes", "GPU Processes");
    map.insert("gpu.proc_type", "Type");
    map.insert("gpu.suspended", "Suspended (D3cold)");
    map.insert(
        "help.gpu",
        "q: Quit | Tab/1-9: Navigate | Left/Right: Switch GPU | p: Pause | t: Theme",
    );
    map.insert("services.subtab_services", "1: Systemd Services ({})");
    map.insert("services.subtab_timers", "2: Systemd Timers ({})");
    map.insert(
        "services.subtab_title",
        "Services & Timers [←/→: Switch Subtabs]",
    );
    map.insert("timers.title", "Scheduled Systemd Timers");
    map.insert("timers.unit", "Unit");
    map.insert("timers.next", "Next Execution");
    map.insert("timers.left", "Time Left");
    map.insert("timers.last", "Last Execution");
    map.insert("timers.passed", "Passed Ago");
    map.insert("timers.activates", "Activates Service");
    map.insert(
        "timers.none",
        "No systemd timers active or systemctl not available.",
    );
    map.insert("timers.loading", "Loading systemd timers...");
    map.insert(
        "containers.title_with_controls",
        "Containers ({}) [s: Start | x: Stop | r: Restart | p: Pause | Enter: Logs]",
    );
    map.insert("containers.id", "ID");
    map.insert("containers.image", "Image");
    map.insert("containers.ports", "Ports");
    map.insert("containers.net_down", "Net ↓/s");
    map.insert("containers.net_up", "Net ↑/s");
    map.insert("containers.disk_r", "Disk R/s");
    map.insert("containers.disk_w", "Disk W/s");
    map.insert("sensors.sensor", "Sensor");
    map.insert("sensors.value", "Value");
    map.insert("sensors.max_seen", "Max Seen");
    map.insert("sensors.limit", "Limit");
    map.insert("sensors.temperatures", "Temperatures");
    map.insert("sensors.fan_speeds", "Fan Speeds");
    map.insert("sensors.voltages", "Voltages");
    map.insert("sensors.power_section", "Power");
    map.insert("sensors.current_section", "Current");
    map.insert("sensors.other_section", "Other");
    map.insert("power.title", "Power Supply & Battery ({})");
    map.insert(
        "power.ac_cpu",
        "AC Adapter: {}  |  CPU Scaling Governor: {}",
    );
    map.insert("system.sessions_title", "Active User Sessions ({})");
    map.insert("system.user", "User");
    map.insert("system.line", "Line / TTY");
    map.insert("system.login_time", "Login Time");
    map.insert("system.host", "Remote Host");
    map.insert("system.no_sessions", "No active user sessions found");
    map.insert("system.loading_sessions", "Loading user sessions...");
    map.insert(
        "system.procs_summary",
        "Process Summary: {} Running | {} Sleeping | {} Zombie | {} Other | Total: {}{}",
    );
    map.insert(
        "system.reboot_yes",
        " | Reboot Required: [YES - Pending system restart]",
    );
    map.insert("system.reboot_no", " | Reboot Required: [NO - Clean]");
    map.insert("logs.filter_title", "Log Filter");
    map.insert("logs.boot_title", "Boot Selection");
    map.insert("logs.press_to_filter", "Press / to filter");
    map.insert("logs.filter_label", "Filter: {}");
    map.insert("logs.no_boot", "No boot info");
    map.insert("proc_detail.overview", "1: Overview");
    map.insert("proc_detail.fds", "2: Open FDs ({})");
    map.insert("proc_detail.threads", "3: Threads ({})");
    map.insert("proc_detail.environ", "4: Environment ({})");
    map.insert("proc_detail.title", "Process: {} [PID: {}] (Esc to return)");
    map.insert(
        "proc_detail.nav_hint",
        "[Tab / 1-4 / ←/→] Switch View | [↑/↓/PgUp/PgDn] Scroll",
    );
    map.insert(
        "proc_detail.showing",
        "Showing {}-{} of {} | [↑/↓/PgUp/PgDn/Home/End] Scroll",
    );
    map.insert("proc_detail.core_usage", "CPU Core Usage");
    map.insert(
        "proc_detail.open_fds_title",
        "Open File Descriptors (Total: {}, Sockets: {}, Pipes: {})",
    );
    map.insert("proc_detail.threads_title", "Process Threads ({})");
    map.insert("proc_detail.environ_title", "Environment Variables ({})");
    map.insert("proc_detail.header_fd", "FD");
    map.insert("proc_detail.header_type", "TYPE");
    map.insert("proc_detail.header_target", "TARGET / PATH / RESOURCE");
    map.insert("proc_detail.header_tid", "TID");
    map.insert("proc_detail.header_comm", "THREAD NAME / COMM");
    map.insert("proc_detail.header_status", "STATUS");
    map.insert("proc_detail.header_var", "VARIABLE");
    map.insert("proc_detail.header_val", "VALUE");
    map.insert("proc_detail.fds_sockets", "File Descriptors & Sockets:");
    map.insert("proc_detail.total_fds", "Total Open FDs:");
    map.insert("proc_detail.active_sockets", "Active Sockets:");
    map.insert("proc_detail.active_pipes", "Active Pipes:");
    map.insert("proc_detail.fds_preview", "Open FDs Preview:");
    map.insert("proc_detail.none_or_denied", "(None or permission denied)");
    map.insert(
        "proc_detail.more_fds",
        "... and {} more (Press '2' to view all)",
    );
    map.insert("proc_detail.threads_preview", "Threads ({}) Preview:");
    map.insert("proc_detail.single_thread", "Single thread / kernel task");
    map.insert(
        "proc_detail.more_threads",
        "... and {} more (Press '3' to view all)",
    );
    map.insert("proc_detail.command", "Command:");
    map.insert("proc_detail.environ_preview", "Environment ({} variables):");
    map.insert(
        "proc_detail.more_environ",
        "... and {} more (Press '4' to view all)",
    );
    map.insert("proc_detail.nice_priority", "Nice / Priority:");
    map.insert("proc_detail.parent_pid", "Parent PID:");
    map.insert("proc_detail.started", "Started:");
    map.insert("proc_detail.cpu_usage", "CPU Usage:");
    map.insert("proc_detail.mem_rss", "Memory (RSS):");
    map.insert("proc_detail.mem_vms", "Memory (VMS):");
    map.insert("proc_detail.disk_read", "Disk Read:");
    map.insert("proc_detail.disk_write", "Write:");
    map.insert("proc_detail.cwd", "CWD:");
    map.insert("config.header_key", "Setting");
    map.insert("config.header_value", "Value");
    map.insert("config.header_desc", "Description");
    map.insert("help.cpu_scroll", "↑↓/PgUp/PgDn: Scroll Cores | Quit: q");
    map.insert(
        "help.timers_scroll",
        "←/→: Switch Subtabs | ↑↓/PgUp/PgDn: Scroll Timers | Quit: q",
    );
    map.insert("help.settings_badge", "F2: Settings");
    map.insert("sig.term", "Graceful termination request");
    map.insert("sig.kill", "Force kill immediately (uncatchable)");
    map.insert("sig.hup", "Hangup / reload daemon config");
    map.insert("sig.stop", "Pause execution (freeze process)");
    map.insert("sig.cont", "Resume paused execution");
    map.insert("sig.int", "Terminal interrupt (Ctrl+C)");
    map.insert("palette.title", "Command Palette");
    map.insert("palette.hint", "↑↓: Select | Enter: Run | Esc: Close");
    map.insert("palette.empty", "No matching commands");
    map.insert("help_overlay.title", "Keybindings & Help");
    map.insert("help_overlay.hint", "↑↓/PgUp/PgDn: Scroll | ?/Esc: Close");
    map.insert("settings.transparent_bg", "Transparent Background");
    map.insert("settings.compact_mode", "Compact Layout Mode");
    map.insert("settings.dry_run", "Dry-Run Mode (Simulate)");
    map.insert("dashboard.pinned", "Pinned");
    map.insert("proc_detail.history_cpu", "CPU History");
    map.insert("proc_detail.history_rss", "RSS History");
    map.insert("proc_detail.history_io", "I/O History");
    map.insert("ui.too_small", "Terminal too small: {}x{} (min 40x12)");
    map.insert("alerts.banner_prefix", "{} alert(s):");
    map.insert("alerts.banner_hint", "[A: History | x: Dismiss]");
    map.insert("alerts.modal_title", "Alerts & Anomaly History");
    map.insert(
        "alerts.modal_hint",
        "↑↓/PgUp/PgDn: Scroll | c: Clear | A/Esc: Close",
    );
    map.insert("alerts.empty", "No alerts recorded.");
    map.insert("alerts.section_active", "Active Alerts");
    map.insert("alerts.section_history", "History");
    map.insert("alerts.section_anomalies", "Process Anomalies");
    map.insert("alerts.section_leaks", "Memory Leak Suspects");
    map.insert("alerts.section_disk_eta", "Disk-Full Predictions");
    map.insert("alerts.section_oom", "OOM-Kill Events");
    map
}
