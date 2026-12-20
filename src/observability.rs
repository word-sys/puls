use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::alerts::{AlertEngine, AlertRules, AlertSeverity, AlertSnapshot};
use crate::monitors::DataCollector;
use crate::sys::unix_http::JsonValue;
use crate::types::{AppConfig, DynamicData, GlobalUsage};
use crate::utils::{current_timestamp, format_size, format_timestamp, LockExt};

fn prom_escape_label(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            c => out.push(c),
        }
    }
    out
}

pub fn render_prometheus_metrics(data: &DynamicData, active_alerts: usize) -> String {
    let u = &data.global_usage;
    let mut out = String::with_capacity(4096);

    out.push_str("# HELP puls_cpu_usage_percent Total CPU usage percentage\n");
    out.push_str("# TYPE puls_cpu_usage_percent gauge\n");
    out.push_str(&format!("puls_cpu_usage_percent {:.2}\n", u.cpu));

    out.push_str("# HELP puls_memory_used_bytes Used memory in bytes\n");
    out.push_str("# TYPE puls_memory_used_bytes gauge\n");
    out.push_str(&format!("puls_memory_used_bytes {}\n", u.mem_used));
    out.push_str("# HELP puls_memory_total_bytes Total memory in bytes\n");
    out.push_str("# TYPE puls_memory_total_bytes gauge\n");
    out.push_str(&format!("puls_memory_total_bytes {}\n", u.mem_total));
    out.push_str("# HELP puls_memory_cached_bytes Cached memory in bytes\n");
    out.push_str("# TYPE puls_memory_cached_bytes gauge\n");
    out.push_str(&format!("puls_memory_cached_bytes {}\n", u.mem_cached));
    out.push_str("# HELP puls_swap_used_bytes Used swap in bytes\n");
    out.push_str("# TYPE puls_swap_used_bytes gauge\n");
    out.push_str(&format!("puls_swap_used_bytes {}\n", u.swap_used));
    out.push_str("# HELP puls_swap_total_bytes Total swap in bytes\n");
    out.push_str("# TYPE puls_swap_total_bytes gauge\n");
    out.push_str(&format!("puls_swap_total_bytes {}\n", u.swap_total));

    out.push_str("# HELP puls_load_average System load average\n");
    out.push_str("# TYPE puls_load_average gauge\n");
    out.push_str(&format!(
        "puls_load_average{{period=\"1m\"}} {:.2}\n",
        u.load_average.0
    ));
    out.push_str(&format!(
        "puls_load_average{{period=\"5m\"}} {:.2}\n",
        u.load_average.1
    ));
    out.push_str(&format!(
        "puls_load_average{{period=\"15m\"}} {:.2}\n",
        u.load_average.2
    ));

    out.push_str("# HELP puls_uptime_seconds System uptime in seconds\n");
    out.push_str("# TYPE puls_uptime_seconds gauge\n");
    out.push_str(&format!("puls_uptime_seconds {}\n", u.uptime));

    out.push_str("# HELP puls_network_rx_bytes_per_sec Network receive rate in bytes/sec\n");
    out.push_str("# TYPE puls_network_rx_bytes_per_sec gauge\n");
    out.push_str(&format!("puls_network_rx_bytes_per_sec {}\n", u.net_down));
    out.push_str("# HELP puls_network_tx_bytes_per_sec Network transmit rate in bytes/sec\n");
    out.push_str("# TYPE puls_network_tx_bytes_per_sec gauge\n");
    out.push_str(&format!("puls_network_tx_bytes_per_sec {}\n", u.net_up));

    out.push_str("# HELP puls_disk_read_bytes_per_sec Disk read rate in bytes/sec\n");
    out.push_str("# TYPE puls_disk_read_bytes_per_sec gauge\n");
    out.push_str(&format!("puls_disk_read_bytes_per_sec {}\n", u.disk_read));
    out.push_str("# HELP puls_disk_write_bytes_per_sec Disk write rate in bytes/sec\n");
    out.push_str("# TYPE puls_disk_write_bytes_per_sec gauge\n");
    out.push_str(&format!("puls_disk_write_bytes_per_sec {}\n", u.disk_write));

    if let Some(temp) = data.temperatures.cpu_temp {
        out.push_str("# HELP puls_cpu_temperature_celsius CPU temperature in Celsius\n");
        out.push_str("# TYPE puls_cpu_temperature_celsius gauge\n");
        out.push_str(&format!("puls_cpu_temperature_celsius {:.1}\n", temp));
    }

    if data.pressure.available {
        out.push_str("# HELP puls_psi_some_avg10 PSI 10-second stall percentage\n");
        out.push_str("# TYPE puls_psi_some_avg10 gauge\n");
        out.push_str(&format!(
            "puls_psi_some_avg10{{resource=\"cpu\"}} {:.2}\n",
            data.pressure.cpu.some_avg10
        ));
        out.push_str(&format!(
            "puls_psi_some_avg10{{resource=\"memory\"}} {:.2}\n",
            data.pressure.memory.some_avg10
        ));
        out.push_str(&format!(
            "puls_psi_some_avg10{{resource=\"io\"}} {:.2}\n",
            data.pressure.io.some_avg10
        ));
    }

    let mut seen_mounts = HashSet::new();
    let mut disk_lines = Vec::new();
    for d in &data.disks {
        if d.total == 0 || !seen_mounts.insert(d.name.as_str()) {
            continue;
        }
        let mount = prom_escape_label(&d.name);
        let device = prom_escape_label(&d.device);
        disk_lines.push((mount, device, d.used, d.total, d.busy_pct));
    }
    if !disk_lines.is_empty() {
        out.push_str("# HELP puls_disk_used_bytes Disk used space in bytes\n");
        out.push_str("# TYPE puls_disk_used_bytes gauge\n");
        for (m, dev, used, _, _) in &disk_lines {
            out.push_str(&format!(
                "puls_disk_used_bytes{{mount=\"{}\",device=\"{}\"}} {}\n",
                m, dev, used
            ));
        }
        out.push_str("# HELP puls_disk_total_bytes Disk total space in bytes\n");
        out.push_str("# TYPE puls_disk_total_bytes gauge\n");
        for (m, dev, _, total, _) in &disk_lines {
            out.push_str(&format!(
                "puls_disk_total_bytes{{mount=\"{}\",device=\"{}\"}} {}\n",
                m, dev, total
            ));
        }
        out.push_str("# HELP puls_disk_busy_percent Disk busy percentage\n");
        out.push_str("# TYPE puls_disk_busy_percent gauge\n");
        for (m, dev, _, _, busy) in &disk_lines {
            out.push_str(&format!(
                "puls_disk_busy_percent{{mount=\"{}\",device=\"{}\"}} {:.1}\n",
                m, dev, busy
            ));
        }
    }

    if let Ok(ref gpus) = data.gpus {
        let awake: Vec<_> = gpus.iter().filter(|g| !g.runtime_suspended).collect();
        if !awake.is_empty() {
            out.push_str("# HELP puls_gpu_utilization_percent GPU utilization percentage\n");
            out.push_str("# TYPE puls_gpu_utilization_percent gauge\n");
            for (idx, g) in awake.iter().enumerate() {
                let name = prom_escape_label(&g.name);
                let brand = prom_escape_label(&g.brand);
                out.push_str(&format!(
                    "puls_gpu_utilization_percent{{index=\"{}\",name=\"{}\",brand=\"{}\"}} {}\n",
                    idx, name, brand, g.utilization
                ));
            }
            out.push_str("# HELP puls_gpu_memory_used_bytes GPU memory used in bytes\n");
            out.push_str("# TYPE puls_gpu_memory_used_bytes gauge\n");
            for (idx, g) in awake.iter().enumerate() {
                let name = prom_escape_label(&g.name);
                out.push_str(&format!(
                    "puls_gpu_memory_used_bytes{{index=\"{}\",name=\"{}\"}} {}\n",
                    idx, name, g.memory_used
                ));
            }
            out.push_str("# HELP puls_gpu_memory_total_bytes GPU memory total in bytes\n");
            out.push_str("# TYPE puls_gpu_memory_total_bytes gauge\n");
            for (idx, g) in awake.iter().enumerate() {
                let name = prom_escape_label(&g.name);
                out.push_str(&format!(
                    "puls_gpu_memory_total_bytes{{index=\"{}\",name=\"{}\"}} {}\n",
                    idx, name, g.memory_total
                ));
            }
            let with_temp: Vec<_> = awake
                .iter()
                .enumerate()
                .filter_map(|(i, g)| g.temperature.map(|t| (i, g, t)))
                .collect();
            if !with_temp.is_empty() {
                out.push_str("# HELP puls_gpu_temperature_celsius GPU temperature in Celsius\n");
                out.push_str("# TYPE puls_gpu_temperature_celsius gauge\n");
                for (idx, g, t) in with_temp {
                    out.push_str(&format!(
                        "puls_gpu_temperature_celsius{{index=\"{}\",name=\"{}\"}} {}\n",
                        idx,
                        prom_escape_label(&g.name),
                        t
                    ));
                }
            }
            out.push_str("# HELP puls_gpu_power_watts GPU power draw in watts\n");
            out.push_str("# TYPE puls_gpu_power_watts gauge\n");
            for (idx, g) in awake.iter().enumerate() {
                out.push_str(&format!(
                    "puls_gpu_power_watts{{index=\"{}\",name=\"{}\"}} {:.2}\n",
                    idx,
                    prom_escape_label(&g.name),
                    g.power_usage as f64 / 1000.0
                ));
            }
        }
    }

    out.push_str("# HELP puls_process_count Number of visible processes\n");
    out.push_str("# TYPE puls_process_count gauge\n");
    out.push_str(&format!("puls_process_count {}\n", data.processes.len()));

    out.push_str("# HELP puls_self_cpu_percent PULS self CPU percentage\n");
    out.push_str("# TYPE puls_self_cpu_percent gauge\n");
    out.push_str(&format!(
        "puls_self_cpu_percent {:.2}\n",
        u.self_overhead.cpu_percent
    ));

    out.push_str("# HELP puls_self_rss_bytes PULS self RSS memory in bytes\n");
    out.push_str("# TYPE puls_self_rss_bytes gauge\n");
    out.push_str(&format!(
        "puls_self_rss_bytes {}\n",
        u.self_overhead.rss_bytes
    ));

    out.push_str("# HELP puls_active_alerts_total Number of active alerts\n");
    out.push_str("# TYPE puls_active_alerts_total gauge\n");
    out.push_str(&format!("puls_active_alerts_total {}\n", active_alerts));

    out
}

pub fn build_http_response(request_line: &str, data: &DynamicData, active_alerts: usize) -> String {
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let raw_path = parts.next().unwrap_or("");
    let path = raw_path.split('?').next().unwrap_or(raw_path);

    if method != "GET" && method != "HEAD" {
        let body = "method not allowed\n";
        return format!(
            "HTTP/1.1 405 Method Not Allowed\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            if method == "HEAD" { "" } else { body }
        );
    }

    match path {
        "/metrics" => {
            let body = render_prometheus_metrics(data, active_alerts);
            format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/plain; version=0.0.4; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                if method == "HEAD" { "" } else { &body }
            )
        }
        "/" | "/health" => {
            let body = "ok\n";
            format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                if method == "HEAD" { "" } else { body }
            )
        }
        _ => {
            let body = "not found\n";
            format!(
                "HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                if method == "HEAD" { "" } else { body }
            )
        }
    }
}

fn handle_prom_client(mut stream: TcpStream, shared: &Arc<Mutex<(DynamicData, usize)>>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    let mut reader = BufReader::new(match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    });
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).is_err() || request_line.is_empty() {
        return;
    }
    let (data, alert_count) = {
        let guard = shared.lock_safe();
        (guard.0.clone(), guard.1)
    };
    let response = build_http_response(request_line.trim(), &data, alert_count);
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

pub fn serve_prometheus(addr: &str, config: &AppConfig) -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind(addr)?;
    let mut collector = DataCollector::new(config.clone());
    let logical_cores = collector.logical_core_count();
    let mut engine = AlertEngine::new(config.alert_rules.clone(), config.safe_mode);
    let baseline = collector.collect_watch_data(GlobalUsage::default());
    let mut prev_usage = baseline.global_usage;
    thread::sleep(Duration::from_millis(150));
    let initial = collector.collect_watch_data(prev_usage.clone());
    prev_usage = initial.global_usage.clone();
    let (snap, _) = engine.evaluate(&initial, logical_cores, current_timestamp(), false);
    let shared = Arc::new(Mutex::new((initial, snap.active.len())));

    let shared_bg = shared.clone();
    let interval_ms = config.refresh_rate_ms.max(250);
    thread::Builder::new()
        .name("puls-prom-collector".to_string())
        .spawn(move || loop {
            thread::sleep(Duration::from_millis(interval_ms));
            let data = collector.collect_watch_data(prev_usage.clone());
            prev_usage = data.global_usage.clone();
            let (s, _) = engine.evaluate(&data, logical_cores, current_timestamp(), false);
            let mut guard = shared_bg.lock_safe();
            *guard = (data, s.active.len());
        })?;

    eprintln!(
        "PULS Prometheus exporter listening on http://{}/metrics",
        addr
    );
    for stream in listener.incoming().flatten() {
        handle_prom_client(stream, &shared);
    }
    Ok(())
}

fn format_signed_f64(val: f64, unit: &str) -> String {
    if val > 0.0 {
        format!("+{:.2}{}", val, unit)
    } else {
        format!("{:.2}{}", val, unit)
    }
}

fn format_signed_bytes(delta: i128) -> String {
    if delta >= 0 {
        format!("+{}", format_size(delta as u64))
    } else {
        format!("-{}", format_size(delta.unsigned_abs() as u64))
    }
}

pub fn diff_snapshots_json(json_a: &str, json_b: &str) -> Result<String, String> {
    let a = JsonValue::parse(json_a)?;
    let b = JsonValue::parse(json_b)?;

    let ts_a = a.get("timestamp").and_then(|v| v.as_u64()).unwrap_or(0);
    let ts_b = b.get("timestamp").and_then(|v| v.as_u64()).unwrap_or(0);
    let tstr_a = a
        .get("time_str")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");
    let tstr_b = b
        .get("time_str")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");
    let dt = ts_b as i128 - ts_a as i128;

    let mut out = String::with_capacity(2048);
    out.push_str("PULS Snapshot Diff\n");
    out.push_str("==================\n");
    out.push_str(&format!(
        "A: {} ({})\nB: {} ({})\nElapsed: {:+}s\n\n",
        tstr_a, ts_a, tstr_b, ts_b, dt
    ));

    let ga = a.get("global");
    let gb = b.get("global");
    let get_f = |obj: Option<&JsonValue>, k: &str| -> Option<f64> {
        obj.and_then(|o| o.get(k)).and_then(|v| v.as_f64())
    };
    let get_u = |obj: Option<&JsonValue>, k: &str| -> Option<u64> {
        obj.and_then(|o| o.get(k)).and_then(|v| v.as_u64())
    };

    out.push_str("Global Resources:\n");
    if let (Some(ca), Some(cb)) = (get_f(ga, "cpu_pct"), get_f(gb, "cpu_pct")) {
        out.push_str(&format!(
            "  CPU:        {:.2}% -> {:.2}% ({})\n",
            ca,
            cb,
            format_signed_f64(cb - ca, "%")
        ));
    }
    if let (Some(ma), Some(mb)) = (get_u(ga, "mem_used"), get_u(gb, "mem_used")) {
        let ta = get_u(ga, "mem_total").unwrap_or(1).max(1);
        let tb = get_u(gb, "mem_total").unwrap_or(1).max(1);
        out.push_str(&format!(
            "  Memory:     {} ({:.1}%) -> {} ({:.1}%) ({})\n",
            format_size(ma),
            ma as f64 / ta as f64 * 100.0,
            format_size(mb),
            mb as f64 / tb as f64 * 100.0,
            format_signed_bytes(mb as i128 - ma as i128)
        ));
    }
    if let (Some(sa), Some(sb)) = (get_u(ga, "swap_used"), get_u(gb, "swap_used")) {
        out.push_str(&format!(
            "  Swap:       {} -> {} ({})\n",
            format_size(sa),
            format_size(sb),
            format_signed_bytes(sb as i128 - sa as i128)
        ));
    }
    if let (Some(la), Some(lb)) = (
        ga.and_then(|o| o.get("load_avg"))
            .and_then(|v| v.as_array()),
        gb.and_then(|o| o.get("load_avg"))
            .and_then(|v| v.as_array()),
    ) {
        if la.len() >= 3 && lb.len() >= 3 {
            let l1a = la[0].as_f64().unwrap_or(0.0);
            let l1b = lb[0].as_f64().unwrap_or(0.0);
            out.push_str(&format!(
                "  Load (1m):  {:.2} -> {:.2} ({})\n",
                l1a,
                l1b,
                format_signed_f64(l1b - l1a, "")
            ));
        }
    }
    if let (Some(ta), Some(tb)) = (get_f(ga, "cpu_temp"), get_f(gb, "cpu_temp")) {
        out.push_str(&format!(
            "  CPU Temp:   {:.1}C -> {:.1}C ({})\n",
            ta,
            tb,
            format_signed_f64(tb - ta, "C")
        ));
    }
    if let (Some(ua), Some(ub)) = (get_u(ga, "gpu_util"), get_u(gb, "gpu_util")) {
        out.push_str(&format!(
            "  GPU Util:   {}% -> {}% ({:+}%)\n",
            ua,
            ub,
            ub as i128 - ua as i128
        ));
    }
    for (label, key) in [
        ("PSI CPU", "psi_cpu_10s"),
        ("PSI Mem", "psi_mem_10s"),
        ("PSI I/O", "psi_io_10s"),
    ] {
        if let (Some(pa), Some(pb)) = (get_f(ga, key), get_f(gb, key)) {
            if pa != 0.0 || pb != 0.0 {
                out.push_str(&format!(
                    "  {:<10}  {:.2}% -> {:.2}% ({})\n",
                    format!("{}:", label),
                    pa,
                    pb,
                    format_signed_f64(pb - pa, "%")
                ));
            }
        }
    }
    for (label, key) in [
        ("Net Down", "net_down"),
        ("Net Up", "net_up"),
        ("Disk Read", "disk_read"),
        ("Disk Write", "disk_write"),
    ] {
        if let (Some(va), Some(vb)) = (get_u(ga, key), get_u(gb, key)) {
            if va != 0 || vb != 0 {
                out.push_str(&format!(
                    "  {:<10}  {}/s -> {}/s ({}/s)\n",
                    format!("{}:", label),
                    format_size(va),
                    format_size(vb),
                    format_signed_bytes(vb as i128 - va as i128)
                ));
            }
        }
    }

    let mut disks_a: HashMap<String, (u64, u64)> = HashMap::new();
    let mut disks_b: HashMap<String, (u64, u64)> = HashMap::new();
    if let Some(arr) = a.get("disks").and_then(|v| v.as_array()) {
        for d in arr {
            if let Some(m) = d.get("mount").and_then(|v| v.as_str()) {
                disks_a.insert(
                    m.to_string(),
                    (
                        d.get("used").and_then(|v| v.as_u64()).unwrap_or(0),
                        d.get("total").and_then(|v| v.as_u64()).unwrap_or(0),
                    ),
                );
            }
        }
    }
    if let Some(arr) = b.get("disks").and_then(|v| v.as_array()) {
        for d in arr {
            if let Some(m) = d.get("mount").and_then(|v| v.as_str()) {
                disks_b.insert(
                    m.to_string(),
                    (
                        d.get("used").and_then(|v| v.as_u64()).unwrap_or(0),
                        d.get("total").and_then(|v| v.as_u64()).unwrap_or(0),
                    ),
                );
            }
        }
    }
    let mut all_mounts: Vec<String> = disks_a
        .keys()
        .chain(disks_b.keys())
        .cloned()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    all_mounts.sort();
    let mut disk_lines = Vec::new();
    for m in all_mounts {
        match (disks_a.get(&m), disks_b.get(&m)) {
            (Some(&(ua, _)), Some(&(ub, _))) if ua != ub => {
                disk_lines.push(format!(
                    "  {}: {} -> {} ({})",
                    m,
                    format_size(ua),
                    format_size(ub),
                    format_signed_bytes(ub as i128 - ua as i128)
                ));
            }
            (None, Some(&(ub, _))) => {
                disk_lines.push(format!("  {} [added]: {}", m, format_size(ub)));
            }
            (Some(&(ua, _)), None) => {
                disk_lines.push(format!("  {} [removed]: {}", m, format_size(ua)));
            }
            _ => {}
        }
    }
    if !disk_lines.is_empty() {
        out.push_str("\nDisk Changes:\n");
        for l in disk_lines {
            out.push_str(&l);
            out.push('\n');
        }
    }

    let collect_procs = |val: &JsonValue| -> HashMap<String, (String, f64, u64)> {
        let mut map = HashMap::new();
        if let Some(arr) = val.get("top_processes").and_then(|v| v.as_array()) {
            for p in arr {
                let pid = p.get("pid").and_then(|v| v.as_str()).unwrap_or("");
                let name = p.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let cpu = p.get("cpu").and_then(|v| v.as_f64()).unwrap_or(0.0);
                let mem = p.get("mem").and_then(|v| v.as_u64()).unwrap_or(0);
                if !pid.is_empty() {
                    map.insert(pid.to_string(), (name.to_string(), cpu, mem));
                }
            }
        }
        map
    };
    let pa = collect_procs(&a);
    let pb = collect_procs(&b);
    let mut movers: Vec<(f64, String)> = Vec::new();
    for (pid, (name, cb, mb)) in &pb {
        if let Some((_, ca, ma)) = pa.get(pid) {
            let dc = cb - ca;
            let dm = *mb as i128 - *ma as i128;
            if dc.abs() >= 0.05 || dm != 0 {
                movers.push((
                    dc.abs(),
                    format!(
                        "  {} (PID {}): CPU {:.2}% -> {:.2}% ({}) | Mem {}",
                        name,
                        pid,
                        ca,
                        cb,
                        format_signed_f64(dc, "%"),
                        format_signed_bytes(dm)
                    ),
                ));
            }
        } else {
            movers.push((
                *cb + 1000.0,
                format!(
                    "  [NEW] {} (PID {}): CPU {:.2}% | Mem {}",
                    name,
                    pid,
                    cb,
                    format_size(*mb)
                ),
            ));
        }
    }
    for (pid, (name, ca, ma)) in &pa {
        if !pb.contains_key(pid) {
            movers.push((
                *ca + 500.0,
                format!(
                    "  [EXIT] {} (PID {}): was CPU {:.2}% | Mem {}",
                    name,
                    pid,
                    ca,
                    format_size(*ma)
                ),
            ));
        }
    }
    movers.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap_or(std::cmp::Ordering::Equal));
    if !movers.is_empty() {
        out.push_str("\nTop Process Changes:\n");
        for (_, line) in movers.into_iter().take(15) {
            out.push_str(&line);
            out.push('\n');
        }
    }

    Ok(out)
}

struct HealthFinding {
    severity: AlertSeverity,
    title: String,
    detail: String,
    fix: String,
}

pub fn render_health_report_markdown(
    system_info: &[(String, String)],
    data: &DynamicData,
    alerts: &AlertSnapshot,
    rules: &AlertRules,
    logical_cores: usize,
    failed_services: &[String],
) -> String {
    let ts_str = format_timestamp(current_timestamp() as i64, "%Y-%m-%d %H:%M:%S");
    let u = &data.global_usage;
    let cores = logical_cores.max(1) as f64;
    let mem_pct = if u.mem_total > 0 {
        u.mem_used as f64 / u.mem_total as f64 * 100.0
    } else {
        0.0
    };
    let swap_pct = if u.swap_total > 0 {
        u.swap_used as f64 / u.swap_total as f64 * 100.0
    } else {
        0.0
    };

    let mut findings: Vec<HealthFinding> = Vec::new();
    let mut score: i32 = 100;

    let load_per_core = u.load_average.0 / cores;
    if u.cpu >= rules.cpu_pct || load_per_core >= rules.load_per_core as f64 {
        let sev = if u.cpu >= 98.0 || load_per_core >= rules.load_per_core as f64 * 1.5 {
            score -= 20;
            AlertSeverity::Critical
        } else {
            score -= 10;
            AlertSeverity::Warning
        };
        findings.push(HealthFinding {
            severity: sev,
            title: "High CPU Saturation".to_string(),
            detail: format!(
                "CPU at {:.1}%, load average {:.2} ({:.2}/core across {} logical cores).",
                u.cpu, u.load_average.0, load_per_core, logical_cores
            ),
            fix: "Inspect top CPU consumers in PULS Tab 2 or run `pidstat 1 5`; consider renicing or scaling busy workers.".to_string(),
        });
    }

    if mem_pct >= rules.mem_pct as f64 || mem_pct >= 85.0 {
        let sev = if mem_pct >= 95.0 {
            score -= 25;
            AlertSeverity::Critical
        } else {
            score -= 12;
            AlertSeverity::Warning
        };
        findings.push(HealthFinding {
            severity: sev,
            title: "Elevated Memory Pressure".to_string(),
            detail: format!(
                "Memory usage {:.1}% ({} / {}), swap {:.1}% ({} / {}).",
                mem_pct,
                format_size(u.mem_used),
                format_size(u.mem_total),
                swap_pct,
                format_size(u.swap_used),
                format_size(u.swap_total)
            ),
            fix: "Check top RSS processes (`ps aux --sort=-rss | head`), verify leak suspects, or add swap/zram.".to_string(),
        });
    }

    let mut seen_mounts = HashSet::new();
    for d in &data.disks {
        if d.total == 0 || !seen_mounts.insert(d.name.as_str()) {
            continue;
        }
        let pct = d.used as f64 / d.total as f64 * 100.0;
        if pct >= 85.0 || pct >= rules.disk_pct as f64 {
            let sev = if pct >= 95.0 {
                score -= 25;
                AlertSeverity::Critical
            } else {
                score -= 10;
                AlertSeverity::Warning
            };
            findings.push(HealthFinding {
                severity: sev,
                title: format!("Storage Pressure on {}", d.name),
                detail: format!(
                    "{} ({}) is {:.1}% full ({} free of {}).",
                    d.name,
                    d.device,
                    pct,
                    format_size(d.free),
                    format_size(d.total)
                ),
                fix: format!(
                    "Find large directories with `du -xh --max-depth=2 {} | sort -hr | head` and prune old logs/caches (`journalctl --vacuum-time=7d`).",
                    d.name
                ),
            });
        }
    }

    if let Some(temp) = data.temperatures.cpu_temp {
        if temp >= rules.temp_c || temp >= 80.0 {
            score -= 10;
            findings.push(HealthFinding {
                severity: if temp >= rules.temp_c + 10.0 {
                    AlertSeverity::Critical
                } else {
                    AlertSeverity::Warning
                },
                title: "High CPU Temperature".to_string(),
                detail: format!("CPU package temperature is {:.1}°C.", temp),
                fix: "Check cooling fans/vents, inspect power profile (`powerprofilesctl` / governor), and reduce sustained load.".to_string(),
            });
        }
    }

    if data.pressure.available {
        if data.pressure.memory.full_avg10 >= rules.psi_mem {
            score -= 10;
            findings.push(HealthFinding {
                severity: AlertSeverity::Warning,
                title: "Kernel Memory PSI Stall".to_string(),
                detail: format!(
                    "Memory full stall avg10={:.2}%, some avg10={:.2}%.",
                    data.pressure.memory.full_avg10, data.pressure.memory.some_avg10
                ),
                fix: "Reduce concurrent memory allocations or inspect cgroup limits under `/sys/fs/cgroup`.".to_string(),
            });
        }
        if data.pressure.io.some_avg10 >= rules.psi_io {
            score -= 8;
            findings.push(HealthFinding {
                severity: AlertSeverity::Warning,
                title: "Storage I/O PSI Stall".to_string(),
                detail: format!("I/O some stall avg10={:.2}%.", data.pressure.io.some_avg10),
                fix: "Check disk await/busy% in Tab 5 and identify heavy writers with `iotop -o`."
                    .to_string(),
            });
        }
    }

    if !alerts.oom_kills.is_empty() {
        score -= 20;
        let latest = &alerts.oom_kills[0];
        findings.push(HealthFinding {
            severity: AlertSeverity::Critical,
            title: "Recent OOM-Kill Events".to_string(),
            detail: format!(
                "{} OOM-kill event(s) detected; latest killed `{}`.",
                alerts.oom_kills.len(),
                latest.process
            ),
            fix: "Review kernel logs via `journalctl -k -g 'Out of memory'`, raise memory limits, or fix the leaking service.".to_string(),
        });
    }

    if !alerts.leak_suspects.is_empty() {
        score -= 10;
        let top = &alerts.leak_suspects[0];
        findings.push(HealthFinding {
            severity: AlertSeverity::Warning,
            title: "Potential Memory Leak".to_string(),
            detail: format!(
                "{} leak suspect(s); top: `{}` (PID {}) growing +{}/min.",
                alerts.leak_suspects.len(),
                top.name,
                top.pid,
                format_size(top.growth_bytes_per_min)
            ),
            fix: "Monitor RSS trend in PULS Process Inspector and consider capturing heap profiles or restarting the service.".to_string(),
        });
    }

    if !failed_services.is_empty() {
        score -= 10;
        findings.push(HealthFinding {
            severity: AlertSeverity::Warning,
            title: "Failed systemd Services".to_string(),
            detail: format!(
                "{} failed unit(s): {}.",
                failed_services.len(),
                failed_services.join(", ")
            ),
            fix: format!(
                "Inspect failures with `systemctl status {}` and `journalctl -u {} -n 50`.",
                failed_services[0], failed_services[0]
            ),
        });
    }

    if data.reboot_required {
        score -= 5;
        findings.push(HealthFinding {
            severity: AlertSeverity::Info,
            title: "System Reboot Required".to_string(),
            detail:
                "Pending kernel/system updates require a reboot (`/run/reboot-required` exists)."
                    .to_string(),
            fix: "Schedule a maintenance window and run `sudo systemctl reboot`.".to_string(),
        });
    }

    let score = score.clamp(0, 100);
    let status = if score >= 90
        && !findings
            .iter()
            .any(|f| f.severity == AlertSeverity::Critical)
    {
        "HEALTHY"
    } else if score >= 60
        && !findings
            .iter()
            .any(|f| f.severity == AlertSeverity::Critical)
    {
        "DEGRADED"
    } else {
        "CRITICAL"
    };

    let mut md = format!(
        "# PULS System Health Report ({})\n\n## Executive Summary\n- **Health Score**: {}/100 ({})\n- **CPU**: {:.1}% | **Load**: {:.2}, {:.2}, {:.2} ({} cores)\n- **Memory**: {:.1}% ({} / {})\n- **Active Alerts**: {}\n\n",
        ts_str,
        score,
        status,
        u.cpu,
        u.load_average.0,
        u.load_average.1,
        u.load_average.2,
        logical_cores,
        mem_pct,
        format_size(u.mem_used),
        format_size(u.mem_total),
        alerts.active.len()
    );

    md.push_str("## Host Details\n");
    for (k, v) in system_info {
        md.push_str(&format!("- **{}**: {}\n", k, v));
    }

    md.push_str("\n## Findings & Suggested Fixes\n");
    if findings.is_empty() {
        md.push_str("- **OK**: All monitored thresholds and diagnostics are nominal.\n");
    } else {
        for f in &findings {
            md.push_str(&format!(
                "- **[{}] {}**: {}\n  - *Suggested fix*: {}\n",
                f.severity.as_str(),
                f.title,
                f.detail,
                f.fix
            ));
        }
    }

    md.push_str("\n## Top Resource Consumers\n| PID | Name | User | CPU% | Memory |\n| :--- | :--- | :--- | ---: | ---: |\n");
    for p in data.processes.iter().take(10) {
        md.push_str(&format!(
            "| {} | {} | {} | {:.2}% | {} |\n",
            p.pid,
            p.name,
            p.user,
            p.cpu,
            format_size(p.mem)
        ));
    }

    if !data.disks.is_empty() {
        md.push_str("\n## Storage\n| Mount | Device | FS | Used | Total | Used% |\n| :--- | :--- | :--- | ---: | ---: | ---: |\n");
        let mut seen = HashSet::new();
        for d in &data.disks {
            if !seen.insert(d.name.as_str()) {
                continue;
            }
            let pct = if d.total > 0 {
                d.used as f64 / d.total as f64 * 100.0
            } else {
                0.0
            };
            md.push_str(&format!(
                "| {} | {} | {} | {} | {} | {:.1}% |\n",
                d.name,
                d.device,
                d.fs,
                format_size(d.used),
                format_size(d.total),
                pct
            ));
        }
    }

    if let Ok(ref gpus) = data.gpus {
        if !gpus.is_empty() {
            md.push_str("\n## GPUs\n| Name | Brand | Util | Temp | Memory | Power | Driver |\n| :--- | :--- | ---: | ---: | ---: | ---: | :--- |\n");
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

    md
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshot::render_snapshot_json;
    use crate::types::{DetailedDiskInfo, GpuInfo, ProcessInfo, SystemTemperatures};

    #[test]
    fn test_prometheus_exposition_and_http_responses() {
        let data = DynamicData {
            global_usage: GlobalUsage {
                cpu: 42.5,
                mem_used: 4 * 1024 * 1024 * 1024,
                mem_total: 8 * 1024 * 1024 * 1024,
                load_average: (1.25, 1.0, 0.75),
                uptime: 3600,
                ..Default::default()
            },
            temperatures: SystemTemperatures {
                cpu_temp: Some(55.5),
            },
            disks: vec![DetailedDiskInfo {
                name: "/".to_string(),
                device: "/dev/sda1".to_string(),
                used: 50,
                total: 100,
                busy_pct: 12.3,
                ..Default::default()
            }],
            gpus: Ok(vec![GpuInfo {
                name: "Test \"GPU\"".to_string(),
                brand: "NVIDIA".to_string(),
                utilization: 33,
                temperature: Some(61),
                power_usage: 45_000,
                ..Default::default()
            }]),
            ..Default::default()
        };

        let metrics_resp = build_http_response("GET /metrics HTTP/1.1", &data, 2);
        assert!(metrics_resp.starts_with("HTTP/1.1 200 OK"));
        assert!(metrics_resp.contains("puls_cpu_usage_percent 42.50"));
        assert!(metrics_resp.contains("puls_active_alerts_total 2"));
        assert!(metrics_resp.contains("Test \\\"GPU\\\""));
        assert!(metrics_resp.contains("puls_gpu_power_watts"));

        let health = build_http_response("GET /health HTTP/1.1", &data, 0);
        assert!(health.starts_with("HTTP/1.1 200 OK"));
        assert!(health.ends_with("\r\n\r\nok\n"));

        let missing = build_http_response("GET /unknown HTTP/1.1", &data, 0);
        assert!(missing.starts_with("HTTP/1.1 404 Not Found"));
    }

    #[test]
    fn test_diff_snapshots_json() {
        let mut d1 = DynamicData {
            global_usage: GlobalUsage {
                cpu: 10.0,
                mem_used: 1024 * 1024,
                mem_total: 4 * 1024 * 1024,
                ..Default::default()
            },
            disks: vec![DetailedDiskInfo {
                name: "/".to_string(),
                used: 1000,
                total: 5000,
                ..Default::default()
            }],
            processes: vec![ProcessInfo {
                pid: "10".to_string(),
                name: "old_proc".to_string(),
                cpu: 5.0,
                mem: 500,
                disk_read: 0,
                disk_write: 0,
                user: "root".to_string(),
                status: "Running".to_string(),
                parent_pid: None,
                tree_prefix: String::new(),
                nice: 0,
                cgroup_unit: None,
            }],
            ..Default::default()
        };
        let j1 = render_snapshot_json(&[("Hostname".to_string(), "host1".to_string())], &d1);
        d1.global_usage.cpu = 40.0;
        d1.global_usage.mem_used = 2 * 1024 * 1024;
        d1.disks[0].used = 3000;
        d1.processes = vec![ProcessInfo {
            pid: "20".to_string(),
            name: "new_proc".to_string(),
            cpu: 25.0,
            mem: 900,
            disk_read: 0,
            disk_write: 0,
            user: "root".to_string(),
            status: "Running".to_string(),
            parent_pid: None,
            tree_prefix: String::new(),
            nice: 0,
            cgroup_unit: None,
        }];
        let j2 = render_snapshot_json(&[("Hostname".to_string(), "host1".to_string())], &d1);
        let diff = diff_snapshots_json(&j1, &j2).unwrap();
        assert!(diff.contains("10.00% -> 40.00% (+30.00%)"));
        assert!(diff.contains("[NEW] new_proc"));
        assert!(diff.contains("[EXIT] old_proc"));
        assert!(diff.contains("/: "));
    }

    #[test]
    fn test_render_health_report_markdown_healthy_and_degraded() {
        let rules = AlertRules::default();
        let sys = vec![("Hostname".to_string(), "box".to_string())];
        let nominal = render_health_report_markdown(
            &sys,
            &DynamicData::default(),
            &AlertSnapshot::default(),
            &rules,
            4,
            &[],
        );
        assert!(nominal.contains("100/100 (HEALTHY)"));
        assert!(nominal.contains("nominal"));

        let degraded_data = DynamicData {
            global_usage: GlobalUsage {
                cpu: 99.0,
                mem_used: 960,
                mem_total: 1000,
                load_average: (16.0, 12.0, 8.0),
                ..Default::default()
            },
            disks: vec![DetailedDiskInfo {
                name: "/".to_string(),
                device: "/dev/nvme0n1p1".to_string(),
                used: 97,
                total: 100,
                free: 3,
                ..Default::default()
            }],
            reboot_required: true,
            ..Default::default()
        };
        let mut snap = AlertSnapshot::default();
        snap.oom_kills.push(crate::alerts::OomKillEvent {
            timestamp: "12:00:00".to_string(),
            pid: Some(42),
            process: "java".to_string(),
            raw: "Killed process 42 (java)".to_string(),
        });
        let degraded = render_health_report_markdown(
            &sys,
            &degraded_data,
            &snap,
            &rules,
            4,
            &["nginx".to_string()],
        );
        assert!(degraded.contains("CRITICAL"));
        assert!(degraded.contains("High CPU Saturation"));
        assert!(degraded.contains("Elevated Memory Pressure"));
        assert!(degraded.contains("Storage Pressure on /"));
        assert!(degraded.contains("Recent OOM-Kill Events"));
        assert!(degraded.contains("Failed systemd Services"));
        assert!(degraded.contains("System Reboot Required"));
    }
}
