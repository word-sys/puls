use super::*;
use crate::utils::LockExt;

fn active_subtab_for(state: &AppState) -> usize {
    match state.active_tab {
        4 => state.disks_subtab,
        5 => state.network_subtab,
        7 => state.system_subtab,
        8 => state.services_subtab,
        11 => state.containers_subtab,
        12 => state.sensors_subtab,
        _ => 0,
    }
}

pub(crate) fn check_and_load_lazy_data(state: &mut AppState) {
    let needs_load = (state.active_tab == 7 && !state.user_sessions_loaded)
        || ((state.active_tab == 8
            || (state.active_tab == 0 && !state.pinned_services.is_empty()))
            && !state.services_loaded)
        || (state.active_tab == 9 && !state.logs_loaded)
        || (state.active_tab == 10 && !state.config_loaded);

    if !needs_load {
        return;
    }

    let sys_mgr = system_service::SystemManager::new();

    if state.active_tab == 7 && !state.user_sessions_loaded {
        state.user_sessions = sys_mgr.get_logged_in_users();
        state.user_sessions_loaded = true;
    }

    if (state.active_tab == 8 || (state.active_tab == 0 && !state.pinned_services.is_empty()))
        && !state.services_loaded
    {
        let svc_mgr = system_service::SystemManager::with_user_scope(state.user_services_mode);
        state.services = svc_mgr.get_services();
        state
            .services_table_state
            .select(if state.services.is_empty() {
                None
            } else {
                Some(0)
            });
        state.timers = svc_mgr.get_systemd_timers();
        state.timers_table_state.select(if state.timers.is_empty() {
            None
        } else {
            Some(0)
        });
        state.boot_blame = svc_mgr.get_boot_blame();
        state
            .boot_blame_table_state
            .select(if state.boot_blame.is_empty() {
                None
            } else {
                Some(0)
            });
        state.services_loaded = true;
        state.timers_loaded = true;
        if state.active_tab == 8 {
            state.cron_entries = crate::monitors::deep_system::collect_cron_entries();
            state
                .cron_table_state
                .select(if state.cron_entries.is_empty() {
                    None
                } else {
                    Some(0)
                });
        }
    }

    if state.active_tab == 9 && !state.logs_loaded {
        state.boots = sys_mgr.get_boots();
        if !state.boots.is_empty() {
            state.current_boot_idx = 0;
        }
        state.boots_loaded = true;

        let boot_id = state
            .boots
            .get(state.current_boot_idx)
            .map(|b| b.id.as_str());
        state.logs = sys_mgr.get_logs(1000, None, boot_id);
        if !state.logs.is_empty() {
            state.logs_table_state.select(Some(0));
        }
        state.logs_loaded = true;
    }

    if state.active_tab == 10 && !state.config_loaded {
        state.config_items = sys_mgr.get_grub_config();
        if !state.config_items.is_empty() {
            state.config_table_state.select(Some(0));
        }
        state.sysctl_items = sys_mgr.get_sysctl_config();
        if !state.sysctl_items.is_empty() {
            state.sysctl_table_state.select(Some(0));
        }
        state.config_loaded = true;
    }
}

pub(crate) fn ui_loop(
    terminal: &mut Terminal<io::Stdout>,
    app_state: Arc<Mutex<AppState>>,
    data_collector: SharedDataCollector,
    config: &AppConfig,
    stop_signal: &Arc<(Mutex<(bool, bool)>, Condvar)>,
) -> io::Result<()> {
    let active_ui_ms = config.ui_refresh_rate_ms();
    let mut last_input = Instant::now();
    let mut last_replay_advance = Instant::now();
    let mut focused = true;
    let mut last_rendered_gen: u64 = u64::MAX;
    let mut needs_redraw = true;
    let (mut current_lang, mut last_active_tab, mut last_active_subtab) = {
        let s = app_state.lock_safe();
        (s.language, s.active_tab, active_subtab_for(&s))
    };
    let mut translator = crate::language::Translator::new(current_lang);

    loop {
        let idle_ms = last_input.elapsed().as_millis() as u64;
        let frame_duration = Duration::from_millis(crate::config::compute_adaptive_ui_interval_ms(
            idle_ms,
            focused,
            active_ui_ms,
        ));
        let timeout = if needs_redraw {
            Duration::ZERO
        } else {
            frame_duration
        };

        if event::poll(timeout)? {
            while event::poll(Duration::from_millis(0))? {
                match event::read()? {
                    Event::Key(key) => {
                        let should_quit =
                            handle_key_event(key, &app_state, &data_collector, config)?;
                        if should_quit {
                            return Ok(());
                        }
                        last_input = Instant::now();
                        needs_redraw = true;
                    }
                    Event::Mouse(mouse) => {
                        handle_mouse_event(mouse, &app_state, config)?;
                        last_input = Instant::now();
                        needs_redraw = true;
                    }
                    Event::Resize(_, _) => {
                        last_input = Instant::now();
                        needs_redraw = true;
                    }
                    Event::FocusLost => {
                        focused = false;
                        app_state.lock_safe().terminal_focused = false;
                    }
                    Event::FocusGained => {
                        focused = true;
                        last_input = Instant::now();
                        needs_redraw = true;
                        app_state.lock_safe().terminal_focused = true;
                        let (lock, cvar) = &**stop_signal;
                        if let Ok(mut flags) = lock.lock() {
                            flags.1 = true;
                            cvar.notify_all();
                        }
                    }
                }
            }
        }

        {
            let mut state = app_state.lock_safe();
            if !state.replay_frames.is_empty() && state.replay_playing {
                let speed = if state.replay_speed <= 0.0 {
                    1.0
                } else {
                    state.replay_speed
                };
                let step_ms = (1000.0 / speed.max(0.25)) as u64;
                if last_replay_advance.elapsed() >= Duration::from_millis(step_ms) {
                    last_replay_advance = Instant::now();
                    if state.replay_idx + 1 < state.replay_frames.len() {
                        state.replay_idx += 1;
                    } else {
                        state.replay_playing = false;
                    }
                    let frames = state.replay_frames.clone();
                    let idx = state.replay_idx;
                    snapshot::apply_replay_frame(&mut state, &frames, idx);
                    needs_redraw = true;
                }
            }
        }

        let current_gen = app_state.lock_safe().data_generation;
        if needs_redraw || current_gen != last_rendered_gen {
            let mut wake_collector = false;
            {
                let mut state = app_state.lock_safe();
                let cur_subtab = active_subtab_for(&state);
                if state.active_tab != last_active_tab || cur_subtab != last_active_subtab {
                    last_active_tab = state.active_tab;
                    last_active_subtab = cur_subtab;
                    wake_collector = true;
                }
                check_and_load_lazy_data(&mut state);
                if state.language != current_lang {
                    current_lang = state.language;
                    translator = crate::language::Translator::new(current_lang);
                }
                terminal.draw(|f| render_ui(f, &mut state, config.safe_mode, &translator))?;
                last_rendered_gen = state.data_generation;
            }
            if wake_collector {
                let (lock, cvar) = &**stop_signal;
                if let Ok(mut flags) = lock.lock() {
                    flags.1 = true;
                    cvar.notify_all();
                }
            }
            needs_redraw = false;
        }
    }
}

pub(crate) fn wait_or_stop(
    stop_signal: &(Mutex<(bool, bool)>, Condvar),
    duration: Duration,
) -> bool {
    let (lock, cvar) = stop_signal;
    let mut guard = lock.lock_safe();
    if guard.0 {
        return true;
    }
    if guard.1 {
        guard.1 = false;
        return false;
    }
    let (mut guard, _) = cvar
        .wait_timeout(guard, duration)
        .unwrap_or_else(|e| e.into_inner());
    if guard.0 {
        return true;
    }
    guard.1 = false;
    false
}

pub(crate) fn run_headless_snapshot(
    config: &AppConfig,
    target: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut collector = DataCollector::new(config.clone());
    let system_info = collector.get_system_info();
    let first = collector.collect_data(
        None,
        false,
        "",
        &ProcessSortBy::Cpu,
        false,
        false,
        types::GlobalUsage::default(),
        0,
        0,
    );
    thread::sleep(Duration::from_millis(120));
    let second = collector.collect_data(
        None,
        false,
        "",
        &ProcessSortBy::Cpu,
        false,
        false,
        first.global_usage,
        0,
        0,
    );

    let output = if target.ends_with(".md") {
        snapshot::render_snapshot_markdown(&system_info, &second)
    } else {
        snapshot::render_snapshot_json(&system_info, &second)
    };

    if target.is_empty() {
        print!("{}", output);
    } else {
        std::fs::write(target, output)?;
        println!("Snapshot written to {}", target);
    }
    Ok(())
}

pub(crate) fn run_headless_json_stream(
    config: &AppConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::io::Write;
    let mut collector = DataCollector::new(config.clone());
    let baseline = collector.collect_watch_data(types::GlobalUsage::default());
    let mut prev_usage = baseline.global_usage;
    thread::sleep(Duration::from_millis(150));

    let mut emitted = 0usize;
    let limit = config.stream_count;
    let stdout = io::stdout();
    loop {
        if limit > 0 && emitted >= limit {
            break;
        }
        let data = collector.collect_watch_data(prev_usage.clone());
        prev_usage = data.global_usage.clone();
        let line = snapshot::FlightFrame::from_dynamic_data(&data).to_jsonl_line();
        let mut handle = stdout.lock();
        if let Err(e) = writeln!(handle, "{}", line).and_then(|_| handle.flush()) {
            if e.kind() == io::ErrorKind::BrokenPipe {
                return Ok(());
            }
            return Err(e.into());
        }
        drop(handle);
        emitted += 1;
        if limit == 0 || emitted < limit {
            thread::sleep(Duration::from_millis(config.refresh_rate_ms.max(100)));
        }
    }
    Ok(())
}

pub(crate) fn run_headless_diff(
    path_a: &str,
    path_b: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let json_a = std::fs::read_to_string(path_a)?;
    let json_b = std::fs::read_to_string(path_b)?;
    let report =
        crate::observability::diff_snapshots_json(&json_a, &json_b).map_err(AppError::Config)?;
    print!("{}", report);
    Ok(())
}

pub(crate) fn run_headless_report(
    config: &AppConfig,
    target: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut collector = DataCollector::new(config.clone());
    let system_info = collector.get_system_info();
    let logical_cores = collector.logical_core_count();
    let baseline = collector.collect_watch_data(types::GlobalUsage::default());
    thread::sleep(Duration::from_millis(150));
    let data = collector.collect_watch_data(baseline.global_usage);
    let mut engine = crate::alerts::AlertEngine::new(config.alert_rules.clone(), config.safe_mode);
    let (alert_snap, _) = engine.evaluate(
        &data,
        logical_cores,
        crate::utils::current_timestamp(),
        false,
    );
    let failed_services: Vec<String> = system_service::SystemManager::new()
        .get_services()
        .into_iter()
        .filter(|s| s.status == "Failed")
        .map(|s| s.name)
        .collect();
    let report = crate::observability::render_health_report_markdown(
        &system_info,
        &data,
        &alert_snap,
        &config.alert_rules,
        logical_cores,
        &failed_services,
    );
    if target.is_empty() {
        print!("{}", report);
    } else {
        std::fs::write(target, report)?;
        println!("Health report written to {}", target);
    }
    Ok(())
}

pub(crate) fn run_headless_replay_csv(
    replay_path: &str,
    out_csv: &str,
    from_ts: Option<u64>,
    to_ts: Option<u64>,
) -> Result<(), Box<dyn std::error::Error>> {
    let frames = snapshot::load_flight_recording(std::path::Path::new(replay_path))
        .map_err(AppError::Config)?;
    let filtered = snapshot::filter_frames_by_time_range(&frames, from_ts, to_ts);
    let csv = snapshot::export_replay_csv(&filtered, 0, filtered.len().saturating_sub(1));
    if out_csv == "-" {
        print!("{}", csv);
    } else {
        std::fs::write(out_csv, csv)?;
        println!("Replay CSV written to {}", out_csv);
    }
    Ok(())
}

pub(crate) fn run_headless_watch(config: &AppConfig) -> Result<i32, Box<dyn std::error::Error>> {
    let mut collector = DataCollector::new(config.clone());
    let logical_cores = collector.logical_core_count();
    let mut engine = crate::alerts::AlertEngine::new(config.alert_rules.clone(), config.safe_mode);
    let baseline = collector.collect_watch_data(types::GlobalUsage::default());
    let mut prev_usage = baseline.global_usage;
    thread::sleep(Duration::from_millis(150));

    let mut any_alert = false;
    let mut cycle = 0usize;
    let max_cycles = config.watch_count;
    loop {
        if max_cycles > 0 && cycle >= max_cycles {
            break;
        }
        let data = collector.collect_watch_data(prev_usage.clone());
        prev_usage = data.global_usage.clone();
        let now_secs = crate::utils::current_timestamp();
        let (_snap, fired) = engine.evaluate(&data, logical_cores, now_secs, true);
        for ev in &fired {
            if matches!(
                ev.severity,
                crate::alerts::AlertSeverity::Warning | crate::alerts::AlertSeverity::Critical
            ) {
                any_alert = true;
            }
            if config.watch_json {
                println!("{}", crate::alerts::format_alert_json(ev));
            } else {
                println!(
                    "[{}] [{}] [{}] {}",
                    ev.time_str,
                    ev.severity.as_str(),
                    ev.kind,
                    ev.message
                );
            }
        }
        cycle += 1;
        if max_cycles == 0 || cycle < max_cycles {
            thread::sleep(Duration::from_millis(config.refresh_rate_ms.max(100)));
        }
    }

    if !any_alert && !config.watch_json {
        println!("OK: No alert rules triggered");
    }
    Ok(if any_alert { 2 } else { 0 })
}

pub(crate) fn data_collection_loop(
    app_state: Arc<Mutex<AppState>>,
    data_collector: SharedDataCollector,
    config: AppConfig,
    stop_signal: Arc<(Mutex<(bool, bool)>, Condvar)>,
) {
    let mut prev_global_usage = types::GlobalUsage::default();
    let mut last_record: Option<Instant> = None;
    let logical_cores = data_collector.lock_safe().logical_core_count();
    let mut alert_engine =
        crate::alerts::AlertEngine::new(config.alert_rules.clone(), config.safe_mode);

    loop {
        if stop_signal.0.lock_safe().0 {
            break;
        }

        let is_paused = {
            let state = app_state.lock_safe();
            state.paused
        };

        if is_paused {
            if wait_or_stop(&stop_signal, Duration::from_millis(100)) {
                break;
            }
            continue;
        }

        let collection_start = Instant::now();

        let (
            selected_pid,
            show_system_processes,
            filter_text,
            sort_by,
            sort_ascending,
            active_tab,
            active_subtab,
            tree_mode,
            current_refresh_ms,
            terminal_focused,
        ) = {
            let state = app_state.lock_safe();
            (
                state.selected_pid,
                state.show_system_processes,
                state.filter_text.clone(),
                state.sort_by.clone(),
                state.sort_ascending,
                state.active_tab,
                active_subtab_for(&state),
                state.process_tree_mode,
                state.refresh_rate_ms,
                state.terminal_focused,
            )
        };

        let new_data = {
            let mut collector = data_collector.lock_safe();
            collector.collect_data(
                selected_pid,
                show_system_processes,
                &filter_text,
                &sort_by,
                sort_ascending,
                tree_mode,
                prev_global_usage.clone(),
                active_tab,
                active_subtab,
            )
        };

        prev_global_usage = new_data.global_usage.clone();

        if let Some(ref rec_path) = config.record_path {
            let due = config.record_interval_ms == 0
                || last_record.is_none_or(|t| {
                    t.elapsed() >= Duration::from_millis(config.record_interval_ms)
                });
            if due {
                last_record = Some(Instant::now());
                if let Err(e) = snapshot::append_flight_frame_rotated(
                    std::path::Path::new(rec_path),
                    &new_data,
                    config.record_max_bytes,
                    config.record_rotations,
                ) {
                    crate::puls_warn!("Flight recorder write error: {}", e);
                }
            }
        }

        {
            let clear_req = app_state.lock_safe().clear_alerts_requested;
            if clear_req {
                alert_engine.clear_history();
            }
            let (alert_snap, newly_fired) = alert_engine.evaluate(
                &new_data,
                logical_cores,
                crate::utils::current_timestamp(),
                true,
            );
            let mut state = app_state.lock_safe();
            if clear_req {
                state.clear_alerts_requested = false;
                state.last_seen_alert_count = 0;
            }
            if !newly_fired.is_empty() || alert_snap.total_fired > state.last_seen_alert_count {
                state.alert_banner_dismissed = false;
                state.last_seen_alert_count = alert_snap.total_fired;
            }
            state.alerts = alert_snap;
            if active_tab == 1 {
                if let (Some(pid), Some(dp)) = (selected_pid, new_data.detailed_process.as_ref()) {
                    state.process_history.push_sample(
                        pid,
                        dp.cpu_usage,
                        dp.memory_rss,
                        dp.io_read_bytes.saturating_add(dp.io_write_bytes),
                        config.history_length,
                    );
                } else if selected_pid.is_none() && state.process_history.pid.is_some() {
                    state.process_history.clear();
                }
            }
            if active_tab == 5 {
                let cap = config.history_length.max(10);
                for net in &new_data.networks {
                    let entry = state.net_iface_history.entry(net.name.clone()).or_default();
                    entry.0.push_back(net.down_rate);
                    entry.1.push_back(net.up_rate);
                    while entry.0.len() > cap {
                        entry.0.pop_front();
                    }
                    while entry.1.len() > cap {
                        entry.1.pop_front();
                    }
                }
            }
            state.dynamic_data = new_data;
            state.data_generation = state.data_generation.wrapping_add(1);

            if state.process_table_state.selected().is_none()
                && !state.dynamic_data.processes.is_empty()
            {
                state.process_table_state.select(Some(0));
            }
            if state.container_table_state.selected().is_none()
                && !state.dynamic_data.containers.is_empty()
            {
                state.container_table_state.select(Some(0));
            }
        }

        let collection_end = Instant::now();
        let collection_duration = collection_end.duration_since(collection_start);

        if collection_duration > Duration::from_millis(current_refresh_ms / 2) {
            crate::puls_warn!("Slow data collection: {:?}", collection_duration);
        }

        let effective_refresh_ms =
            crate::config::compute_adaptive_collection_ms(current_refresh_ms, terminal_focused);
        let remaining_time =
            Duration::from_millis(effective_refresh_ms).saturating_sub(collection_duration);
        let sleep_dur = remaining_time.max(Duration::from_millis(10));
        if wait_or_stop(&stop_signal, sleep_dur) {
            break;
        }
    }
}

#[derive(Debug)]
pub enum AppError {
    Io(io::Error),
    Config(String),
    #[allow(dead_code)]
    Monitor(String),
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::Io(e) => write!(f, "IO Error: {}", e),
            AppError::Config(e) => write!(f, "Configuration Error: {}", e),
            AppError::Monitor(e) => write!(f, "Monitoring Error: {}", e),
        }
    }
}

impl std::error::Error for AppError {}

impl From<io::Error> for AppError {
    fn from(err: io::Error) -> Self {
        AppError::Io(err)
    }
}

pub(crate) fn check_system_requirements() -> Result<(), AppError> {
    use std::io::IsTerminal;
    if std::io::stdout().is_terminal() {
        if let Ok((width, height)) = crate::term::terminal::size() {
            if width < 80 || height < 24 {
                crate::puls_warn!(
                    "Warning: Terminal size {}x{} is smaller than recommended 80x24",
                    width,
                    height
                );
            }
        }
        return Ok(());
    }

    #[cfg(unix)]
    {
        use std::env;
        use std::process::Command;

        if let Ok(exe_path) = env::current_exe() {
            let terminals = [
                ("x-terminal-emulator", "-e"),
                ("gnome-terminal", "--"),
                ("konsole", "-e"),
                ("xfce4-terminal", "-e"),
                ("lxterminal", "-e"),
                ("mate-terminal", "-e"),
                ("kitty", "-e"),
                ("alacritty", "-e"),
                ("xterm", "-e"),
            ];

            for (term, arg) in terminals {
                if Command::new(term).arg(arg).arg(&exe_path).spawn().is_ok() {
                    std::process::exit(0);
                }
            }
        }
    }

    Err(AppError::Config(
        "PULS is a terminal application. Please run it inside a terminal emulator.".to_string(),
    ))
}

pub(crate) fn init_logging(verbose: bool) -> Result<(), AppError> {
    crate::error_logger::init(verbose);
    Ok(())
}
