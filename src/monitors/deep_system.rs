use crate::types::{
    CgroupSliceInfo, CronEntry, DmesgEntry, FirewallRule, FirewallSnapshot, K8sNodeSnapshot,
    K8sPodInfo, KernelModuleInfo, MountAuditEntry, NetworkDeepSnapshot, PortAuditEntry,
    PowerDeepSnapshot, ProcEnergyEntry, ProcNetBwEntry, ProcessInfo, RouteEntry, SecuritySnapshot,
    SmartDeviceInfo, SocketInfo, StorageHealthSnapshot, StoragePoolInfo, VirtGuestInfo,
    WakeupEntry,
};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

const CACHE_TTL: Duration = Duration::from_secs(12);

pub const DEFAULT_EXPECTED_PORTS: &[u16] = &[
    22, 53, 80, 123, 443, 631, 3306, 5432, 6379, 8080, 8443, 5353, 9100,
];

pub struct DeepSystemMonitor {
    prev_cgroup_cpu: HashMap<String, (u64, Instant)>,
    prev_proc_ctxt: HashMap<u32, (u64, u64, Instant)>,
    prev_rapl: HashMap<String, (u64, Instant)>,
    last_rapl_domains: Vec<(String, f64)>,
    prev_proc_sock_bytes: HashMap<u32, (u64, u64, usize, Instant)>,
    cached_dmesg: Option<(Instant, Vec<DmesgEntry>)>,
    cached_security: Option<(Instant, Vec<String>, Vec<String>)>,
    cached_firewall: Option<(Instant, FirewallSnapshot)>,
    cached_storage: Option<(Instant, StorageHealthSnapshot)>,
    cached_ping: Option<(Instant, Option<f32>)>,
    cached_virt: Option<(Instant, Vec<VirtGuestInfo>)>,
    cached_k8s: Option<(Instant, K8sNodeSnapshot)>,
}

impl Default for DeepSystemMonitor {
    fn default() -> Self {
        Self::new()
    }
}

impl DeepSystemMonitor {
    pub fn new() -> Self {
        Self {
            prev_cgroup_cpu: HashMap::new(),
            prev_proc_ctxt: HashMap::new(),
            prev_rapl: HashMap::new(),
            last_rapl_domains: Vec::new(),
            prev_proc_sock_bytes: HashMap::new(),
            cached_dmesg: None,
            cached_security: None,
            cached_firewall: None,
            cached_storage: None,
            cached_ping: None,
            cached_virt: None,
            cached_k8s: None,
        }
    }

    pub fn collect_for_view(
        &mut self,
        active_tab: usize,
        active_subtab: usize,
        sockets: &[SocketInfo],
        processes: &[ProcessInfo],
    ) -> crate::types::DeepSystemData {
        let mut data = crate::types::DeepSystemData::default();
        match (active_tab, active_subtab) {
            (13, _) => {
                let (avail, slices) = self.collect_cgroups();
                data.cgroup_v2_available = avail;
                data.cgroups = slices;
            }
            (4, 1 | 2) => {
                data.storage_health = self.collect_storage_health();
            }
            (5, 1 | 2) => {
                data.network_deep = self.collect_network_deep(sockets);
            }
            (7, 1) => {
                let (mask, flags, modules, dmesg) = self.collect_kernel();
                data.kernel_taint_mask = mask;
                data.kernel_taint_flags = flags;
                data.kernel_modules = modules;
                data.dmesg = dmesg;
            }
            (7, 2) => {
                let (security, firewall) = self.collect_security_and_firewall(sockets);
                data.security = security;
                data.firewall = firewall;
            }
            (11, 1) => {
                data.virt_guests = self.collect_virtualization();
            }
            (11, 2) => {
                data.k8s_node = self.collect_k8s_node();
            }
            (12, 1) => {
                data.power_deep = self.collect_power_deep(processes);
            }
            _ => {}
        }
        data
    }

    pub fn collect_cgroups(&mut self) -> (bool, Vec<CgroupSliceInfo>) {
        let root = Path::new("/sys/fs/cgroup");
        if !root.join("cgroup.controllers").exists() {
            return (false, Vec::new());
        }
        let now = Instant::now();
        let mut results = Vec::new();
        let mut seen = HashSet::new();

        fn visit(
            dir: &Path,
            root: &Path,
            depth: usize,
            now: Instant,
            prev: &mut HashMap<String, (u64, Instant)>,
            seen: &mut HashSet<String>,
            out: &mut Vec<CgroupSliceInfo>,
        ) {
            if depth > 2 || out.len() >= 128 {
                return;
            }
            let rel = dir
                .strip_prefix(root)
                .ok()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            let display_path = if rel.is_empty() {
                "/".to_string()
            } else {
                format!("/{}", rel)
            };
            let name = dir
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "/".to_string());

            let cpu_stat = fs::read_to_string(dir.join("cpu.stat")).unwrap_or_default();
            let (usage_usec, nr_periods, nr_throttled, throttled_usec) =
                parse_cgroup_cpu_stat(&cpu_stat);
            let cpu_max = fs::read_to_string(dir.join("cpu.max")).unwrap_or_default();
            let (cpu_quota_us, cpu_period_us) = parse_cgroup_cpu_max(&cpu_max);

            let cpu_pct = if let Some((prev_us, prev_t)) = prev.get(&display_path) {
                let dt_us = now.duration_since(*prev_t).as_micros() as f64;
                if dt_us > 10_000.0 && usage_usec >= *prev_us {
                    ((usage_usec - *prev_us) as f64 / dt_us * 100.0) as f32
                } else {
                    0.0
                }
            } else {
                0.0
            };
            prev.insert(display_path.clone(), (usage_usec, now));
            seen.insert(display_path.clone());

            let mem_current = fs::read_to_string(dir.join("memory.current"))
                .ok()
                .and_then(|s| s.trim().parse::<u64>().ok())
                .unwrap_or(0);
            let mem_high = fs::read_to_string(dir.join("memory.high"))
                .ok()
                .and_then(|s| parse_cgroup_limit_u64(&s));
            let mem_max = fs::read_to_string(dir.join("memory.max"))
                .ok()
                .and_then(|s| parse_cgroup_limit_u64(&s));

            let io_stat = fs::read_to_string(dir.join("io.stat")).unwrap_or_default();
            let (io_read_bytes, io_write_bytes) = parse_cgroup_io_stat(&io_stat);

            let pids_current = fs::read_to_string(dir.join("pids.current"))
                .ok()
                .and_then(|s| s.trim().parse::<u64>().ok())
                .unwrap_or(0);
            let pids_max = fs::read_to_string(dir.join("pids.max"))
                .ok()
                .and_then(|s| parse_cgroup_limit_u64(&s));

            out.push(CgroupSliceInfo {
                path: display_path,
                name,
                cpu_usage_usec: usage_usec,
                cpu_pct,
                cpu_quota_us,
                cpu_period_us,
                nr_periods,
                nr_throttled,
                throttled_usec,
                mem_current,
                mem_high,
                mem_max,
                io_read_bytes,
                io_write_bytes,
                pids_current,
                pids_max,
            });

            if depth < 2 {
                if let Ok(entries) = fs::read_dir(dir) {
                    let mut children: Vec<_> = entries
                        .flatten()
                        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
                        .map(|e| e.path())
                        .collect();
                    children.sort();
                    for child in children {
                        visit(&child, root, depth + 1, now, prev, seen, out);
                    }
                }
            }
        }

        visit(
            root,
            root,
            0,
            now,
            &mut self.prev_cgroup_cpu,
            &mut seen,
            &mut results,
        );
        self.prev_cgroup_cpu.retain(|k, _| seen.contains(k));
        (true, results)
    }

    pub fn collect_kernel(&mut self) -> (u64, Vec<String>, Vec<KernelModuleInfo>, Vec<DmesgEntry>) {
        let mask = fs::read_to_string("/proc/sys/kernel/tainted")
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .unwrap_or(0);
        let flags: Vec<String> = decode_kernel_taint(mask)
            .into_iter()
            .map(str::to_string)
            .collect();
        let modules = fs::read_to_string("/proc/modules")
            .map(|c| parse_proc_modules(&c))
            .unwrap_or_default();

        let refresh = self
            .cached_dmesg
            .as_ref()
            .is_none_or(|(t, _)| t.elapsed() >= CACHE_TTL);
        if refresh {
            self.cached_dmesg = Some((Instant::now(), fetch_dmesg_entries()));
        }
        let dmesg = self
            .cached_dmesg
            .as_ref()
            .map(|(_, d)| d.clone())
            .unwrap_or_default();
        (mask, flags, modules, dmesg)
    }

    pub fn collect_security_and_firewall(
        &mut self,
        sockets: &[SocketInfo],
    ) -> (SecuritySnapshot, FirewallSnapshot) {
        let selinux_enforce = fs::read_to_string("/sys/fs/selinux/enforce").ok();
        let selinux_mount = Path::new("/sys/fs/selinux").exists();
        let selinux_status = parse_selinux_mode(selinux_enforce.as_deref(), selinux_mount);

        let aa_enabled = fs::read_to_string("/sys/module/apparmor/parameters/enabled").ok();
        let aa_profiles = fs::read_to_string("/sys/kernel/security/apparmor/profiles").ok();
        let apparmor_status = parse_apparmor_mode(aa_enabled.as_deref(), aa_profiles.as_deref());

        let refresh_sec = self
            .cached_security
            .as_ref()
            .is_none_or(|(t, _, _)| t.elapsed() >= CACHE_TTL);
        if refresh_sec {
            let (f, s) = fetch_security_events();
            self.cached_security = Some((Instant::now(), f, s));
        }
        let (failed_logins, sudo_events) = self
            .cached_security
            .as_ref()
            .map(|(_, f, s)| (f.clone(), s.clone()))
            .unwrap_or_default();

        let port_audit = if sockets.is_empty() {
            let live = crate::monitors::network_sockets::get_active_sockets();
            audit_listening_ports(&live, DEFAULT_EXPECTED_PORTS)
        } else {
            audit_listening_ports(sockets, DEFAULT_EXPECTED_PORTS)
        };

        let refresh_fw = self
            .cached_firewall
            .as_ref()
            .is_none_or(|(t, _)| t.elapsed() >= CACHE_TTL);
        if refresh_fw {
            self.cached_firewall = Some((Instant::now(), fetch_firewall_snapshot()));
        }
        let firewall = self
            .cached_firewall
            .as_ref()
            .map(|(_, fw)| fw.clone())
            .unwrap_or_default();

        (
            SecuritySnapshot {
                selinux_status,
                apparmor_status,
                failed_logins,
                sudo_events,
                port_audit,
            },
            firewall,
        )
    }

    pub fn collect_storage_health(&mut self) -> StorageHealthSnapshot {
        let refresh = self
            .cached_storage
            .as_ref()
            .is_none_or(|(t, _)| t.elapsed() >= CACHE_TTL);
        if refresh {
            let (smart_devices, note) = fetch_smart_devices();
            let pools = fetch_storage_pools();
            let mount_audits = fs::read_to_string("/proc/mounts")
                .map(|c| audit_mount_options(&c))
                .unwrap_or_default();
            self.cached_storage = Some((
                Instant::now(),
                StorageHealthSnapshot {
                    smart_devices,
                    pools,
                    mount_audits,
                    note,
                },
            ));
        }
        self.cached_storage
            .as_ref()
            .map(|(_, s)| s.clone())
            .unwrap_or_default()
    }

    pub fn collect_network_deep(&mut self, sockets: &[SocketInfo]) -> NetworkDeepSnapshot {
        let (dns_servers, search_domains) = fs::read_to_string("/etc/resolv.conf")
            .map(|c| parse_resolv_conf(&c))
            .unwrap_or_default();
        let routes = fs::read_to_string("/proc/net/route")
            .map(|c| parse_proc_net_route(&c))
            .unwrap_or_default();
        let gateway_ip = routes
            .iter()
            .find(|r| r.destination == "0.0.0.0" && r.gateway != "0.0.0.0")
            .map(|r| r.gateway.clone());

        let gateway_rtt_ms = if let Some(ref gw) = gateway_ip {
            let refresh = self
                .cached_ping
                .as_ref()
                .is_none_or(|(t, _)| t.elapsed() >= CACHE_TTL);
            if refresh {
                let rtt = Command::new("ping")
                    .args(["-n", "-c", "1", "-W", "1", gw])
                    .output()
                    .ok()
                    .filter(|o| o.status.success())
                    .and_then(|o| parse_ping_rtt_ms(&String::from_utf8_lossy(&o.stdout)));
                self.cached_ping = Some((Instant::now(), rtt));
            }
            self.cached_ping.as_ref().and_then(|(_, r)| *r)
        } else {
            None
        };

        let proc_net_bw =
            compute_proc_net_bw(sockets, &mut self.prev_proc_sock_bytes, Instant::now());
        NetworkDeepSnapshot {
            dns_servers,
            search_domains,
            routes,
            gateway_ip,
            gateway_rtt_ms,
            proc_net_bw,
        }
    }

    pub fn collect_virtualization(&mut self) -> Vec<VirtGuestInfo> {
        let refresh = self
            .cached_virt
            .as_ref()
            .is_none_or(|(t, _)| t.elapsed() >= CACHE_TTL);
        if refresh {
            self.cached_virt = Some((Instant::now(), fetch_virt_guests()));
        }
        self.cached_virt
            .as_ref()
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    }

    pub fn collect_k8s_node(&mut self) -> K8sNodeSnapshot {
        let refresh = self
            .cached_k8s
            .as_ref()
            .is_none_or(|(t, _)| t.elapsed() >= CACHE_TTL);
        if refresh {
            self.cached_k8s = Some((Instant::now(), fetch_k8s_node()));
        }
        self.cached_k8s
            .as_ref()
            .map(|(_, k)| k.clone())
            .unwrap_or_default()
    }

    pub fn collect_power_deep(&mut self, processes: &[ProcessInfo]) -> PowerDeepSnapshot {
        let now = Instant::now();
        let mut raw_domains = Vec::new();
        let rapl_root = Path::new("/sys/class/powercap");
        if let Ok(entries) = fs::read_dir(rapl_root) {
            for entry in entries.flatten() {
                let path = entry.path();
                let dir_name = entry.file_name().to_string_lossy().to_string();
                if !dir_name.starts_with("intel-rapl") {
                    continue;
                }
                let Ok(energy_str) = fs::read_to_string(path.join("energy_uj")) else {
                    continue;
                };
                let Ok(uj) = energy_str.trim().parse::<u64>() else {
                    continue;
                };
                let name = fs::read_to_string(path.join("name"))
                    .map(|s| s.trim().to_string())
                    .unwrap_or_else(|_| dir_name.clone());
                if let Some((prev_uj, prev_t)) = self.prev_rapl.get(&dir_name) {
                    let dt = now.duration_since(*prev_t).as_secs_f64();
                    if dt > 0.1 && uj >= *prev_uj {
                        let w = (uj - *prev_uj) as f64 / 1_000_000.0 / dt;
                        raw_domains.push((dir_name.clone(), name, w));
                    }
                }
                self.prev_rapl.insert(dir_name, (uj, now));
            }
        }
        let domains = if !raw_domains.is_empty() {
            let deduped = dedup_rapl_domains(raw_domains);
            self.last_rapl_domains = deduped.clone();
            deduped
        } else {
            self.last_rapl_domains.clone()
        };
        let pkg_watts = domains
            .iter()
            .find(|(n, _)| n.starts_with("package"))
            .map(|(_, w)| *w);
        let rapl_watts = pkg_watts.or_else(|| domains.first().map(|(_, w)| *w));
        let proc_energy = estimate_proc_energy(processes, rapl_watts);

        let mut wakeups = Vec::new();
        let mut seen = HashSet::new();
        if let Ok(entries) = fs::read_dir("/proc") {
            for entry in entries.flatten() {
                let Ok(fname) = entry.file_name().into_string() else {
                    continue;
                };
                let Ok(pid) = fname.parse::<u32>() else {
                    continue;
                };
                let Ok(status_text) = fs::read_to_string(format!("/proc/{}/status", pid)) else {
                    continue;
                };
                if let Some((vol, nonvol)) = parse_proc_status_ctxt(&status_text) {
                    let name = status_text
                        .lines()
                        .find_map(|l| l.strip_prefix("Name:"))
                        .map(|s| s.trim().to_string())
                        .unwrap_or_else(|| format!("pid:{}", pid));
                    seen.insert(pid);
                    if let Some((pvol, pnon, pt)) = self.prev_proc_ctxt.get(&pid) {
                        let dt = now.duration_since(*pt).as_secs_f64();
                        if dt > 0.1 && vol >= *pvol && nonvol >= *pnon {
                            let ctxt_per_s = ((vol - *pvol) + (nonvol - *pnon)) as f64 / dt;
                            let nonvol_per_s = (nonvol - *pnon) as f64 / dt;
                            if ctxt_per_s >= 0.5 {
                                wakeups.push(WakeupEntry {
                                    pid,
                                    name,
                                    ctxt_per_s,
                                    nonvol_per_s,
                                });
                            }
                        }
                    }
                    self.prev_proc_ctxt.insert(pid, (vol, nonvol, now));
                }
            }
        }
        self.prev_proc_ctxt.retain(|k, _| seen.contains(k));
        wakeups.sort_by(|a, b| {
            b.ctxt_per_s
                .partial_cmp(&a.ctxt_per_s)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        wakeups.truncate(40);

        PowerDeepSnapshot {
            rapl_watts,
            rapl_domains: domains,
            proc_energy,
            wakeups,
        }
    }
}

pub fn collect_cron_entries() -> Vec<CronEntry> {
    let mut out = Vec::new();
    if let Ok(c) = fs::read_to_string("/etc/crontab") {
        out.extend(parse_crontab_lines("/etc/crontab", &c));
    }
    if let Ok(entries) = fs::read_dir("/etc/cron.d") {
        let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        paths.sort();
        for p in paths {
            if let Ok(c) = fs::read_to_string(&p) {
                let src = p
                    .file_name()
                    .map(|n| format!("cron.d/{}", n.to_string_lossy()))
                    .unwrap_or_else(|| "cron.d".to_string());
                out.extend(parse_crontab_lines(&src, &c));
            }
        }
    }
    if let Ok(o) = Command::new("crontab").arg("-l").output() {
        if o.status.success() {
            out.extend(parse_crontab_lines(
                "user",
                &String::from_utf8_lossy(&o.stdout),
            ));
        }
    }
    out
}

pub fn parse_cgroup_limit_u64(input: &str) -> Option<u64> {
    let s = input.trim();
    if s.is_empty() || s == "max" {
        return None;
    }
    s.parse::<u64>().ok()
}

pub fn parse_cgroup_cpu_stat(content: &str) -> (u64, u64, u64, u64) {
    let mut usage = 0u64;
    let mut nr_periods = 0u64;
    let mut nr_throttled = 0u64;
    let mut throttled_usec = 0u64;
    for line in content.lines() {
        let mut parts = line.split_whitespace();
        let Some(k) = parts.next() else {
            continue;
        };
        let Some(v) = parts.next().and_then(|s| s.parse::<u64>().ok()) else {
            continue;
        };
        match k {
            "usage_usec" => usage = v,
            "nr_periods" => nr_periods = v,
            "nr_throttled" => nr_throttled = v,
            "throttled_usec" => throttled_usec = v,
            _ => {}
        }
    }
    (usage, nr_periods, nr_throttled, throttled_usec)
}

pub fn parse_cgroup_cpu_max(content: &str) -> (Option<u64>, u64) {
    let mut parts = content.split_whitespace();
    let quota = parts.next().and_then(|s| {
        if s == "max" {
            None
        } else {
            s.parse::<u64>().ok()
        }
    });
    let period = parts
        .next()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(100_000);
    (quota, period)
}

pub fn parse_cgroup_io_stat(content: &str) -> (u64, u64) {
    let mut rbytes = 0u64;
    let mut wbytes = 0u64;
    for line in content.lines() {
        for tok in line.split_whitespace().skip(1) {
            if let Some(v) = tok.strip_prefix("rbytes=") {
                if let Ok(n) = v.parse::<u64>() {
                    rbytes = rbytes.saturating_add(n);
                }
            } else if let Some(v) = tok.strip_prefix("wbytes=") {
                if let Ok(n) = v.parse::<u64>() {
                    wbytes = wbytes.saturating_add(n);
                }
            }
        }
    }
    (rbytes, wbytes)
}

pub fn parse_proc_modules(content: &str) -> Vec<KernelModuleInfo> {
    let mut out = Vec::new();
    for line in content.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 5 {
            continue;
        }
        out.push(KernelModuleInfo {
            name: parts[0].to_string(),
            size_bytes: parts[1].parse::<u64>().unwrap_or(0),
            instances: parts[2].parse::<u32>().unwrap_or(0),
            used_by: parts[3].trim_end_matches(',').to_string(),
            state: parts[4].to_string(),
        });
    }
    out.sort_by_key(|b| std::cmp::Reverse(b.size_bytes));
    out
}

pub fn decode_kernel_taint(mask: u64) -> Vec<&'static str> {
    if mask == 0 {
        return Vec::new();
    }
    const FLAGS: &[(u32, &str)] = &[
        (0, "P:proprietary"),
        (1, "F:forced_load"),
        (2, "S:cpu_out_of_spec"),
        (3, "R:forced_unload"),
        (4, "M:mce"),
        (5, "B:bad_page"),
        (6, "U:userspace"),
        (7, "D:oops_or_warn"),
        (8, "A:acpi_overridden"),
        (9, "W:warning"),
        (10, "C:staging"),
        (11, "I:fw_workaround"),
        (12, "O:out_of_tree"),
        (13, "E:unsigned_module"),
        (14, "L:soft_lockup"),
        (15, "K:live_patched"),
        (16, "X:auxiliary"),
        (17, "T:randstruct"),
        (18, "N:test_kernel"),
    ];
    let mut out = Vec::new();
    for &(bit, label) in FLAGS {
        if (mask & (1u64 << bit)) != 0 {
            out.push(label);
        }
    }
    out
}

pub fn parse_dmesg_output(content: &str) -> Vec<DmesgEntry> {
    let mut entries = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix('<') {
            if let Some((lvl_str, after)) = rest.split_once('>') {
                let level = match lvl_str.parse::<u8>().ok() {
                    Some(0) => "EMERG",
                    Some(1) => "ALERT",
                    Some(2) => "CRIT",
                    Some(3) => "ERR",
                    Some(4) => "WARN",
                    Some(5) => "NOTICE",
                    Some(6) => "INFO",
                    Some(7) => "DEBUG",
                    _ => "INFO",
                }
                .to_string();
                let (timestamp, message) = split_dmesg_timestamp(after.trim_start());
                entries.push(DmesgEntry {
                    level,
                    timestamp,
                    message,
                });
                continue;
            }
        }
        if let Some((lvl, rest)) = trimmed.split_once(':') {
            let lu = lvl.trim().to_ascii_uppercase();
            if matches!(
                lu.as_str(),
                "EMERG" | "ALERT" | "CRIT" | "ERR" | "WARN" | "NOTICE" | "INFO" | "DEBUG"
            ) {
                let (timestamp, message) = split_dmesg_timestamp(rest.trim_start());
                entries.push(DmesgEntry {
                    level: lu,
                    timestamp,
                    message,
                });
                continue;
            }
        }
        let lower = trimmed.to_ascii_lowercase();
        let level = if lower.contains("panic") || lower.contains("emerg") {
            "EMERG"
        } else if lower.contains("error") || lower.contains("fail") || lower.contains("oom") {
            "ERR"
        } else if lower.contains("warn") || lower.contains("throttl") {
            "WARN"
        } else {
            "INFO"
        }
        .to_string();
        let (timestamp, message) = split_dmesg_timestamp(trimmed);
        entries.push(DmesgEntry {
            level,
            timestamp,
            message,
        });
    }
    entries
}

fn split_dmesg_timestamp(s: &str) -> (String, String) {
    if let Some(after) = s.strip_prefix('[') {
        if let Some((ts, msg)) = after.split_once(']') {
            return (ts.trim().to_string(), msg.trim().to_string());
        }
    }
    (String::new(), s.trim().to_string())
}

pub fn dmesg_level_matches(level: &str, filter: u8) -> bool {
    let rank = match level.to_ascii_uppercase().as_str() {
        "EMERG" => 0,
        "ALERT" => 1,
        "CRIT" => 2,
        "ERR" | "ERROR" => 3,
        "WARN" | "WARNING" => 4,
        "NOTICE" => 5,
        "INFO" => 6,
        "DEBUG" => 7,
        _ => 6,
    };
    match filter {
        0 => true,
        1 => rank <= 3,
        2 => rank <= 4,
        _ => rank <= 6,
    }
}

fn fetch_dmesg_entries() -> Vec<DmesgEntry> {
    if let Ok(out) = Command::new("dmesg")
        .args(["--level=emerg,alert,crit,err,warn,notice,info,debug", "-x"])
        .output()
    {
        if out.status.success() {
            let mut entries = parse_dmesg_output(&String::from_utf8_lossy(&out.stdout));
            if entries.len() > 200 {
                entries = entries.split_off(entries.len() - 200);
            }
            entries.reverse();
            return entries;
        }
    }
    if let Ok(out) = Command::new("journalctl")
        .args(["-k", "-n", "120", "--no-pager", "-o", "short-monotonic"])
        .output()
    {
        if out.status.success() {
            let mut entries = parse_dmesg_output(&String::from_utf8_lossy(&out.stdout));
            entries.reverse();
            return entries;
        }
    }
    Vec::new()
}

pub fn parse_selinux_mode(enforce: Option<&str>, mount_exists: bool) -> String {
    if !mount_exists {
        return "Disabled".to_string();
    }
    match enforce.map(str::trim) {
        Some("1") => "Enforcing".to_string(),
        Some("0") => "Permissive".to_string(),
        _ => "Enabled".to_string(),
    }
}

pub fn parse_apparmor_mode(enabled: Option<&str>, profiles: Option<&str>) -> String {
    match enabled.map(str::trim) {
        Some(v) if v.eq_ignore_ascii_case("Y") || v == "1" => {
            let cnt = profiles.map(|p| p.lines().count()).unwrap_or(0);
            if cnt > 0 {
                format!("Enabled ({} profiles)", cnt)
            } else {
                "Enabled".to_string()
            }
        }
        Some(_) => "Disabled".to_string(),
        None => "N/A".to_string(),
    }
}

pub fn parse_security_log_lines(content: &str) -> (Vec<String>, Vec<String>) {
    let mut failed = Vec::new();
    let mut sudo = Vec::new();
    for line in content.lines() {
        let lower = line.to_ascii_lowercase();
        if (lower.contains("failed password")
            || lower.contains("authentication failure")
            || lower.contains("invalid user"))
            && failed.len() < 40
        {
            failed.push(line.trim().to_string());
        } else if lower.contains("sudo")
            && (lower.contains("command=") || lower.contains("session opened"))
            && sudo.len() < 40
        {
            sudo.push(line.trim().to_string());
        }
    }
    (failed, sudo)
}

fn fetch_security_events() -> (Vec<String>, Vec<String>) {
    if let Ok(out) = Command::new("journalctl")
        .args(["-n", "250", "--no-pager", "-q"])
        .output()
    {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            let rev: String = text.lines().rev().collect::<Vec<_>>().join("\n");
            let (f, s) = parse_security_log_lines(&rev);
            if !f.is_empty() || !s.is_empty() {
                return (f, s);
            }
        }
    }
    for path in ["/var/log/auth.log", "/var/log/secure"] {
        if let Ok(text) = fs::read_to_string(path) {
            let rev: String = text.lines().rev().take(300).collect::<Vec<_>>().join("\n");
            return parse_security_log_lines(&rev);
        }
    }
    (Vec::new(), Vec::new())
}

pub fn audit_listening_ports(
    sockets: &[SocketInfo],
    expected_ports: &[u16],
) -> Vec<PortAuditEntry> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for s in sockets {
        if s.state != "LISTEN" && s.state != "UNCONN" {
            continue;
        }
        let proto = format!("{:?}", s.protocol).to_ascii_uppercase();
        if !seen.insert((proto.clone(), s.local_port)) {
            continue;
        }
        out.push(PortAuditEntry {
            proto,
            addr: s.local_addr.clone(),
            port: s.local_port,
            process: s.process_name.clone().unwrap_or_else(|| "-".to_string()),
            expected: expected_ports.contains(&s.local_port),
        });
    }
    out.sort_by(|a, b| {
        a.expected
            .cmp(&b.expected)
            .then_with(|| a.port.cmp(&b.port))
    });
    out
}

pub fn parse_nft_ruleset_counters(content: &str) -> Vec<FirewallRule> {
    let mut rules = Vec::new();
    let mut table = String::new();
    let mut chain = String::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("table ") {
            table = rest.trim_end_matches('{').trim().to_string();
        } else if let Some(rest) = trimmed.strip_prefix("chain ") {
            chain = rest.trim_end_matches('{').trim().to_string();
        } else if let Some(pos) = trimmed.find("counter packets ") {
            let after = &trimmed[pos + "counter packets ".len()..];
            let mut parts = after.split_whitespace();
            let packets = parts
                .next()
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
            let bytes = if parts.next() == Some("bytes") {
                parts
                    .next()
                    .and_then(|s| s.parse::<u64>().ok())
                    .unwrap_or(0)
            } else {
                0
            };
            rules.push(FirewallRule {
                table: table.clone(),
                chain: chain.clone(),
                packets,
                bytes,
                summary: trimmed.to_string(),
            });
        }
    }
    rules
}

pub fn parse_iptables_counters(content: &str) -> Vec<FirewallRule> {
    let mut rules = Vec::new();
    let mut chain = String::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Chain ") {
            chain = rest.split_whitespace().next().unwrap_or("").to_string();
            continue;
        }
        if trimmed.is_empty() || trimmed.starts_with("pkts") {
            continue;
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() >= 3 {
            let packets = parts[0].parse::<u64>().unwrap_or(0);
            let bytes = parts[1].parse::<u64>().unwrap_or(0);
            rules.push(FirewallRule {
                table: "filter".to_string(),
                chain: chain.clone(),
                packets,
                bytes,
                summary: parts[2..].join(" "),
            });
        }
    }
    rules
}

fn fetch_firewall_snapshot() -> FirewallSnapshot {
    if let Ok(out) = Command::new("nft").args(["list", "ruleset"]).output() {
        if out.status.success() {
            let rules = parse_nft_ruleset_counters(&String::from_utf8_lossy(&out.stdout));
            return FirewallSnapshot {
                backend: "nftables".to_string(),
                note: if rules.is_empty() {
                    "nftables active (no counter rules)".to_string()
                } else {
                    String::new()
                },
                rules,
            };
        }
    }
    if let Ok(out) = Command::new("iptables")
        .args(["-L", "-v", "-n", "-x"])
        .output()
    {
        if out.status.success() {
            let rules = parse_iptables_counters(&String::from_utf8_lossy(&out.stdout));
            return FirewallSnapshot {
                backend: "iptables".to_string(),
                rules,
                note: String::new(),
            };
        }
    }
    FirewallSnapshot {
        backend: "none".to_string(),
        rules: Vec::new(),
        note: "Requires root/CAP_NET_ADMIN or nft/iptables".to_string(),
    }
}

pub fn parse_smartctl_output(device: &str, content: &str) -> SmartDeviceInfo {
    let mut info = SmartDeviceInfo {
        device: device.to_string(),
        model: "-".to_string(),
        health: "UNKNOWN".to_string(),
        ..Default::default()
    };
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(v) = trimmed
            .strip_prefix("Device Model:")
            .or_else(|| trimmed.strip_prefix("Model Number:"))
        {
            info.model = v.trim().to_string();
        } else if trimmed.contains("overall-health self-assessment test result:") {
            info.health = trimmed
                .split(':')
                .nth(1)
                .map(|s| s.trim().to_string())
                .unwrap_or_else(|| "UNKNOWN".to_string());
        } else if let Some(v) = trimmed.strip_prefix("SMART Health Status:") {
            info.health = v.trim().to_string();
        } else if let Some(v) = trimmed.strip_prefix("Temperature:") {
            info.temp_c = v.split_whitespace().next().and_then(|s| s.parse().ok());
        } else if let Some(v) = trimmed.strip_prefix("Percentage Used:") {
            info.wear_pct = v.trim().trim_end_matches('%').parse().ok();
        } else if let Some(v) = trimmed.strip_prefix("Power On Hours:") {
            info.power_on_hours = v.replace(',', "").trim().parse().ok();
        } else {
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() >= 10 && parts[0].parse::<u32>().is_ok() {
                let name = parts[1];
                let raw = parts[9];
                if name.contains("Reallocated_Sector") {
                    info.reallocated = raw.parse().ok();
                } else if name.contains("Power_On_Hours") && info.power_on_hours.is_none() {
                    info.power_on_hours = raw.parse().ok();
                } else if name.contains("Temperature_Celsius") && info.temp_c.is_none() {
                    info.temp_c = raw.parse().ok();
                } else if name.contains("Wear_Leveling") && info.wear_pct.is_none() {
                    info.wear_pct = parts[3].parse().ok();
                }
                if info.attributes.len() < 12 {
                    info.attributes.push((name.to_string(), raw.to_string()));
                }
            }
        }
    }
    info
}

fn fetch_smart_devices() -> (Vec<SmartDeviceInfo>, String) {
    let mut devs = Vec::new();
    if let Ok(entries) = fs::read_dir("/sys/block") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("loop")
                || name.starts_with("ram")
                || name.starts_with("zram")
                || name.starts_with("dm-")
            {
                continue;
            }
            devs.push(format!("/dev/{}", name));
        }
    }
    devs.sort();
    devs.truncate(8);
    let mut out = Vec::new();
    for dev in devs {
        match Command::new("smartctl")
            .args(["-H", "-A", "-i", &dev])
            .output()
        {
            Ok(o) => {
                let text = String::from_utf8_lossy(&o.stdout);
                if text.trim().is_empty() {
                    continue;
                }
                out.push(parse_smartctl_output(&dev, &text));
            }
            Err(_) => {
                return (
                    Vec::new(),
                    "smartctl not installed (install smartmontools)".to_string(),
                );
            }
        }
    }
    let note = if out.is_empty() {
        "SMART requires root/smartctl access".to_string()
    } else {
        String::new()
    };
    (out, note)
}

pub fn parse_mdstat(content: &str) -> Vec<StoragePoolInfo> {
    let mut out = Vec::new();
    let lines: Vec<&str> = content.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i].trim();
        if let Some((name, rest)) = line.split_once(" : ") {
            let name = name.trim();
            if !name.starts_with("md") {
                i += 1;
                continue;
            }
            let detail = if i + 1 < lines.len() {
                format!("{} | {}", rest.trim(), lines[i + 1].trim())
            } else {
                rest.trim().to_string()
            };
            let state = if rest.contains("active") && !detail.contains('_') {
                "HEALTHY"
            } else {
                "DEGRADED"
            }
            .to_string();
            out.push(StoragePoolInfo {
                kind: "RAID".to_string(),
                name: name.to_string(),
                state,
                detail,
            });
        }
        i += 1;
    }
    out
}

pub fn parse_lvm_vgs(content: &str) -> Vec<StoragePoolInfo> {
    let mut out = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parts: Vec<&str> = trimmed.split(':').collect();
        if parts.len() >= 4 {
            out.push(StoragePoolInfo {
                kind: "LVM".to_string(),
                name: parts[0].trim().to_string(),
                state: parts[3].trim().to_string(),
                detail: format!("size {} | free {}", parts[1].trim(), parts[2].trim()),
            });
        }
    }
    out
}

pub fn parse_btrfs_fs_show(content: &str) -> Vec<StoragePoolInfo> {
    let mut out = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("Label:") {
            out.push(StoragePoolInfo {
                kind: "btrfs".to_string(),
                name: trimmed
                    .split("uuid:")
                    .next()
                    .unwrap_or(trimmed)
                    .trim()
                    .to_string(),
                state: "ONLINE".to_string(),
                detail: trimmed.to_string(),
            });
        }
    }
    out
}

pub fn parse_zpool_status(content: &str) -> Vec<StoragePoolInfo> {
    let mut out = Vec::new();
    let mut cur_name: Option<String> = None;
    let mut cur_state = String::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(name) = trimmed.strip_prefix("pool:") {
            if let Some(prev) = cur_name.take() {
                out.push(StoragePoolInfo {
                    kind: "ZFS".to_string(),
                    name: prev,
                    state: cur_state.clone(),
                    detail: "zpool status".to_string(),
                });
            }
            cur_name = Some(name.trim().to_string());
            cur_state.clear();
        } else if let Some(state) = trimmed.strip_prefix("state:") {
            cur_state = state.trim().to_string();
        }
    }
    if let Some(prev) = cur_name {
        out.push(StoragePoolInfo {
            kind: "ZFS".to_string(),
            name: prev,
            state: cur_state,
            detail: "zpool status".to_string(),
        });
    }
    out
}

fn fetch_storage_pools() -> Vec<StoragePoolInfo> {
    let mut pools = Vec::new();
    if let Ok(md) = fs::read_to_string("/proc/mdstat") {
        pools.extend(parse_mdstat(&md));
    }
    if let Ok(out) = Command::new("vgs")
        .args([
            "--noheadings",
            "--separator",
            ":",
            "-o",
            "vg_name,vg_size,vg_free,vg_attr",
        ])
        .output()
    {
        if out.status.success() {
            pools.extend(parse_lvm_vgs(&String::from_utf8_lossy(&out.stdout)));
        }
    }
    if let Ok(out) = Command::new("btrfs").args(["filesystem", "show"]).output() {
        if out.status.success() {
            pools.extend(parse_btrfs_fs_show(&String::from_utf8_lossy(&out.stdout)));
        }
    }
    if let Ok(out) = Command::new("zpool").arg("status").output() {
        if out.status.success() {
            pools.extend(parse_zpool_status(&String::from_utf8_lossy(&out.stdout)));
        }
    }
    pools
}

pub fn audit_mount_options(proc_mounts: &str) -> Vec<MountAuditEntry> {
    let mut out = Vec::new();
    for line in proc_mounts.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 4 {
            continue;
        }
        let mp = parts[1];
        let fs_type = parts[2];
        let opts = parts[3];
        if !matches!(
            mp,
            "/" | "/tmp" | "/var" | "/var/tmp" | "/home" | "/dev/shm" | "/boot" | "/boot/efi"
        ) {
            continue;
        }
        let opt_set: HashSet<&str> = opts.split(',').collect();
        let mut issues = Vec::new();
        if matches!(mp, "/tmp" | "/var/tmp" | "/dev/shm") {
            if !opt_set.contains("nosuid") {
                issues.push("missing nosuid".to_string());
            }
            if !opt_set.contains("nodev") {
                issues.push("missing nodev".to_string());
            }
            if !opt_set.contains("noexec") {
                issues.push("missing noexec".to_string());
            }
        }
        if mp == "/home" && !opt_set.contains("nosuid") {
            issues.push("missing nosuid".to_string());
        }
        if opt_set.contains("errors=continue") {
            issues.push("errors=continue".to_string());
        }
        if opt_set.contains("ro") && mp == "/" {
            issues.push("mounted read-only".to_string());
        }
        out.push(MountAuditEntry {
            mount_point: mp.to_string(),
            fs_type: fs_type.to_string(),
            options: opts.to_string(),
            issues,
        });
    }
    out
}

pub fn parse_resolv_conf(content: &str) -> (Vec<String>, Vec<String>) {
    let mut dns = Vec::new();
    let mut search = Vec::new();
    for line in content.lines() {
        let trimmed = line.split('#').next().unwrap_or("").trim();
        let mut parts = trimmed.split_whitespace();
        match parts.next() {
            Some("nameserver") => {
                if let Some(ns) = parts.next() {
                    dns.push(ns.to_string());
                }
            }
            Some("search") | Some("domain") => {
                for dom in parts {
                    search.push(dom.to_string());
                }
            }
            _ => {}
        }
    }
    (dns, search)
}

fn hex_le_to_ipv4(hex: &str) -> String {
    if hex.len() != 8 {
        return hex.to_string();
    }
    if let Ok(v) = u32::from_str_radix(hex, 16) {
        let b = v.to_le_bytes();
        return format!("{}.{}.{}.{}", b[0], b[1], b[2], b[3]);
    }
    hex.to_string()
}

pub fn parse_proc_net_route(content: &str) -> Vec<RouteEntry> {
    let mut out = Vec::new();
    for line in content.lines().skip(1) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 8 {
            continue;
        }
        out.push(RouteEntry {
            iface: parts[0].to_string(),
            destination: hex_le_to_ipv4(parts[1]),
            gateway: hex_le_to_ipv4(parts[2]),
            flags: parts[3].to_string(),
            metric: parts[6].parse::<u32>().unwrap_or(0),
            mask: hex_le_to_ipv4(parts[7]),
        });
    }
    out
}

pub fn parse_ping_rtt_ms(content: &str) -> Option<f32> {
    for line in content.lines() {
        if let Some(idx) = line.find("time=") {
            let rest = &line[idx + 5..];
            let num = rest.split_whitespace().next()?;
            return num.parse::<f32>().ok();
        }
    }
    None
}

pub fn compute_proc_net_bw(
    sockets: &[SocketInfo],
    prev: &mut HashMap<u32, (u64, u64, usize, Instant)>,
    now: Instant,
) -> Vec<ProcNetBwEntry> {
    let mut by_pid: HashMap<u32, (String, u64, u64, usize)> = HashMap::new();
    for s in sockets {
        if let Some(pid) = s.pid {
            let name = s
                .process_name
                .clone()
                .unwrap_or_else(|| format!("pid:{}", pid));
            let entry = by_pid.entry(pid).or_insert((name, 0, 0, 0));
            entry.1 = entry.1.saturating_add(s.rx_queue as u64);
            entry.2 = entry.2.saturating_add(s.tx_queue as u64);
            entry.3 = entry.3.saturating_add(1);
        }
    }
    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(by_pid.len());
    for (pid, (name, rx_q, tx_q, conns)) in by_pid {
        seen.insert(pid);
        let (rx_bytes_s, tx_bytes_s, conn_rate_per_s) =
            if let Some((prx, ptx, pconn, pt)) = prev.get(&pid) {
                let dt = now.duration_since(*pt).as_secs_f64();
                if dt > 0.1 {
                    let drx = (rx_q.abs_diff(*prx) as f64 / dt) as u64;
                    let dtx = (tx_q.abs_diff(*ptx) as f64 / dt) as u64;
                    let dc = conns.saturating_sub(*pconn) as f32 / dt as f32;
                    (drx, dtx, dc)
                } else {
                    (0, 0, 0.0)
                }
            } else {
                (0, 0, 0.0)
            };
        prev.insert(pid, (rx_q, tx_q, conns, now));
        out.push(ProcNetBwEntry {
            pid,
            name,
            rx_bytes_s,
            tx_bytes_s,
            conn_count: conns,
            conn_rate_per_s,
        });
    }
    prev.retain(|k, _| seen.contains(k));
    out.sort_by(|a, b| {
        b.rx_bytes_s
            .saturating_add(b.tx_bytes_s)
            .cmp(&a.rx_bytes_s.saturating_add(a.tx_bytes_s))
            .then_with(|| b.conn_count.cmp(&a.conn_count))
            .then_with(|| a.pid.cmp(&b.pid))
    });
    out
}

pub fn parse_virsh_list(content: &str) -> Vec<VirtGuestInfo> {
    let mut out = Vec::new();
    for line in content.lines().skip(2) {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('-') {
            continue;
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() >= 3 {
            out.push(VirtGuestInfo {
                hypervisor: "libvirt".to_string(),
                name: parts[1].to_string(),
                state: parts[2..].join(" "),
                detail: format!("id={}", parts[0]),
            });
        }
    }
    out
}

pub fn parse_lxc_list(content: &str) -> Vec<VirtGuestInfo> {
    let mut out = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("NAME") || trimmed.starts_with("---") {
            continue;
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() >= 2 {
            out.push(VirtGuestInfo {
                hypervisor: "LXC".to_string(),
                name: parts[0].to_string(),
                state: parts[1].to_string(),
                detail: parts[2..].join(" "),
            });
        }
    }
    out
}

pub fn parse_machinectl_list(content: &str) -> Vec<VirtGuestInfo> {
    let mut out = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.starts_with("MACHINE")
            || trimmed.ends_with("machines listed.")
            || trimmed.starts_with("No machines")
        {
            continue;
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() >= 3 {
            out.push(VirtGuestInfo {
                hypervisor: "nspawn".to_string(),
                name: parts[0].to_string(),
                state: parts[1].to_string(),
                detail: parts[2..].join(" "),
            });
        }
    }
    out
}

fn fetch_virt_guests() -> Vec<VirtGuestInfo> {
    let mut guests = Vec::new();
    if let Ok(out) = Command::new("virsh").args(["list", "--all"]).output() {
        if out.status.success() {
            guests.extend(parse_virsh_list(&String::from_utf8_lossy(&out.stdout)));
        }
    }
    if let Ok(out) = Command::new("lxc-ls").arg("-f").output() {
        if out.status.success() {
            guests.extend(parse_lxc_list(&String::from_utf8_lossy(&out.stdout)));
        }
    }
    if let Ok(out) = Command::new("machinectl")
        .args(["list", "--no-pager", "--no-legend"])
        .output()
    {
        if out.status.success() {
            guests.extend(parse_machinectl_list(&String::from_utf8_lossy(&out.stdout)));
        }
    }
    guests
}

pub fn parse_kubelet_pods_json(json_str: &str) -> Vec<K8sPodInfo> {
    let Ok(val) = crate::sys::unix_http::JsonValue::parse(json_str) else {
        return Vec::new();
    };
    let Some(items) = val.get("items").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in items.iter().take(60) {
        let namespace = item
            .get("metadata")
            .and_then(|m| m.get("namespace"))
            .and_then(|v| v.as_str())
            .unwrap_or("default")
            .to_string();
        let name = item
            .get("metadata")
            .and_then(|m| m.get("name"))
            .and_then(|v| v.as_str())
            .unwrap_or("-")
            .to_string();
        let state = item
            .get("status")
            .and_then(|s| s.get("phase"))
            .and_then(|v| v.as_str())
            .unwrap_or("Unknown")
            .to_string();
        let container = item
            .get("spec")
            .and_then(|s| s.get("containers"))
            .and_then(|c| c.as_array())
            .and_then(|a| a.first())
            .and_then(|c| c.get("name"))
            .and_then(|v| v.as_str())
            .unwrap_or("-")
            .to_string();
        out.push(K8sPodInfo {
            namespace,
            name,
            state,
            container,
        });
    }
    out
}

pub fn parse_crictl_ps(content: &str) -> Vec<K8sPodInfo> {
    let mut out = Vec::new();
    for line in content.lines().skip(1).take(60) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 5 {
            out.push(K8sPodInfo {
                namespace: "cri".to_string(),
                name: parts[0].to_string(),
                state: parts[3].to_string(),
                container: parts[4].to_string(),
            });
        }
    }
    out
}

fn fetch_k8s_node() -> K8sNodeSnapshot {
    let host = fs::read_to_string("/etc/hostname")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "node".to_string());
    if let Ok(mut stream) = TcpStream::connect_timeout(
        &"127.0.0.1:10255".parse().unwrap(),
        Duration::from_millis(200),
    ) {
        let _ = stream.set_read_timeout(Some(Duration::from_millis(350)));
        let _ = stream.write_all(b"GET /pods HTTP/1.0\r\nHost: 127.0.0.1\r\n\r\n");
        let mut resp = String::new();
        if stream.read_to_string(&mut resp).is_ok() {
            if let Some((_, body)) = resp.split_once("\r\n\r\n") {
                return K8sNodeSnapshot {
                    available: true,
                    source: "kubelet 127.0.0.1:10255".to_string(),
                    node_name: host,
                    status: "Ready".to_string(),
                    pods: parse_kubelet_pods_json(body),
                    note: String::new(),
                };
            }
        }
    }
    for sock in [
        "/run/containerd/containerd.sock",
        "/run/crio/crio.sock",
        "/var/run/dockershim.sock",
    ] {
        if Path::new(sock).exists() {
            if let Ok(out) = Command::new("crictl").args(["ps", "-a"]).output() {
                if out.status.success() {
                    return K8sNodeSnapshot {
                        available: true,
                        source: format!("CRI ({})", sock),
                        node_name: host,
                        status: "CRI Socket Active".to_string(),
                        pods: parse_crictl_ps(&String::from_utf8_lossy(&out.stdout)),
                        note: String::new(),
                    };
                }
            }
            return K8sNodeSnapshot {
                available: true,
                source: format!("CRI socket ({})", sock),
                node_name: host,
                status: "Socket Detected".to_string(),
                pods: Vec::new(),
                note: "Install/authorize crictl or enable kubelet :10255 for pod list".to_string(),
            };
        }
    }
    K8sNodeSnapshot {
        available: false,
        source: "none".to_string(),
        note: "No kubelet (:10255) or CRI socket detected on this host".to_string(),
        ..Default::default()
    }
}

pub fn parse_proc_status_ctxt(content: &str) -> Option<(u64, u64)> {
    let mut vol = None;
    let mut nonvol = None;
    for line in content.lines() {
        if let Some(v) = line.strip_prefix("voluntary_ctxt_switches:") {
            vol = v.trim().parse::<u64>().ok();
        } else if let Some(v) = line.strip_prefix("nonvoluntary_ctxt_switches:") {
            nonvol = v.trim().parse::<u64>().ok();
        }
    }
    Some((vol?, nonvol?))
}

pub fn estimate_proc_energy(
    processes: &[ProcessInfo],
    total_watts: Option<f64>,
) -> Vec<ProcEnergyEntry> {
    let Some(total_w) = total_watts.filter(|w| *w > 0.0) else {
        return Vec::new();
    };
    let total_cpu: f64 = processes.iter().map(|p| p.cpu.max(0.0) as f64).sum();
    if total_cpu <= 0.01 {
        return Vec::new();
    }
    let mut out: Vec<ProcEnergyEntry> = processes
        .iter()
        .filter(|p| p.cpu > 0.0)
        .map(|p| ProcEnergyEntry {
            pid: p.pid.parse::<u32>().unwrap_or(0),
            name: p.name.clone(),
            cpu_pct: p.cpu,
            est_watts: total_w * (p.cpu as f64 / total_cpu),
        })
        .collect();
    out.sort_by(|a, b| {
        b.est_watts
            .partial_cmp(&a.est_watts)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out.truncate(30);
    out
}

pub fn parse_crontab_lines(source: &str, content: &str) -> Vec<CronEntry> {
    let has_user_col = source.starts_with("/etc/crontab") || source.starts_with("cron.d/");
    let mut out = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let first = trimmed.split_whitespace().next().unwrap_or("");
        if first.contains('=') && !first.starts_with('@') && !first.starts_with('*') {
            continue;
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if trimmed.starts_with('@') && parts.len() >= 2 {
            let (user, cmd_start) = if has_user_col && parts.len() >= 3 {
                (parts[1].to_string(), 2)
            } else {
                ("-".to_string(), 1)
            };
            out.push(CronEntry {
                source: source.to_string(),
                schedule: parts[0].to_string(),
                user,
                command: parts[cmd_start..].join(" "),
            });
        } else if parts.len() >= if has_user_col { 7 } else { 6 } {
            let (user, cmd_start) = if has_user_col {
                (parts[5].to_string(), 6)
            } else {
                ("-".to_string(), 5)
            };
            out.push(CronEntry {
                source: source.to_string(),
                schedule: parts[..5].join(" "),
                user,
                command: parts[cmd_start..].join(" "),
            });
        }
    }
    out
}

pub fn dedup_rapl_domains(mut raw: Vec<(String, String, f64)>) -> Vec<(String, f64)> {
    raw.sort_by(|a, b| {
        let a_mmio = a.0.contains("mmio");
        let b_mmio = b.0.contains("mmio");
        a_mmio.cmp(&b_mmio).then_with(|| a.0.cmp(&b.0))
    });
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (_, name, watts) in raw {
        if seen.insert(name.clone()) {
            out.push((name, watts));
        }
    }
    out.sort_by(|a, b| {
        let a_pkg = a.0.starts_with("package");
        let b_pkg = b.0.starts_with("package");
        b_pkg.cmp(&a_pkg).then_with(|| a.0.cmp(&b.0))
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const CGROUP_CPU_STAT: &str = include_str!("../../tests/fixtures/cgroup_cpu_stat.txt");
    const CGROUP_IO_STAT: &str = include_str!("../../tests/fixtures/cgroup_io_stat.txt");
    const PROC_MODULES: &str = include_str!("../../tests/fixtures/proc_modules.txt");
    const PROC_NET_ROUTE: &str = include_str!("../../tests/fixtures/proc_net_route.txt");
    const RESOLV_CONF: &str = include_str!("../../tests/fixtures/resolv_conf.txt");
    const MDSTAT: &str = include_str!("../../tests/fixtures/mdstat.txt");
    const NFT_RULESET: &str = include_str!("../../tests/fixtures/nft_ruleset.txt");
    const SMARTCTL: &str = include_str!("../../tests/fixtures/smartctl.txt");
    const CRONTAB: &str = include_str!("../../tests/fixtures/crontab.txt");

    #[test]
    fn test_cgroup_parsers() {
        let (usage, periods, throttled, t_us) = parse_cgroup_cpu_stat(CGROUP_CPU_STAT);
        assert_eq!(usage, 123456789);
        assert_eq!(periods, 500);
        assert_eq!(throttled, 12);
        assert_eq!(t_us, 450000);
        assert_eq!(parse_cgroup_cpu_max("50000 100000"), (Some(50000), 100000));
        assert_eq!(parse_cgroup_cpu_max("max 100000"), (None, 100000));
        assert_eq!(parse_cgroup_limit_u64("max\n"), None);
        assert_eq!(parse_cgroup_limit_u64("4096\n"), Some(4096));
        let (r, w) = parse_cgroup_io_stat(CGROUP_IO_STAT);
        assert_eq!(r, 1048576 + 512000);
        assert_eq!(w, 2097152 + 1024000);
    }

    #[test]
    fn test_kernel_parsers_and_taint() {
        let mods = parse_proc_modules(PROC_MODULES);
        assert_eq!(mods.len(), 3);
        assert_eq!(mods[0].name, "amdgpu");
        let flags = decode_kernel_taint((1 << 12) | (1 << 13));
        assert!(flags.contains(&"O:out_of_tree"));
        assert!(flags.contains(&"E:unsigned_module"));
        let entries = parse_dmesg_output("<3>[  12.345] ext4-fs error on sda1\n<6>[ 13.0] ok");
        assert_eq!(entries.len(), 2);
        assert!(dmesg_level_matches(&entries[0].level, 1));
        assert!(!dmesg_level_matches(&entries[1].level, 2));
    }

    #[test]
    fn test_security_and_firewall_parsers() {
        assert_eq!(parse_selinux_mode(Some("1\n"), true), "Enforcing");
        assert_eq!(parse_selinux_mode(None, false), "Disabled");
        assert_eq!(
            parse_apparmor_mode(Some("Y\n"), Some("p1\np2\n")),
            "Enabled (2 profiles)"
        );
        let (failed, sudo) = parse_security_log_lines(
            "Failed password for invalid user admin from 10.0.0.1\nsudo: alice : TTY=pts/0 ; COMMAND=/bin/ls\ncron: ok",
        );
        assert_eq!(failed.len(), 1);
        assert_eq!(sudo.len(), 1);

        let rules = parse_nft_ruleset_counters(NFT_RULESET);
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[0].packets, 1420);
        assert_eq!(rules[1].bytes, 3000);

        let ipt = "Chain INPUT (policy ACCEPT 0 packets, 0 bytes)\n pkts bytes target prot opt in out source destination\n 100 6400 ACCEPT tcp -- * * 0.0.0.0/0 0.0.0.0/0\n";
        let irules = parse_iptables_counters(ipt);
        assert_eq!(irules.len(), 1);
        assert_eq!(irules[0].packets, 100);
    }

    #[test]
    fn test_storage_parsers_and_mount_audit() {
        let pools = parse_mdstat(MDSTAT);
        assert_eq!(pools.len(), 1);
        assert_eq!(pools[0].name, "md0");
        assert_eq!(pools[0].state, "HEALTHY");
        assert_eq!(parse_lvm_vgs("vg0:100g:20g:wz--n-").len(), 1);
        assert_eq!(parse_btrfs_fs_show("Label: 'root' uuid: abc\n").len(), 1);
        assert_eq!(
            parse_zpool_status("  pool: tank\n state: ONLINE\n").len(),
            1
        );

        let smart = parse_smartctl_output("/dev/nvme0n1", SMARTCTL);
        assert_eq!(smart.health, "PASSED");
        assert_eq!(smart.temp_c, Some(35));
        assert_eq!(smart.wear_pct, Some(4));
        assert_eq!(smart.power_on_hours, Some(1234));
        assert_eq!(smart.reallocated, Some(0));

        let audits = audit_mount_options(
            "/dev/sda1 / ext4 rw,relatime 0 1\ntmpfs /tmp tmpfs rw,relatime 0 0\n",
        );
        assert_eq!(audits.len(), 2);
        assert!(!audits[1].issues.is_empty());
    }

    #[test]
    fn test_network_virt_k8s_power_cron_parsers() {
        let (dns, search) = parse_resolv_conf(RESOLV_CONF);
        assert_eq!(dns, vec!["1.1.1.1", "8.8.8.8"]);
        assert_eq!(search, vec!["home.arpa", "corp.example"]);

        let routes = parse_proc_net_route(PROC_NET_ROUTE);
        assert_eq!(routes.len(), 3);
        assert_eq!(routes[0].destination, "0.0.0.0");
        assert_eq!(routes[0].gateway, "192.168.1.1");
        assert_eq!(
            parse_ping_rtt_ms("64 bytes from 192.168.1.1: icmp_seq=1 ttl=64 time=1.42 ms"),
            Some(1.42)
        );

        let mut prev = HashMap::new();
        let sock = SocketInfo {
            protocol: crate::types::SocketProtocol::Tcp,
            local_addr: "127.0.0.1".into(),
            local_port: 8080,
            remote_addr: "127.0.0.1".into(),
            remote_port: 50000,
            state: "ESTABLISHED".into(),
            tx_queue: 2048,
            rx_queue: 4096,
            retransmits: 0,
            inode: 1,
            pid: Some(42),
            process_name: Some("app".into()),
        };
        let t0 = Instant::now();
        let _ = compute_proc_net_bw(std::slice::from_ref(&sock), &mut prev, t0);
        let mut sock2 = sock;
        sock2.rx_queue = 8192;
        let bw = compute_proc_net_bw(&[sock2], &mut prev, t0 + Duration::from_secs(1));
        assert_eq!(bw.len(), 1);
        assert!(bw[0].rx_bytes_s >= 4000);

        assert_eq!(
            parse_virsh_list(" Id Name State\n---\n 1 debian running\n").len(),
            1
        );
        assert_eq!(
            parse_lxc_list("NAME STATE AUTOSTART\nc1 RUNNING 0\n").len(),
            1
        );
        assert_eq!(
            parse_machinectl_list("dev container systemd-nspawn\n").len(),
            1
        );

        let pods = parse_kubelet_pods_json(
            r#"{"items":[{"metadata":{"namespace":"kube-system","name":"coredns"},"status":{"phase":"Running"},"spec":{"containers":[{"name":"coredns"}]}}]}"#,
        );
        assert_eq!(pods.len(), 1);
        assert_eq!(pods[0].name, "coredns");
        assert_eq!(
            parse_crictl_ps("CONTAINER IMAGE CREATED STATE NAME\nabc img 1m Running web\n").len(),
            1
        );

        assert_eq!(
            parse_proc_status_ctxt(
                "voluntary_ctxt_switches:\t120\nnonvoluntary_ctxt_switches:\t5\n"
            ),
            Some((120, 5))
        );

        let procs = vec![
            ProcessInfo {
                pid: "1".into(),
                name: "a".into(),
                cpu: 75.0,
                mem: 0,
                disk_read: 0,
                disk_write: 0,
                user: "root".into(),
                status: "R".into(),
                parent_pid: None,
                tree_prefix: String::new(),
                nice: 0,
                cgroup_unit: None,
            },
            ProcessInfo {
                pid: "2".into(),
                name: "b".into(),
                cpu: 25.0,
                mem: 0,
                disk_read: 0,
                disk_write: 0,
                user: "root".into(),
                status: "R".into(),
                parent_pid: None,
                tree_prefix: String::new(),
                nice: 0,
                cgroup_unit: None,
            },
        ];
        let pe = estimate_proc_energy(&procs, Some(20.0));
        assert_eq!(pe.len(), 2);
        assert!((pe[0].est_watts - 15.0).abs() < 0.01);

        let cron = parse_crontab_lines("/etc/crontab", CRONTAB);
        assert_eq!(cron.len(), 2);
        assert_eq!(cron[0].user, "root");
    }

    #[test]
    fn test_dedup_rapl_domains_prefers_msr_over_mmio() {
        let raw = vec![
            (
                "intel-rapl-mmio:0".to_string(),
                "package-0".to_string(),
                4.5,
            ),
            ("intel-rapl:0:1".to_string(), "uncore".to_string(), 0.02),
            ("intel-rapl:0".to_string(), "package-0".to_string(), 4.31),
            ("intel-rapl:0:0".to_string(), "core".to_string(), 0.58),
        ];
        let deduped = dedup_rapl_domains(raw);
        assert_eq!(deduped.len(), 3);
        assert_eq!(deduped[0], ("package-0".to_string(), 4.31));
        assert_eq!(deduped[1], ("core".to_string(), 0.58));
        assert_eq!(deduped[2], ("uncore".to_string(), 0.02));

        let mmio_only = vec![(
            "intel-rapl-mmio:0".to_string(),
            "package-0".to_string(),
            5.0,
        )];
        assert_eq!(
            dedup_rapl_domains(mmio_only),
            vec![("package-0".to_string(), 5.0)]
        );
    }
}
