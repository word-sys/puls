use std::collections::VecDeque;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use crate::sys::unix_http::JsonValue;
use crate::types::{
    AppState, DynamicData, GlobalUsage, PressureStallInfo, ProcessInfo, PsiMetric,
    SystemTemperatures,
};
use crate::utils::{current_timestamp, format_size, format_timestamp};

pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn render_snapshot_json(system_info: &[(String, String)], data: &DynamicData) -> String {
    let ts = current_timestamp();
    let ts_str = format_timestamp(ts as i64, "%Y-%m-%d %H:%M:%S");
    let u = &data.global_usage;

    let mut out = String::with_capacity(4096);
    out.push_str("{\n");
    out.push_str(&format!("  \"timestamp\": {},\n", ts));
    out.push_str(&format!("  \"time_str\": {},\n", json_escape(&ts_str)));

    out.push_str("  \"system_info\": {\n");
    for (i, (k, v)) in system_info.iter().enumerate() {
        let comma = if i + 1 < system_info.len() { "," } else { "" };
        out.push_str(&format!(
            "    {}: {}{}\n",
            json_escape(k),
            json_escape(v),
            comma
        ));
    }
    out.push_str("  },\n");

    let cpu_temp_json = data
        .temperatures
        .cpu_temp
        .map(|t| format!("{:.1}", t))
        .unwrap_or_else(|| "null".to_string());
    let gpu_util_json = u
        .gpu_util
        .map(|g| g.to_string())
        .unwrap_or_else(|| "null".to_string());

    out.push_str(&format!(
        "  \"global\": {{\"cpu_pct\": {:.2}, \"mem_used\": {}, \"mem_total\": {}, \"mem_cached\": {}, \"swap_used\": {}, \"swap_total\": {}, \"load_avg\": [{:.2}, {:.2}, {:.2}], \"uptime\": {}, \"net_down\": {}, \"net_up\": {}, \"disk_read\": {}, \"disk_write\": {}, \"cpu_temp\": {}, \"gpu_util\": {}, \"psi_cpu_10s\": {:.2}, \"psi_mem_10s\": {:.2}, \"psi_io_10s\": {:.2}}},\n",
        u.cpu,
        u.mem_used,
        u.mem_total,
        u.mem_cached,
        u.swap_used,
        u.swap_total,
        u.load_average.0,
        u.load_average.1,
        u.load_average.2,
        u.uptime,
        u.net_down,
        u.net_up,
        u.disk_read,
        u.disk_write,
        cpu_temp_json,
        gpu_util_json,
        data.pressure.cpu.some_avg10,
        data.pressure.memory.some_avg10,
        data.pressure.io.some_avg10,
    ));

    out.push_str("  \"top_processes\": [");
    let top_procs: Vec<&ProcessInfo> = data.processes.iter().take(15).collect();
    for (i, p) in top_procs.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "\n    {{\"pid\": {}, \"name\": {}, \"user\": {}, \"cpu\": {:.2}, \"mem\": {}, \"cgroup\": {}}}",
            json_escape(&p.pid),
            json_escape(&p.name),
            json_escape(&p.user),
            p.cpu,
            p.mem,
            p.cgroup_unit
                .as_deref()
                .map(json_escape)
                .unwrap_or_else(|| "null".to_string())
        ));
    }
    out.push_str("\n  ],\n");

    out.push_str("  \"disks\": [");
    for (i, d) in data.disks.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "\n    {{\"mount\": {}, \"device\": {}, \"fs\": {}, \"used\": {}, \"total\": {}, \"await_ms\": {:.2}, \"busy_pct\": {:.1}}}",
            json_escape(&d.name),
            json_escape(&d.device),
            json_escape(&d.fs),
            d.used,
            d.total,
            d.await_ms,
            d.busy_pct
        ));
    }
    out.push_str("\n  ],\n");

    out.push_str("  \"gpus\": [");
    if let Ok(ref gpus) = data.gpus {
        let opt_u32 = |v: Option<u32>| v.map(|x| x.to_string()).unwrap_or_else(|| "null".into());
        let opt_u64 = |v: Option<u64>| v.map(|x| x.to_string()).unwrap_or_else(|| "null".into());
        let opt_str = |v: &Option<String>| {
            v.as_deref()
                .map(json_escape)
                .unwrap_or_else(|| "null".into())
        };
        for (i, g) in gpus.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let procs_json: Vec<String> = g
                .gpu_processes
                .iter()
                .map(|p| {
                    format!(
                        "{{\"pid\": {}, \"name\": {}, \"kind\": {}, \"vram_bytes\": {}, \"gtt_bytes\": {}}}",
                        p.pid,
                        json_escape(&p.name),
                        json_escape(&p.kind),
                        p.vram_bytes,
                        p.gtt_bytes
                    )
                })
                .collect();
            out.push_str(&format!(
                "\n    {{\"name\": {}, \"brand\": {}, \"bus_id\": {}, \"driver\": {}, \"pstate\": {}, \"util\": {}, \"enc_util\": {}, \"dec_util\": {}, \"mem_used\": {}, \"mem_total\": {}, \"gtt_used\": {}, \"gtt_total\": {}, \"temp\": {}, \"mem_temp\": {}, \"junction_temp\": {}, \"core_mhz\": {}, \"max_core_mhz\": {}, \"mem_mhz\": {}, \"max_mem_mhz\": {}, \"power_mw\": {}, \"power_limit_mw\": {}, \"voltage_mv\": {}, \"runtime_suspended\": {}, \"procs\": [{}]}}",
                json_escape(&g.name),
                json_escape(&g.brand),
                opt_str(&g.pci_bus_id),
                json_escape(&g.driver_version),
                opt_str(&g.pstate),
                g.utilization,
                opt_u32(g.encoder_utilization),
                opt_u32(g.decoder_utilization),
                g.memory_used,
                g.memory_total,
                opt_u64(g.gtt_used),
                opt_u64(g.gtt_total),
                opt_u32(g.temperature),
                opt_u32(g.memory_temperature),
                opt_u32(g.junction_temp),
                g.graphics_clock,
                opt_u32(g.max_graphics_clock),
                g.memory_clock,
                opt_u32(g.max_memory_clock),
                g.power_usage,
                opt_u32(g.power_limit),
                opt_u32(g.voltage_mv),
                g.runtime_suspended,
                procs_json.join(", ")
            ));
        }
    }
    out.push_str("\n  ],\n");

    out.push_str("  \"zram\": [");
    for (i, z) in data.zram_devices.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "\n    {{\"device\": {}, \"algo\": {}, \"orig_bytes\": {}, \"compr_bytes\": {}, \"ratio\": {:.2}}}",
            json_escape(&z.device),
            json_escape(&z.algorithm),
            z.orig_bytes,
            z.compr_bytes,
            z.ratio()
        ));
    }
    out.push_str("\n  ]\n}\n");

    out
}

pub fn render_snapshot_markdown(system_info: &[(String, String)], data: &DynamicData) -> String {
    let ts_str = format_timestamp(current_timestamp() as i64, "%Y-%m-%d %H:%M:%S");
    let u = &data.global_usage;
    let mut md = format!("# PULS System Snapshot ({})\n\n## System\n", ts_str);
    for (k, v) in system_info {
        md.push_str(&format!("- **{}**: {}\n", k, v));
    }
    md.push_str(&format!(
        "\n## Resources\n- **CPU**: {:.1}%\n- **Memory**: {} / {} (Cached: {})\n- **Swap**: {} / {}\n- **Load Avg**: {:.2}, {:.2}, {:.2}\n",
        u.cpu,
        format_size(u.mem_used),
        format_size(u.mem_total),
        format_size(u.mem_cached),
        format_size(u.swap_used),
        format_size(u.swap_total),
        u.load_average.0,
        u.load_average.1,
        u.load_average.2
    ));
    if data.pressure.available {
        md.push_str(&format!(
            "- **PSI (10s)**: CPU {:.1}% | Memory {:.1}% | I/O {:.1}%\n",
            data.pressure.cpu.some_avg10,
            data.pressure.memory.some_avg10,
            data.pressure.io.some_avg10
        ));
    }
    if let Ok(ref gpus) = data.gpus {
        if !gpus.is_empty() {
            md.push_str("\n## GPUs\n| GPU | Brand | Util | Temp | Memory | Power | Driver |\n| :--- | :--- | ---: | ---: | ---: | ---: | :--- |\n");
            for g in gpus {
                let temp = g
                    .temperature
                    .map(|t| format!("{}°C", t))
                    .unwrap_or_else(|| "N/A".to_string());
                let power = if g.runtime_suspended {
                    "D3cold".to_string()
                } else {
                    format!("{:.1} W", g.power_usage as f64 / 1000.0)
                };
                md.push_str(&format!(
                    "| {} | {} | {}% | {} | {} / {} | {} | {} |\n",
                    g.name,
                    g.brand,
                    g.utilization,
                    temp,
                    format_size(g.memory_used),
                    format_size(g.memory_total),
                    power,
                    g.driver_version
                ));
            }
        }
    }
    md.push_str("\n## Top Processes\n| PID | Name | User | CPU% | Memory |\n| :--- | :--- | :--- | ---: | ---: |\n");
    for p in data.processes.iter().take(10) {
        md.push_str(&format!(
            "| {} | {} | {} | {:.1}% | {} |\n",
            p.pid,
            p.name,
            p.user,
            p.cpu,
            format_size(p.mem)
        ));
    }
    md
}

#[derive(Clone, Debug)]
pub struct FlightFrame {
    pub ts: u64,
    pub cpu: f32,
    pub mem_used: u64,
    pub mem_total: u64,
    pub mem_cached: u64,
    pub swap_used: u64,
    pub swap_total: u64,
    pub net_down: u64,
    pub net_up: u64,
    pub disk_read: u64,
    pub disk_write: u64,
    pub load_avg: (f64, f64, f64),
    pub uptime: u64,
    pub cpu_temp: Option<f32>,
    pub gpu_util: Option<u32>,
    pub psi_cpu: f32,
    pub psi_mem: f32,
    pub psi_io: f32,
    pub processes: Vec<ProcessInfo>,
}

impl FlightFrame {
    pub fn from_dynamic_data(data: &DynamicData) -> Self {
        let u = &data.global_usage;
        Self {
            ts: current_timestamp(),
            cpu: u.cpu,
            mem_used: u.mem_used,
            mem_total: u.mem_total,
            mem_cached: u.mem_cached,
            swap_used: u.swap_used,
            swap_total: u.swap_total,
            net_down: u.net_down,
            net_up: u.net_up,
            disk_read: u.disk_read,
            disk_write: u.disk_write,
            load_avg: u.load_average,
            uptime: u.uptime,
            cpu_temp: data.temperatures.cpu_temp,
            gpu_util: u.gpu_util,
            psi_cpu: data.pressure.cpu.some_avg10,
            psi_mem: data.pressure.memory.some_avg10,
            psi_io: data.pressure.io.some_avg10,
            processes: data.processes.iter().take(15).cloned().collect(),
        }
    }

    pub fn to_jsonl_line(&self) -> String {
        let cpu_temp_json = self
            .cpu_temp
            .map(|t| format!("{:.1}", t))
            .unwrap_or_else(|| "null".to_string());
        let gpu_util_json = self
            .gpu_util
            .map(|g| g.to_string())
            .unwrap_or_else(|| "null".to_string());

        let mut procs_json = String::from("[");
        for (i, p) in self.processes.iter().enumerate() {
            if i > 0 {
                procs_json.push(',');
            }
            procs_json.push_str(&format!(
                "{{\"pid\":{},\"name\":{},\"user\":{},\"cpu\":{:.2},\"mem\":{},\"cg\":{}}}",
                json_escape(&p.pid),
                json_escape(&p.name),
                json_escape(&p.user),
                p.cpu,
                p.mem,
                p.cgroup_unit
                    .as_deref()
                    .map(json_escape)
                    .unwrap_or_else(|| "null".to_string())
            ));
        }
        procs_json.push(']');

        format!(
            "{{\"ts\":{},\"cpu\":{:.2},\"mem_used\":{},\"mem_total\":{},\"mem_cached\":{},\"swap_used\":{},\"swap_total\":{},\"net_down\":{},\"net_up\":{},\"disk_read\":{},\"disk_write\":{},\"l1\":{:.2},\"l5\":{:.2},\"l15\":{:.2},\"uptime\":{},\"cpu_temp\":{},\"gpu_util\":{},\"psi_cpu\":{:.2},\"psi_mem\":{:.2},\"psi_io\":{:.2},\"procs\":{}}}",
            self.ts,
            self.cpu,
            self.mem_used,
            self.mem_total,
            self.mem_cached,
            self.swap_used,
            self.swap_total,
            self.net_down,
            self.net_up,
            self.disk_read,
            self.disk_write,
            self.load_avg.0,
            self.load_avg.1,
            self.load_avg.2,
            self.uptime,
            cpu_temp_json,
            gpu_util_json,
            self.psi_cpu,
            self.psi_mem,
            self.psi_io,
            procs_json
        )
    }

    pub fn from_jsonl_line(line: &str) -> Result<Self, String> {
        let val = JsonValue::parse(line)?;
        let get_u64 = |k: &str| val.get(k).and_then(|v| v.as_u64()).unwrap_or(0);
        let get_f64 = |k: &str| val.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0);

        let mut processes = Vec::new();
        if let Some(arr) = val.get("procs").and_then(|v| v.as_array()) {
            for item in arr {
                processes.push(ProcessInfo {
                    pid: item
                        .get("pid")
                        .and_then(|v| v.as_str())
                        .unwrap_or("0")
                        .to_string(),
                    name: item
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    user: item
                        .get("user")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    cpu: item.get("cpu").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                    mem: item.get("mem").and_then(|v| v.as_u64()).unwrap_or(0),
                    disk_read: 0,
                    disk_write: 0,
                    status: "Recorded".to_string(),
                    parent_pid: None,
                    tree_prefix: String::new(),
                    nice: 0,
                    cgroup_unit: item
                        .get("cg")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                });
            }
        }

        Ok(Self {
            ts: get_u64("ts"),
            cpu: get_f64("cpu") as f32,
            mem_used: get_u64("mem_used"),
            mem_total: get_u64("mem_total"),
            mem_cached: get_u64("mem_cached"),
            swap_used: get_u64("swap_used"),
            swap_total: get_u64("swap_total"),
            net_down: get_u64("net_down"),
            net_up: get_u64("net_up"),
            disk_read: get_u64("disk_read"),
            disk_write: get_u64("disk_write"),
            load_avg: (get_f64("l1"), get_f64("l5"), get_f64("l15")),
            uptime: get_u64("uptime"),
            cpu_temp: val
                .get("cpu_temp")
                .and_then(|v| v.as_f64())
                .map(|n| n as f32),
            gpu_util: val
                .get("gpu_util")
                .and_then(|v| v.as_u64())
                .map(|n| n as u32),
            psi_cpu: get_f64("psi_cpu") as f32,
            psi_mem: get_f64("psi_mem") as f32,
            psi_io: get_f64("psi_io") as f32,
            processes,
        })
    }
}

#[cfg(test)]
pub fn append_flight_frame(path: &Path, data: &DynamicData) -> Result<(), String> {
    append_flight_frame_rotated(path, data, 0, 0)
}

pub fn append_flight_frame_rotated(
    path: &Path,
    data: &DynamicData,
    max_bytes: u64,
    max_rotations: usize,
) -> Result<(), String> {
    let frame = FlightFrame::from_dynamic_data(data);
    let line = frame.to_jsonl_line();
    let incoming_len = line.len() as u64 + 1;

    if max_bytes > 0 {
        let existing_len = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        if existing_len > 0 && existing_len.saturating_add(incoming_len) > max_bytes {
            if max_rotations > 0 {
                let path_str = path.to_string_lossy();
                let oldest = format!("{}.{}", path_str, max_rotations);
                let _ = fs::remove_file(&oldest);
                for idx in (1..max_rotations).rev() {
                    let src = format!("{}.{}", path_str, idx);
                    let dst = format!("{}.{}", path_str, idx + 1);
                    if Path::new(&src).exists() {
                        let _ = fs::rename(&src, &dst);
                    }
                }
                let first_rot = format!("{}.1", path_str);
                let _ = fs::rename(path, &first_rot);
            } else {
                let _ = fs::write(path, "");
            }
        }
    }

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| format!("Failed opening {}: {}", path.display(), e))?;
    writeln!(file, "{}", line).map_err(|e| format!("Failed writing flight frame: {}", e))
}

pub const REPLAY_SPEEDS: &[f32] = &[0.25, 0.5, 1.0, 2.0, 4.0, 8.0];

pub fn step_replay_speed(current: f32, faster: bool) -> f32 {
    let cur = if current <= 0.0 { 1.0 } else { current };
    let idx = REPLAY_SPEEDS
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            ((**a - cur).abs())
                .partial_cmp(&(**b - cur).abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i)
        .unwrap_or(2);
    if faster {
        REPLAY_SPEEDS[(idx + 1).min(REPLAY_SPEEDS.len() - 1)]
    } else {
        REPLAY_SPEEDS[idx.saturating_sub(1)]
    }
}

pub fn is_replay_alert_frame(
    frame: &FlightFrame,
    rules: &crate::alerts::AlertRules,
    logical_cores: usize,
) -> bool {
    let cores = logical_cores.max(1) as f64;
    let mem_pct = if frame.mem_total > 0 {
        frame.mem_used as f32 / frame.mem_total as f32 * 100.0
    } else {
        0.0
    };
    (rules.cpu_pct > 0.0 && frame.cpu >= rules.cpu_pct)
        || (rules.mem_pct > 0.0 && mem_pct >= rules.mem_pct)
        || (rules.temp_c > 0.0 && frame.cpu_temp.is_some_and(|t| t >= rules.temp_c))
        || (rules.psi_cpu > 0.0 && frame.psi_cpu >= rules.psi_cpu)
        || (rules.psi_mem > 0.0 && frame.psi_mem >= rules.psi_mem * 2.0)
        || (rules.psi_io > 0.0 && frame.psi_io >= rules.psi_io)
        || (rules.load_per_core > 0.0 && frame.load_avg.0 / cores >= rules.load_per_core as f64)
}

pub fn find_next_alert_frame(
    frames: &[FlightFrame],
    current_idx: usize,
    rules: &crate::alerts::AlertRules,
    logical_cores: usize,
    forward: bool,
) -> Option<usize> {
    if frames.is_empty() {
        return None;
    }
    let len = frames.len();
    for step in 1..=len {
        let idx = if forward {
            (current_idx + step) % len
        } else {
            (current_idx + len - (step % len)) % len
        };
        if is_replay_alert_frame(&frames[idx], rules, logical_cores) {
            return Some(idx);
        }
    }
    None
}

pub fn filter_frames_by_time_range(
    frames: &[FlightFrame],
    from_ts: Option<u64>,
    to_ts: Option<u64>,
) -> Vec<FlightFrame> {
    frames
        .iter()
        .filter(|f| from_ts.is_none_or(|lo| f.ts >= lo) && to_ts.is_none_or(|hi| f.ts <= hi))
        .cloned()
        .collect()
}

pub fn export_replay_csv(frames: &[FlightFrame], start_idx: usize, end_idx: usize) -> String {
    let mut out = String::from(
        "timestamp,time_str,cpu_pct,mem_used,mem_total,mem_cached,swap_used,swap_total,net_down,net_up,disk_read,disk_write,load_1m,load_5m,load_15m,uptime,cpu_temp,gpu_util,psi_cpu,psi_mem,psi_io\n",
    );
    if frames.is_empty() {
        return out;
    }
    let lo = start_idx.min(end_idx).min(frames.len() - 1);
    let hi = start_idx.max(end_idx).min(frames.len() - 1);
    for f in &frames[lo..=hi] {
        let ts_str = format_timestamp(f.ts as i64, "%Y-%m-%d %H:%M:%S");
        let temp_str = f.cpu_temp.map(|t| format!("{:.1}", t)).unwrap_or_default();
        let gpu_str = f.gpu_util.map(|g| g.to_string()).unwrap_or_default();
        out.push_str(&format!(
            "{},{},{:.2},{},{},{},{},{},{},{},{},{},{:.2},{:.2},{:.2},{},{},{},{:.2},{:.2},{:.2}\n",
            f.ts,
            ts_str,
            f.cpu,
            f.mem_used,
            f.mem_total,
            f.mem_cached,
            f.swap_used,
            f.swap_total,
            f.net_down,
            f.net_up,
            f.disk_read,
            f.disk_write,
            f.load_avg.0,
            f.load_avg.1,
            f.load_avg.2,
            f.uptime,
            temp_str,
            gpu_str,
            f.psi_cpu,
            f.psi_mem,
            f.psi_io
        ));
    }
    out
}

pub fn load_flight_recording(path: &Path) -> Result<Vec<FlightFrame>, String> {
    let content = fs::read_to_string(path)
        .map_err(|e| format!("Failed reading {}: {}", path.display(), e))?;
    let mut frames = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(frame) = FlightFrame::from_jsonl_line(trimmed) {
            frames.push(frame);
        }
    }
    if frames.is_empty() {
        return Err(format!(
            "No valid flight frames found in {}",
            path.display()
        ));
    }
    Ok(frames)
}

pub fn apply_replay_frame(state: &mut AppState, frames: &[FlightFrame], idx: usize) {
    if frames.is_empty() {
        return;
    }
    let idx = idx.min(frames.len() - 1);
    let window_start = idx.saturating_sub(59);
    let slice = &frames[window_start..=idx];
    let current = &frames[idx];

    let mut cpu_history = VecDeque::with_capacity(60);
    let mut mem_history = VecDeque::with_capacity(60);
    let mut net_down_history = VecDeque::with_capacity(60);
    let mut net_up_history = VecDeque::with_capacity(60);
    let mut disk_read_history = VecDeque::with_capacity(60);
    let mut disk_write_history = VecDeque::with_capacity(60);
    let mut gpu_history = VecDeque::with_capacity(60);

    for f in slice {
        cpu_history.push_back(f.cpu);
        let mem_pct = if f.mem_total > 0 {
            (f.mem_used as f64 / f.mem_total as f64 * 100.0) as f32
        } else {
            0.0
        };
        mem_history.push_back(mem_pct);
        net_down_history.push_back(f.net_down);
        net_up_history.push_back(f.net_up);
        disk_read_history.push_back(f.disk_read);
        disk_write_history.push_back(f.disk_write);
        if let Some(g) = f.gpu_util {
            gpu_history.push_back(g);
        }
    }

    state.dynamic_data = DynamicData {
        processes: current.processes.clone(),
        global_usage: GlobalUsage {
            cpu: current.cpu,
            mem_used: current.mem_used,
            mem_total: current.mem_total,
            mem_cached: current.mem_cached,
            swap_used: current.swap_used,
            swap_total: current.swap_total,
            gpu_util: current.gpu_util,
            net_down: current.net_down,
            net_up: current.net_up,
            disk_read: current.disk_read,
            disk_write: current.disk_write,
            cpu_history,
            mem_history,
            net_down_history,
            net_up_history,
            disk_read_history,
            disk_write_history,
            gpu_history,
            load_average: current.load_avg,
            uptime: current.uptime,
            mem_details: None,
            self_overhead: Default::default(),
        },
        temperatures: SystemTemperatures {
            cpu_temp: current.cpu_temp,
        },
        pressure: PressureStallInfo {
            available: true,
            cpu: PsiMetric {
                some_avg10: current.psi_cpu,
                ..Default::default()
            },
            memory: PsiMetric {
                some_avg10: current.psi_mem,
                ..Default::default()
            },
            io: PsiMetric {
                some_avg10: current.psi_io,
                ..Default::default()
            },
        },
        ..Default::default()
    };

    let ts_str = format_timestamp(current.ts as i64, "%Y-%m-%d %H:%M:%S");
    let mode = if state.replay_playing {
        "PLAY"
    } else {
        "PAUSE"
    };
    let speed = if state.replay_speed <= 0.0 {
        1.0
    } else {
        state.replay_speed
    };
    let range_str = match (state.replay_range_start, state.replay_range_end) {
        (Some(s), Some(e)) => format!(" [range {}..{}]", s + 1, e + 1),
        (Some(s), None) => format!(" [mark {}..]", s + 1),
        _ => String::new(),
    };
    state.replay_status = Some(format!(
        "REPLAY {} {:.2}x {}/{} @ {}{} [Space:Play [/]:Spd </>:Scrub n/N:Alert m:Mark X:CSV]",
        mode,
        speed,
        idx + 1,
        frames.len(),
        ts_str,
        range_str
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_snapshot_json_and_markdown_render() {
        let sys_info = vec![
            ("OS".to_string(), "Ubuntu 24.04".to_string()),
            ("Hostname".to_string(), "puls-box".to_string()),
        ];
        let mut data = DynamicData::default();
        data.global_usage.cpu = 42.5;
        data.global_usage.mem_total = 16 * 1024 * 1024 * 1024;
        data.global_usage.mem_used = 8 * 1024 * 1024 * 1024;
        data.processes.push(ProcessInfo {
            pid: "123".to_string(),
            name: "puls".to_string(),
            cpu: 1.5,
            mem: 10 * 1024 * 1024,
            disk_read: 0,
            disk_write: 0,
            user: "root".to_string(),
            status: "Running".to_string(),
            parent_pid: None,
            tree_prefix: String::new(),
            nice: 0,
            cgroup_unit: Some("puls.service".to_string()),
        });

        let json_str = render_snapshot_json(&sys_info, &data);
        let parsed = JsonValue::parse(&json_str).expect("snapshot json must be valid JSON");
        assert_eq!(
            parsed
                .get("system_info")
                .and_then(|s| s.get("Hostname"))
                .and_then(|v| v.as_str()),
            Some("puls-box")
        );
        let md = render_snapshot_markdown(&sys_info, &data);
        assert!(md.contains("# PULS System Snapshot"));
        assert!(md.contains("| 123 | puls |"));
    }

    #[test]
    fn test_flight_recorder_jsonl_roundtrip() {
        let dir = std::env::temp_dir().join(format!("puls_flight_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let file_path = dir.join("flight.jsonl");

        let mut data = DynamicData::default();
        data.global_usage.cpu = 33.3;
        data.global_usage.mem_total = 8192 * 1024 * 1024;
        data.global_usage.mem_used = 4096 * 1024 * 1024;
        data.temperatures.cpu_temp = Some(58.5);
        data.pressure.cpu.some_avg10 = 1.25;
        data.processes.push(ProcessInfo {
            pid: "999".to_string(),
            name: "worker \"alpha\"".to_string(),
            cpu: 12.5,
            mem: 50 * 1024 * 1024,
            disk_read: 0,
            disk_write: 0,
            user: "alice".to_string(),
            status: "Running".to_string(),
            parent_pid: None,
            tree_prefix: String::new(),
            nice: 0,
            cgroup_unit: Some("worker.service".to_string()),
        });

        append_flight_frame(&file_path, &data).expect("append frame 1");
        data.global_usage.cpu = 66.6;
        append_flight_frame(&file_path, &data).expect("append frame 2");

        let loaded = load_flight_recording(&file_path).expect("load recording");
        assert_eq!(loaded.len(), 2);
        assert!((loaded[0].cpu - 33.3).abs() < 0.1);
        assert!((loaded[1].cpu - 66.6).abs() < 0.1);
        assert_eq!(loaded[0].cpu_temp, Some(58.5));
        assert_eq!(loaded[0].processes[0].name, "worker \"alpha\"");

        let mut state = AppState::default();
        apply_replay_frame(&mut state, &loaded, 1);
        assert!((state.dynamic_data.global_usage.cpu - 66.6).abs() < 0.1);
        assert!(state.replay_status.as_deref().unwrap().contains("2/2"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_flight_recorder_rotation_and_size_cap() {
        let dir = std::env::temp_dir().join(format!("puls_rot_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let file_path = dir.join("flight.jsonl");

        let mut data = DynamicData::default();
        for i in 0..8 {
            data.global_usage.cpu = i as f32 * 10.0;
            append_flight_frame_rotated(&file_path, &data, 350, 2).unwrap();
        }
        assert!(file_path.exists());
        assert!(dir.join("flight.jsonl.1").exists());
        assert!(dir.join("flight.jsonl.2").exists());
        assert!(!dir.join("flight.jsonl.3").exists());
        let loaded = load_flight_recording(&file_path).unwrap();
        assert!(!loaded.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_replay_alert_jump_speed_and_csv_export() {
        assert_eq!(step_replay_speed(1.0, true), 2.0);
        assert_eq!(step_replay_speed(1.0, false), 0.5);
        assert_eq!(step_replay_speed(8.0, true), 8.0);
        assert_eq!(step_replay_speed(0.25, false), 0.25);

        let make = |ts: u64, cpu: f32| FlightFrame {
            ts,
            cpu,
            mem_used: 100,
            mem_total: 1000,
            mem_cached: 0,
            swap_used: 0,
            swap_total: 0,
            net_down: 0,
            net_up: 0,
            disk_read: 0,
            disk_write: 0,
            load_avg: (0.1, 0.1, 0.1),
            uptime: 100,
            cpu_temp: Some(50.0),
            gpu_util: Some(10),
            psi_cpu: 0.0,
            psi_mem: 0.0,
            psi_io: 0.0,
            processes: Vec::new(),
        };
        let frames = vec![
            make(100, 10.0),
            make(110, 95.0),
            make(120, 20.0),
            make(130, 98.0),
        ];
        let rules = crate::alerts::AlertRules {
            cpu_pct: 90.0,
            ..Default::default()
        };
        assert_eq!(find_next_alert_frame(&frames, 0, &rules, 4, true), Some(1));
        assert_eq!(find_next_alert_frame(&frames, 1, &rules, 4, true), Some(3));
        assert_eq!(find_next_alert_frame(&frames, 0, &rules, 4, false), Some(3));

        let filtered = filter_frames_by_time_range(&frames, Some(110), Some(125));
        assert_eq!(filtered.len(), 2);
        assert_eq!(filtered[0].ts, 110);
        assert_eq!(filtered[1].ts, 120);

        let csv = export_replay_csv(&frames, 1, 2);
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with("timestamp,time_str,cpu_pct"));
        assert!(lines[1].contains(",95.00,"));
        assert!(lines[2].contains(",20.00,"));
    }
}
