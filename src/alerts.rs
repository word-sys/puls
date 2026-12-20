use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::types::DynamicData;
use crate::utils::{format_size, format_timestamp};

const MAX_ALERT_HISTORY: usize = 200;
const MAX_DISK_SAMPLES: usize = 30;
const OOM_SCAN_INTERVAL_SECS: u64 = 30;

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AlertSeverity {
    #[allow(dead_code)]
    Info,
    Warning,
    Critical,
}

impl AlertSeverity {
    pub fn as_str(self) -> &'static str {
        match self {
            AlertSeverity::Info => "INFO",
            AlertSeverity::Warning => "WARN",
            AlertSeverity::Critical => "CRIT",
        }
    }

    fn notify_urgency(self) -> &'static str {
        match self {
            AlertSeverity::Info => "low",
            AlertSeverity::Warning => "normal",
            AlertSeverity::Critical => "critical",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AlertRules {
    pub cpu_pct: f32,
    pub mem_pct: f32,
    pub disk_pct: f32,
    pub temp_c: f32,
    pub psi_cpu: f32,
    pub psi_mem: f32,
    pub psi_io: f32,
    pub load_per_core: f32,
    pub container_restarts: u32,
    pub cooldown_secs: u64,
    pub notify_desktop: bool,
    pub on_alert_cmd: Option<String>,
    pub log_file: Option<String>,
    pub cpu_spike_delta: f32,
    pub rss_spike_mb: u64,
    pub leak_samples: usize,
    pub leak_min_growth_mb: u64,
    pub disk_eta_warn_hours: f64,
}

impl Default for AlertRules {
    fn default() -> Self {
        Self {
            cpu_pct: 90.0,
            mem_pct: 90.0,
            disk_pct: 90.0,
            temp_c: 85.0,
            psi_cpu: 25.0,
            psi_mem: 10.0,
            psi_io: 25.0,
            load_per_core: 2.0,
            container_restarts: 1,
            cooldown_secs: 60,
            notify_desktop: false,
            on_alert_cmd: None,
            log_file: None,
            cpu_spike_delta: 35.0,
            rss_spike_mb: 128,
            leak_samples: 8,
            leak_min_growth_mb: 16,
            disk_eta_warn_hours: 72.0,
        }
    }
}

impl AlertRules {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Clone, Debug)]
pub struct AlertEvent {
    pub timestamp: u64,
    pub time_str: String,
    pub kind: String,
    pub severity: AlertSeverity,
    pub message: String,
    pub value: String,
}

#[derive(Clone, Debug)]
pub struct AnomalyHighlight {
    pub pid: u32,
    pub name: String,
    pub reason: String,
}

#[derive(Clone, Debug)]
pub struct LeakSuspect {
    pub pid: u32,
    pub name: String,
    pub initial_rss: u64,
    pub current_rss: u64,
    pub growth_bytes_per_min: u64,
    pub streak: usize,
}

#[derive(Clone, Debug)]
pub struct DiskFullPrediction {
    pub mount: String,
    pub used_pct: f32,
    pub bytes_per_sec: f64,
    pub hours_to_full: f64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OomKillEvent {
    pub timestamp: String,
    pub pid: Option<u32>,
    pub process: String,
    pub raw: String,
}

#[derive(Clone, Debug, Default)]
pub struct AlertSnapshot {
    pub active: Vec<AlertEvent>,
    pub history: VecDeque<AlertEvent>,
    pub anomalies: Vec<AnomalyHighlight>,
    pub anomalous_pids: HashSet<u32>,
    pub leak_suspects: Vec<LeakSuspect>,
    pub leak_pids: HashSet<u32>,
    pub disk_predictions: Vec<DiskFullPrediction>,
    pub oom_kills: Vec<OomKillEvent>,
    pub total_fired: u64,
}

#[derive(Clone, Debug)]
struct ProcTrack {
    name: String,
    last_cpu: f32,
    last_rss: u64,
    initial_rss: u64,
    initial_ts: u64,
    growth_streak: usize,
}

pub fn format_eta_hours(hours: f64) -> String {
    if hours < 1.0 {
        let mins = (hours * 60.0).round().max(1.0) as u64;
        format!("{}m", mins)
    } else if hours < 48.0 {
        format!("{:.1}h", hours)
    } else {
        format!("{:.1}d", hours / 24.0)
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

pub fn format_alert_json(ev: &AlertEvent) -> String {
    format!(
        "{{\"timestamp\":{},\"time_str\":\"{}\",\"severity\":\"{}\",\"kind\":\"{}\",\"value\":\"{}\",\"message\":\"{}\"}}",
        ev.timestamp,
        json_escape(&ev.time_str),
        ev.severity.as_str(),
        json_escape(&ev.kind),
        json_escape(&ev.value),
        json_escape(&ev.message)
    )
}

pub fn predict_disk_full_hours(samples: &[(f64, u64)], free_bytes: u64) -> Option<(f64, f64)> {
    if samples.len() < 3 || free_bytes == 0 {
        return None;
    }
    let t0 = samples[0].0;
    let t_last = samples[samples.len() - 1].0;
    if t_last - t0 < 2.0 {
        return None;
    }
    let n = samples.len() as f64;
    let mut sum_x = 0.0;
    let mut sum_y = 0.0;
    let mut sum_xx = 0.0;
    let mut sum_xy = 0.0;
    let y0 = samples[0].1 as f64;
    for &(t, used) in samples {
        let x = t - t0;
        let y = used as f64 - y0;
        sum_x += x;
        sum_y += y;
        sum_xx += x * x;
        sum_xy += x * y;
    }
    let denom = n * sum_xx - sum_x * sum_x;
    if denom.abs() < 1e-6 {
        return None;
    }
    let slope = (n * sum_xy - sum_x * sum_y) / denom;
    if !slope.is_finite() || slope <= 1.0 {
        return None;
    }
    let hours = (free_bytes as f64 / slope) / 3600.0;
    if !hours.is_finite() || hours <= 0.0 || hours > 8760.0 {
        return None;
    }
    Some((slope, hours))
}

fn extract_leading_timestamp(line: &str) -> String {
    let trimmed = line.trim();
    if let Some(rest) = trimmed.strip_prefix('[') {
        if let Some(end) = rest.find(']') {
            return rest[..end].trim().to_string();
        }
    }
    let first = trimmed.split_whitespace().next().unwrap_or("");
    if first.len() >= 10 && first.as_bytes()[4] == b'-' && first.as_bytes()[7] == b'-' {
        first.to_string()
    } else {
        String::new()
    }
}

pub fn parse_oom_kill_lines(input: &str) -> Vec<OomKillEvent> {
    let mut events = Vec::new();
    for line in input.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if let Some(pos) = lower.find("killed process ") {
            let after = &trimmed[pos + "killed process ".len()..];
            let mut parts = after.splitn(2, ' ');
            let pid = parts.next().and_then(|s| {
                s.trim_matches(|c: char| !c.is_ascii_digit())
                    .parse::<u32>()
                    .ok()
            });
            let proc_part = parts.next().unwrap_or("");
            let process = if let Some(lp) = proc_part.find('(') {
                let inner = &proc_part[lp + 1..];
                if let Some(rp) = inner.find(')') {
                    inner[..rp].to_string()
                } else {
                    inner
                        .split_whitespace()
                        .next()
                        .unwrap_or("unknown")
                        .to_string()
                }
            } else {
                proc_part
                    .split_whitespace()
                    .next()
                    .unwrap_or("unknown")
                    .to_string()
            };
            events.push(OomKillEvent {
                timestamp: extract_leading_timestamp(trimmed),
                pid,
                process,
                raw: trimmed.to_string(),
            });
            continue;
        }
        if lower.contains("oom-kill:") {
            let mut pid = None;
            let mut process = "unknown".to_string();
            for field in trimmed.split(',') {
                let f = field.trim();
                if let Some(val) = f.strip_prefix("task=") {
                    if !val.is_empty() {
                        process = val.to_string();
                    }
                } else if let Some(val) = f.strip_prefix("pid=") {
                    pid = val.trim().parse::<u32>().ok();
                }
            }
            events.push(OomKillEvent {
                timestamp: extract_leading_timestamp(trimmed),
                pid,
                process,
                raw: trimmed.to_string(),
            });
        }
    }
    events
}

fn scan_oom_kills_system() -> Vec<OomKillEvent> {
    if let Ok(out) = Command::new("journalctl")
        .args(["-k", "-n", "200", "--no-pager", "-o", "short-iso"])
        .output()
    {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            let parsed = parse_oom_kill_lines(&text);
            if !parsed.is_empty() {
                return parsed;
            }
        }
    }
    if let Ok(out) = Command::new("dmesg").output() {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            return parse_oom_kill_lines(&text);
        }
    }
    Vec::new()
}

fn command_exists(name: &str) -> bool {
    let Some(path_os) = std::env::var_os("PATH") else {
        return false;
    };
    for dir in std::env::split_paths(&path_os) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return true;
        }
    }
    false
}

pub struct AlertEngine {
    rules: AlertRules,
    safe_mode: bool,
    history: VecDeque<AlertEvent>,
    last_fired: HashMap<String, u64>,
    proc_tracks: HashMap<u32, ProcTrack>,
    disk_tracks: HashMap<String, VecDeque<(f64, u64)>>,
    container_prev_status: HashMap<String, String>,
    container_restart_counts: HashMap<String, u32>,
    seen_oom_lines: HashSet<String>,
    oom_kills: Vec<OomKillEvent>,
    last_oom_scan_secs: Option<u64>,
    notify_send_available: Option<bool>,
    total_fired: u64,
}

impl AlertEngine {
    pub fn new(rules: AlertRules, safe_mode: bool) -> Self {
        Self {
            rules,
            safe_mode,
            history: VecDeque::new(),
            last_fired: HashMap::new(),
            proc_tracks: HashMap::new(),
            disk_tracks: HashMap::new(),
            container_prev_status: HashMap::new(),
            container_restart_counts: HashMap::new(),
            seen_oom_lines: HashSet::new(),
            oom_kills: Vec::new(),
            last_oom_scan_secs: None,
            notify_send_available: None,
            total_fired: 0,
        }
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
        self.last_fired.clear();
        self.oom_kills.clear();
        self.total_fired = 0;
    }

    fn make_event(
        now_secs: u64,
        kind: String,
        severity: AlertSeverity,
        message: String,
        value: String,
    ) -> AlertEvent {
        let time_str = format_timestamp(now_secs as i64, "%H:%M:%S");
        AlertEvent {
            timestamp: now_secs,
            time_str,
            kind,
            severity,
            message,
            value,
        }
    }

    fn record_if_cooled_down(
        &mut self,
        event: AlertEvent,
        now_secs: u64,
        cooldown_key: &str,
        newly_fired: &mut Vec<AlertEvent>,
        dispatch_actions: bool,
    ) {
        let should_fire = match self.last_fired.get(cooldown_key) {
            Some(&prev) => now_secs.saturating_sub(prev) >= self.rules.cooldown_secs,
            None => true,
        };
        if !should_fire {
            return;
        }
        self.last_fired.insert(cooldown_key.to_string(), now_secs);
        self.total_fired = self.total_fired.saturating_add(1);
        if dispatch_actions {
            self.dispatch_alert_actions(&event);
        }
        self.history.push_front(event.clone());
        while self.history.len() > MAX_ALERT_HISTORY {
            self.history.pop_back();
        }
        newly_fired.push(event);
    }

    pub fn dispatch_alert_actions(&mut self, event: &AlertEvent) {
        if let Some(ref log_path) = self.rules.log_file {
            if !log_path.is_empty() {
                let p = Path::new(log_path);
                if let Some(parent) = p.parent() {
                    if !parent.as_os_str().is_empty() {
                        let _ = fs::create_dir_all(parent);
                    }
                }
                if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(p) {
                    let _ = writeln!(
                        file,
                        "[{}] [{}] [{}] {}",
                        event.time_str,
                        event.severity.as_str(),
                        event.kind,
                        event.message
                    );
                }
            }
        }

        if self.rules.notify_desktop {
            let available = *self
                .notify_send_available
                .get_or_insert_with(|| command_exists("notify-send"));
            if available {
                let _ = Command::new("notify-send")
                    .args([
                        "-u",
                        event.severity.notify_urgency(),
                        "PULS Alert",
                        &event.message,
                    ])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn();
            }
        }

        if !self.safe_mode {
            if let Some(ref cmd) = self.rules.on_alert_cmd {
                if !cmd.trim().is_empty() {
                    let _ = Command::new("sh")
                        .args(["-c", cmd])
                        .env("PULS_ALERT_KIND", &event.kind)
                        .env("PULS_ALERT_SEVERITY", event.severity.as_str())
                        .env("PULS_ALERT_MSG", &event.message)
                        .env("PULS_ALERT_VALUE", &event.value)
                        .stdin(Stdio::null())
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .spawn();
                }
            }
        }
    }

    pub fn evaluate(
        &mut self,
        data: &DynamicData,
        logical_cores: usize,
        now_secs: u64,
        dispatch_actions: bool,
    ) -> (AlertSnapshot, Vec<AlertEvent>) {
        let mut active = Vec::new();
        let mut newly_fired = Vec::new();
        let usage = &data.global_usage;
        let cores = logical_cores.max(1) as f32;

        if self.rules.cpu_pct > 0.0 && usage.cpu >= self.rules.cpu_pct {
            let sev = if usage.cpu >= 98.0 {
                AlertSeverity::Critical
            } else {
                AlertSeverity::Warning
            };
            let ev = Self::make_event(
                now_secs,
                "cpu".to_string(),
                sev,
                format!(
                    "CPU usage high: {:.1}% (threshold {:.0}%)",
                    usage.cpu, self.rules.cpu_pct
                ),
                format!("{:.1}%", usage.cpu),
            );
            self.record_if_cooled_down(
                ev.clone(),
                now_secs,
                "cpu",
                &mut newly_fired,
                dispatch_actions,
            );
            active.push(ev);
        }

        if self.rules.mem_pct > 0.0 && usage.mem_total > 0 {
            let mem_pct = (usage.mem_used as f64 / usage.mem_total as f64 * 100.0) as f32;
            if mem_pct >= self.rules.mem_pct {
                let sev = if mem_pct >= 96.0 {
                    AlertSeverity::Critical
                } else {
                    AlertSeverity::Warning
                };
                let ev = Self::make_event(
                    now_secs,
                    "mem".to_string(),
                    sev,
                    format!(
                        "Memory usage high: {:.1}% (threshold {:.0}%)",
                        mem_pct, self.rules.mem_pct
                    ),
                    format!("{:.1}%", mem_pct),
                );
                self.record_if_cooled_down(
                    ev.clone(),
                    now_secs,
                    "mem",
                    &mut newly_fired,
                    dispatch_actions,
                );
                active.push(ev);
            }
        }

        let mut seen_mounts = HashSet::new();
        let mut disk_predictions = Vec::new();
        for disk in &data.disks {
            if disk.total == 0 || !seen_mounts.insert(disk.name.clone()) {
                continue;
            }
            let used_pct = (disk.used as f64 / disk.total as f64 * 100.0) as f32;
            if self.rules.disk_pct > 0.0 && used_pct >= self.rules.disk_pct {
                let sev = if used_pct >= 96.0 {
                    AlertSeverity::Critical
                } else {
                    AlertSeverity::Warning
                };
                let ev = Self::make_event(
                    now_secs,
                    "disk".to_string(),
                    sev,
                    format!(
                        "Disk {} usage high: {:.1}% (threshold {:.0}%)",
                        disk.name, used_pct, self.rules.disk_pct
                    ),
                    format!("{:.1}%", used_pct),
                );
                let key = format!("disk:{}", disk.name);
                self.record_if_cooled_down(
                    ev.clone(),
                    now_secs,
                    &key,
                    &mut newly_fired,
                    dispatch_actions,
                );
                active.push(ev);
            }

            let track = self.disk_tracks.entry(disk.name.clone()).or_default();
            if track
                .back()
                .map(|&(t, _)| now_secs as f64 > t)
                .unwrap_or(true)
            {
                track.push_back((now_secs as f64, disk.used));
                while track.len() > MAX_DISK_SAMPLES {
                    track.pop_front();
                }
            }
            let slice: Vec<(f64, u64)> = track.iter().copied().collect();
            if let Some((bps, hours)) = predict_disk_full_hours(&slice, disk.free) {
                disk_predictions.push(DiskFullPrediction {
                    mount: disk.name.clone(),
                    used_pct,
                    bytes_per_sec: bps,
                    hours_to_full: hours,
                });
                if self.rules.disk_eta_warn_hours > 0.0 && hours <= self.rules.disk_eta_warn_hours {
                    let sev = if hours <= 12.0 {
                        AlertSeverity::Critical
                    } else {
                        AlertSeverity::Warning
                    };
                    let eta_str = format_eta_hours(hours);
                    let ev = Self::make_event(
                        now_secs,
                        "disk_eta".to_string(),
                        sev,
                        format!(
                            "Disk {} projected full in {} ({:.1}%)",
                            disk.name, eta_str, used_pct
                        ),
                        eta_str,
                    );
                    let key = format!("disk_eta:{}", disk.name);
                    self.record_if_cooled_down(
                        ev.clone(),
                        now_secs,
                        &key,
                        &mut newly_fired,
                        dispatch_actions,
                    );
                    active.push(ev);
                }
            }
        }
        disk_predictions.sort_by(|a, b| {
            a.hours_to_full
                .partial_cmp(&b.hours_to_full)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        if self.rules.temp_c > 0.0 {
            if let Some(temp) = data.temperatures.cpu_temp {
                if temp >= self.rules.temp_c {
                    let sev = if temp >= self.rules.temp_c + 10.0 {
                        AlertSeverity::Critical
                    } else {
                        AlertSeverity::Warning
                    };
                    let ev = Self::make_event(
                        now_secs,
                        "temp".to_string(),
                        sev,
                        format!(
                            "CPU temperature high: {:.1}°C (threshold {:.0}°C)",
                            temp, self.rules.temp_c
                        ),
                        format!("{:.1}°C", temp),
                    );
                    self.record_if_cooled_down(
                        ev.clone(),
                        now_secs,
                        "temp:cpu",
                        &mut newly_fired,
                        dispatch_actions,
                    );
                    active.push(ev);
                }
            }
            if let Ok(gpus) = &data.gpus {
                for gpu in gpus {
                    if gpu.runtime_suspended {
                        continue;
                    }
                    if let Some(gt) = gpu.temperature {
                        if gt as f32 >= self.rules.temp_c {
                            let ev = Self::make_event(
                                now_secs,
                                "temp".to_string(),
                                AlertSeverity::Warning,
                                format!(
                                    "GPU {} temperature high: {}°C (threshold {:.0}°C)",
                                    gpu.name, gt, self.rules.temp_c
                                ),
                                format!("{}°C", gt),
                            );
                            let key = format!("temp:gpu:{}", gpu.name);
                            self.record_if_cooled_down(
                                ev.clone(),
                                now_secs,
                                &key,
                                &mut newly_fired,
                                dispatch_actions,
                            );
                            active.push(ev);
                        }
                    }
                }
            }
        }

        if data.pressure.available {
            if self.rules.psi_cpu > 0.0 && data.pressure.cpu.some_avg10 >= self.rules.psi_cpu {
                let ev = Self::make_event(
                    now_secs,
                    "psi_cpu".to_string(),
                    AlertSeverity::Warning,
                    format!(
                        "CPU PSI stall high: {:.1}% (threshold {:.0}%)",
                        data.pressure.cpu.some_avg10, self.rules.psi_cpu
                    ),
                    format!("{:.1}%", data.pressure.cpu.some_avg10),
                );
                self.record_if_cooled_down(
                    ev.clone(),
                    now_secs,
                    "psi:cpu",
                    &mut newly_fired,
                    dispatch_actions,
                );
                active.push(ev);
            }
            if self.rules.psi_mem > 0.0
                && (data.pressure.memory.full_avg10 >= self.rules.psi_mem
                    || data.pressure.memory.some_avg10 >= self.rules.psi_mem * 2.0)
            {
                let ev = Self::make_event(
                    now_secs,
                    "psi_mem".to_string(),
                    AlertSeverity::Warning,
                    format!(
                        "Memory PSI stall high: some {:.1}% / full {:.1}%",
                        data.pressure.memory.some_avg10, data.pressure.memory.full_avg10
                    ),
                    format!("{:.1}%", data.pressure.memory.full_avg10),
                );
                self.record_if_cooled_down(
                    ev.clone(),
                    now_secs,
                    "psi:mem",
                    &mut newly_fired,
                    dispatch_actions,
                );
                active.push(ev);
            }
            if self.rules.psi_io > 0.0 && data.pressure.io.some_avg10 >= self.rules.psi_io {
                let ev = Self::make_event(
                    now_secs,
                    "psi_io".to_string(),
                    AlertSeverity::Warning,
                    format!(
                        "I/O PSI stall high: {:.1}% (threshold {:.0}%)",
                        data.pressure.io.some_avg10, self.rules.psi_io
                    ),
                    format!("{:.1}%", data.pressure.io.some_avg10),
                );
                self.record_if_cooled_down(
                    ev.clone(),
                    now_secs,
                    "psi:io",
                    &mut newly_fired,
                    dispatch_actions,
                );
                active.push(ev);
            }
        }

        if self.rules.load_per_core > 0.0 {
            let lpc = usage.load_average.0 as f32 / cores;
            if lpc >= self.rules.load_per_core {
                let sev = if lpc >= self.rules.load_per_core * 1.5 {
                    AlertSeverity::Critical
                } else {
                    AlertSeverity::Warning
                };
                let ev = Self::make_event(
                    now_secs,
                    "load".to_string(),
                    sev,
                    format!(
                        "Load per core high: {:.2} (threshold {:.2})",
                        lpc, self.rules.load_per_core
                    ),
                    format!("{:.2}", lpc),
                );
                self.record_if_cooled_down(
                    ev.clone(),
                    now_secs,
                    "load",
                    &mut newly_fired,
                    dispatch_actions,
                );
                active.push(ev);
            }
        }

        if self.rules.container_restarts > 0 {
            for c in &data.containers {
                let prev = self
                    .container_prev_status
                    .insert(c.id.clone(), c.status.clone());
                let st_lower = c.status.to_ascii_lowercase();
                let became_restarting = st_lower.contains("restarting")
                    && !prev
                        .as_deref()
                        .unwrap_or("")
                        .to_ascii_lowercase()
                        .contains("restarting");
                if became_restarting {
                    *self
                        .container_restart_counts
                        .entry(c.id.clone())
                        .or_insert(0) += 1;
                }
                let tracked_count = self
                    .container_restart_counts
                    .get(&c.id)
                    .copied()
                    .unwrap_or(0);
                let restarts = c.restarts.max(tracked_count);
                if restarts >= self.rules.container_restarts {
                    let ev = Self::make_event(
                        now_secs,
                        "container_restart".to_string(),
                        AlertSeverity::Warning,
                        format!(
                            "Container {} restarted {}x (threshold {})",
                            c.name, restarts, self.rules.container_restarts
                        ),
                        restarts.to_string(),
                    );
                    let key = format!("container_restart:{}", c.id);
                    self.record_if_cooled_down(
                        ev.clone(),
                        now_secs,
                        &key,
                        &mut newly_fired,
                        dispatch_actions,
                    );
                    active.push(ev);
                }
            }
        }

        let mut anomalies = Vec::new();
        let mut anomalous_pids = HashSet::new();
        let mut leak_suspects = Vec::new();
        let mut leak_pids = HashSet::new();
        let mut seen_pids = HashSet::with_capacity(data.processes.len());
        let mut pending_proc_events: Vec<(String, AlertEvent)> = Vec::new();
        let rss_spike_bytes = self.rules.rss_spike_mb.saturating_mul(1024 * 1024);
        let leak_min_bytes = self.rules.leak_min_growth_mb.saturating_mul(1024 * 1024);

        for p in &data.processes {
            let Ok(pid) = p.pid.parse::<u32>() else {
                continue;
            };
            seen_pids.insert(pid);
            let track = self.proc_tracks.entry(pid).or_insert_with(|| ProcTrack {
                name: p.name.clone(),
                last_cpu: p.cpu,
                last_rss: p.mem,
                initial_rss: p.mem,
                initial_ts: now_secs,
                growth_streak: 0,
            });

            if track.name != p.name {
                track.name = p.name.clone();
                track.last_cpu = p.cpu;
                track.last_rss = p.mem;
                track.initial_rss = p.mem;
                track.initial_ts = now_secs;
                track.growth_streak = 0;
                continue;
            }

            let cpu_delta = p.cpu - track.last_cpu;
            let rss_delta = p.mem.saturating_sub(track.last_rss);

            if self.rules.cpu_spike_delta > 0.0 && cpu_delta >= self.rules.cpu_spike_delta {
                let reason = format!("CPU +{:.1}% ({:.1}%)", cpu_delta, p.cpu);
                anomalies.push(AnomalyHighlight {
                    pid,
                    name: p.name.clone(),
                    reason: reason.clone(),
                });
                anomalous_pids.insert(pid);
                let ev = Self::make_event(
                    now_secs,
                    "anomaly_cpu".to_string(),
                    AlertSeverity::Warning,
                    format!("Process {} (PID {}) {}", p.name, pid, reason),
                    format!("+{:.1}%", cpu_delta),
                );
                pending_proc_events.push((format!("anomaly_cpu:{}", pid), ev));
            } else if rss_spike_bytes > 0 && rss_delta >= rss_spike_bytes {
                let reason = format!("RSS +{}", format_size(rss_delta));
                anomalies.push(AnomalyHighlight {
                    pid,
                    name: p.name.clone(),
                    reason: reason.clone(),
                });
                anomalous_pids.insert(pid);
                let ev = Self::make_event(
                    now_secs,
                    "anomaly_rss".to_string(),
                    AlertSeverity::Warning,
                    format!("Process {} (PID {}) {}", p.name, pid, reason),
                    format!("+{}", format_size(rss_delta)),
                );
                pending_proc_events.push((format!("anomaly_rss:{}", pid), ev));
            }

            if p.mem > track.last_rss {
                track.growth_streak = track.growth_streak.saturating_add(1);
            } else if p.mem < track.last_rss {
                track.initial_rss = p.mem;
                track.initial_ts = now_secs;
                track.growth_streak = 0;
            }
            track.last_cpu = p.cpu;
            track.last_rss = p.mem;

            let total_growth = p.mem.saturating_sub(track.initial_rss);
            if self.rules.leak_samples > 0
                && track.growth_streak >= self.rules.leak_samples
                && total_growth >= leak_min_bytes
            {
                let elapsed_mins =
                    (now_secs.saturating_sub(track.initial_ts) as f64 / 60.0).max(1.0 / 60.0);
                let rate_per_min = (total_growth as f64 / elapsed_mins) as u64;
                leak_suspects.push(LeakSuspect {
                    pid,
                    name: p.name.clone(),
                    initial_rss: track.initial_rss,
                    current_rss: p.mem,
                    growth_bytes_per_min: rate_per_min,
                    streak: track.growth_streak,
                });
                leak_pids.insert(pid);
                let ev = Self::make_event(
                    now_secs,
                    "leak_suspect".to_string(),
                    AlertSeverity::Warning,
                    format!(
                        "Possible leak: {} (PID {}) +{} ({}/m)",
                        p.name,
                        pid,
                        format_size(total_growth),
                        format_size(rate_per_min)
                    ),
                    format!("+{}", format_size(total_growth)),
                );
                pending_proc_events.push((format!("leak:{}", pid), ev));
            }
        }
        for (key, ev) in pending_proc_events {
            self.record_if_cooled_down(
                ev.clone(),
                now_secs,
                &key,
                &mut newly_fired,
                dispatch_actions,
            );
            active.push(ev);
        }
        self.proc_tracks.retain(|pid, _| seen_pids.contains(pid));
        leak_suspects.sort_by_key(|b| std::cmp::Reverse(b.growth_bytes_per_min));

        let should_scan_oom = match self.last_oom_scan_secs {
            Some(prev) => now_secs.saturating_sub(prev) >= OOM_SCAN_INTERVAL_SECS,
            None => true,
        };
        if should_scan_oom {
            self.last_oom_scan_secs = Some(now_secs);
            let found = scan_oom_kills_system();
            for oom in found {
                if self.seen_oom_lines.insert(oom.raw.clone()) {
                    let ev = Self::make_event(
                        now_secs,
                        "oom_kill".to_string(),
                        AlertSeverity::Critical,
                        format!(
                            "OOM kill detected: {} (PID {})",
                            oom.process,
                            oom.pid
                                .map(|id| id.to_string())
                                .unwrap_or_else(|| "?".to_string())
                        ),
                        oom.process.clone(),
                    );
                    self.record_if_cooled_down(
                        ev.clone(),
                        now_secs,
                        &format!("oom:{}", oom.raw),
                        &mut newly_fired,
                        dispatch_actions,
                    );
                    active.push(ev);
                    self.oom_kills.insert(0, oom);
                    if self.oom_kills.len() > 25 {
                        self.oom_kills.truncate(25);
                    }
                }
            }
        }

        let snap = AlertSnapshot {
            active,
            history: self.history.clone(),
            anomalies,
            anomalous_pids,
            leak_suspects,
            leak_pids,
            disk_predictions,
            oom_kills: self.oom_kills.clone(),
            total_fired: self.total_fired,
        };
        (snap, newly_fired)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{
        ContainerInfo, DetailedDiskInfo, GlobalUsage, GpuInfo, PressureStallInfo, ProcessInfo,
        PsiMetric, SystemTemperatures,
    };

    fn make_proc(pid: &str, name: &str, cpu: f32, mem: u64) -> ProcessInfo {
        ProcessInfo {
            pid: pid.to_string(),
            name: name.to_string(),
            cpu,
            mem,
            disk_read: 0,
            disk_write: 0,
            user: "root".to_string(),
            status: "Running".to_string(),
            parent_pid: None,
            tree_prefix: String::new(),
            nice: 0,
            cgroup_unit: None,
        }
    }

    #[test]
    fn test_thresholds_and_cooldown() {
        let rules = AlertRules {
            cpu_pct: 80.0,
            mem_pct: 80.0,
            disk_pct: 85.0,
            temp_c: 80.0,
            psi_cpu: 20.0,
            psi_mem: 10.0,
            psi_io: 20.0,
            load_per_core: 1.5,
            container_restarts: 2,
            cooldown_secs: 60,
            ..Default::default()
        };
        let mut engine = AlertEngine::new(rules, true);
        engine.last_oom_scan_secs = Some(1000);

        let data = DynamicData {
            global_usage: GlobalUsage {
                cpu: 92.0,
                mem_used: 900,
                mem_total: 1000,
                load_average: (12.0, 8.0, 4.0),
                ..Default::default()
            },
            temperatures: SystemTemperatures {
                cpu_temp: Some(88.0),
            },
            disks: vec![DetailedDiskInfo {
                name: "/".to_string(),
                used: 90,
                total: 100,
                free: 10,
                ..Default::default()
            }],
            pressure: PressureStallInfo {
                available: true,
                cpu: PsiMetric {
                    some_avg10: 30.0,
                    ..Default::default()
                },
                memory: PsiMetric {
                    some_avg10: 25.0,
                    full_avg10: 12.0,
                    ..Default::default()
                },
                io: PsiMetric {
                    some_avg10: 30.0,
                    ..Default::default()
                },
            },
            containers: vec![ContainerInfo {
                id: "abc".to_string(),
                name: "web".to_string(),
                status: "Up 2m".to_string(),
                cpu: "1%".to_string(),
                mem: "10M".to_string(),
                net_down: "0".to_string(),
                net_up: "0".to_string(),
                disk_r: "0".to_string(),
                disk_w: "0".to_string(),
                image: "nginx".to_string(),
                ports: String::new(),
                restarts: 3,
            }],
            gpus: Ok(vec![GpuInfo {
                name: "RTX".to_string(),
                temperature: Some(86),
                runtime_suspended: false,
                ..Default::default()
            }]),
            ..Default::default()
        };

        let (snap1, fired1) = engine.evaluate(&data, 4, 1000, false);
        assert!(snap1.active.len() >= 9);
        assert_eq!(fired1.len(), snap1.active.len());

        let (snap2, fired2) = engine.evaluate(&data, 4, 1010, false);
        assert_eq!(snap2.active.len(), snap1.active.len());
        assert!(fired2.is_empty());

        let (_snap3, fired3) = engine.evaluate(&data, 4, 1070, false);
        assert_eq!(fired3.len(), snap1.active.len());
    }

    #[test]
    fn test_anomaly_and_memory_leak_detection() {
        let rules = AlertRules {
            cpu_spike_delta: 30.0,
            rss_spike_mb: 100,
            leak_samples: 3,
            leak_min_growth_mb: 10,
            cooldown_secs: 0,
            ..Default::default()
        };
        let mut engine = AlertEngine::new(rules, true);
        engine.last_oom_scan_secs = Some(100);

        let mb = 1024 * 1024u64;
        let mut data = DynamicData {
            processes: vec![make_proc("42", "worker", 5.0, 50 * mb)],
            ..Default::default()
        };
        let (s0, _) = engine.evaluate(&data, 4, 100, false);
        assert!(s0.anomalies.is_empty());
        assert!(s0.leak_suspects.is_empty());

        data.processes[0].cpu = 50.0;
        data.processes[0].mem = 55 * mb;
        let (s1, _) = engine.evaluate(&data, 4, 110, false);
        assert!(s1.anomalous_pids.contains(&42));
        assert!(s1.leak_suspects.is_empty());

        data.processes[0].cpu = 50.0;
        data.processes[0].mem = 60 * mb;
        engine.evaluate(&data, 4, 120, false);

        data.processes[0].mem = 66 * mb;
        let (s3, _) = engine.evaluate(&data, 4, 130, false);
        assert!(s3.leak_pids.contains(&42));
        assert_eq!(s3.leak_suspects[0].streak, 3);

        data.processes[0].mem = 60 * mb;
        let (s4, _) = engine.evaluate(&data, 4, 140, false);
        assert!(s4.leak_suspects.is_empty());
    }

    #[test]
    fn test_disk_full_ols_predictor() {
        let growing = vec![(0.0, 1000u64), (10.0, 2000u64), (20.0, 3000u64)];
        let (slope, hours) = predict_disk_full_hours(&growing, 360_000).unwrap();
        assert!((slope - 100.0).abs() < 1e-3);
        assert!((hours - 1.0).abs() < 1e-3);

        let flat = vec![(0.0, 1000u64), (10.0, 1000u64), (20.0, 1000u64)];
        assert!(predict_disk_full_hours(&flat, 50_000).is_none());

        let shrinking = vec![(0.0, 3000u64), (10.0, 2000u64), (20.0, 1000u64)];
        assert!(predict_disk_full_hours(&shrinking, 50_000).is_none());
    }

    #[test]
    fn test_parse_oom_kill_lines() {
        let sample = "\
[1234.5678] Out of memory: Killed process 9876 (python3) total-vm:1000kB
2026-12-20T12:00:00+0000 host kernel: oom-kill:constraint=CONSTRAINT_MEMCG,task=java,pid=5432,uid=1000
";
        let events = parse_oom_kill_lines(sample);
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].pid, Some(9876));
        assert_eq!(events[0].process, "python3");
        assert_eq!(events[0].timestamp, "1234.5678");
        assert_eq!(events[1].pid, Some(5432));
        assert_eq!(events[1].process, "java");
    }

    #[test]
    fn test_log_action_and_safe_mode_blocks_cmd() {
        let dir = std::env::temp_dir().join(format!("puls_alert_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let log_file = dir.join("alerts.log");
        let marker_file = dir.join("cmd_ran");
        let rules = AlertRules {
            log_file: Some(log_file.to_string_lossy().into_owned()),
            on_alert_cmd: Some(format!("touch {}", marker_file.display())),
            ..Default::default()
        };
        let mut engine = AlertEngine::new(rules, true);
        let ev = AlertEngine::make_event(
            1000,
            "cpu".to_string(),
            AlertSeverity::Critical,
            "CPU test alert".to_string(),
            "99%".to_string(),
        );
        engine.dispatch_alert_actions(&ev);
        let content = fs::read_to_string(&log_file).unwrap();
        assert!(content.contains("[CRIT] [cpu] CPU test alert"));
        assert!(!marker_file.exists());
        let json = format_alert_json(&ev);
        assert!(json.contains("\"severity\":\"CRIT\""));
        let _ = fs::remove_dir_all(&dir);
    }
}
