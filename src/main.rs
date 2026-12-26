use crate::utils::LockExt;
mod admin;
mod alerts;
mod completions;
mod config;
mod error_logger;
mod filter;
#[cfg(test)]
mod hygiene_tests;
mod keymap;
mod language;
mod monitors;
mod observability;
mod palette;
#[cfg(test)]
mod perf_tests;
mod snapshot;
mod sys;
mod system_service;
mod term;
mod types;
mod ui;
mod utils;

use crate::monitors::{DataCollector, SharedDataCollector};
use crate::types::{AppState, ProcessSortBy};
use std::io;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::term::{
    event::{self, Event, KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind},
    terminal::{
        disable_focus_events, disable_mouse_capture, disable_raw_mode, enable_focus_events,
        enable_mouse_capture, enable_raw_mode, enter_alternate_screen, leave_alternate_screen,
    },
    Terminal,
};

use crate::config::Cli;
use crate::types::AppConfig;
use crate::ui::render_ui;

mod app;
mod input;
use crate::app::*;
use crate::input::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    if let Some(ref shell) = cli.completions {
        match completions::generate_completions(shell) {
            Ok(script) => {
                print!("{}", script);
                return Ok(());
            }
            Err(err) => {
                eprintln!("{}", err);
                std::process::exit(1);
            }
        }
    }
    init_logging(cli.verbose)?;
    if let Some(snapshot_target) = cli.snapshot.clone() {
        let config = AppConfig::from(cli);
        run_headless_snapshot(&config, &snapshot_target)?;
        return Ok(());
    }
    if let Some((ref path_a, ref path_b)) = cli.diff {
        run_headless_diff(path_a, path_b)?;
        return Ok(());
    }
    if let Some(report_target) = cli.report.clone() {
        let config = AppConfig::from(cli);
        run_headless_report(&config, &report_target)?;
        return Ok(());
    }
    if cli.json_stream {
        let config = AppConfig::from(cli);
        run_headless_json_stream(&config)?;
        return Ok(());
    }
    if let Some(prom_addr) = cli.prometheus.clone() {
        let config = AppConfig::from(cli);
        observability::serve_prometheus(&prom_addr, &config)?;
        return Ok(());
    }
    if let (Some(ref replay_file), Some(ref csv_file)) = (&cli.replay, &cli.export_csv) {
        run_headless_replay_csv(replay_file, csv_file, cli.from_ts, cli.to_ts)?;
        return Ok(());
    }
    if cli.watch {
        let config = AppConfig::from(cli);
        let code = run_headless_watch(&config)?;
        std::process::exit(code);
    }
    check_system_requirements()?;
    let config = AppConfig::from(cli);

    let loaded_replay_frames = if let Some(ref replay_file) = config.replay_path {
        Some(
            snapshot::load_flight_recording(std::path::Path::new(replay_file))
                .map_err(AppError::Config)?,
        )
    } else {
        None
    };

    let telemetry = config.telemetry;
    if telemetry {
        println!("[TELEMETRY] Starting initialization...");
    }
    let startup_start = Instant::now();

    let coll_start = Instant::now();
    let data_collector: SharedDataCollector =
        Arc::new(Mutex::new(DataCollector::new(config.clone())));
    let coll_duration = coll_start.elapsed();
    if telemetry {
        println!("[TELEMETRY] Collector creation took {:?}", coll_duration);
    }

    let sys_info_start = Instant::now();
    let system_info = {
        let collector = data_collector.lock_safe();
        collector.get_system_info()
    };
    let sys_info_duration = sys_info_start.elapsed();
    if telemetry {
        println!(
            "[TELEMETRY] System info collection took {:?}",
            sys_info_duration
        );
    }

    let total_startup_duration = startup_start.elapsed();
    if telemetry {
        println!(
            "[TELEMETRY] Total startup took {:?}",
            total_startup_duration
        );
        println!("[TELEMETRY] Entering UI mode in 2 seconds...");
        thread::sleep(Duration::from_secs(2));
    }

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    enter_alternate_screen(&mut stdout)?;
    enable_mouse_capture(&mut stdout)?;
    enable_focus_events(&mut stdout)?;
    let mut terminal = Terminal::new(stdout)?;
    terminal.set_no_color(config.no_color);

    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let _ = disable_raw_mode();
        let mut out = io::stdout();
        let _ = disable_focus_events(&mut out);
        let _ = disable_mouse_capture(&mut out);
        let _ = leave_alternate_screen(&mut out);
        original_hook(panic_info);
    }));

    let app_state = Arc::new(Mutex::new(AppState::default()));

    {
        let mut state = app_state.lock_safe();
        state.language = config.language;
        state.current_theme = config.theme;
        state.system_info = system_info;
        state.active_tab = config.default_tab.min(13);
        state.process_tree_mode = config.process_tree_view;
        state.temp_unit_fahrenheit = config.temp_unit_fahrenheit;
        state.default_tab = config.default_tab;
        state.transparent_background = config.transparent_background;
        state.compact_mode = config.compact_mode;
        state.no_color = config.no_color;
        state.custom_themes = crate::ui::colors::load_custom_themes();
        let theme_total = crate::ui::colors::THEME_COUNT + state.custom_themes.len();
        state.current_theme = config.theme % theme_total.max(1);
        state.keymap.apply_overrides(&config.keybindings);
        state.saved_filters = config.saved_filters.clone();
        state.pinned_processes = config.pinned_processes.clone();
        state.pinned_services = config.pinned_services.clone();
        state.alert_rules = config.alert_rules.clone();
        state.refresh_rate_ms = config.refresh_rate_ms;
        state.dry_run = config.dry_run;
        state.terminal_focused = true;

        if config.safe_mode {
            state
                .system_info
                .push(("Mode".to_string(), "Safe Mode".to_string()));
        }

        let sys_mgr = system_service::SystemManager::new();
        state.has_sudo = sys_mgr.has_sudo_privileges();

        if let Some(frames) = loaded_replay_frames {
            state.replay_speed = 1.0;
            state.replay_playing = false;
            snapshot::apply_replay_frame(&mut state, &frames, 0);
            state.replay_frames = frames;
            state.replay_idx = 0;
            state.paused = true;
        }
    }

    let stop_signal = Arc::new((Mutex::new((false, false)), Condvar::new()));
    let collector_handle = if config.replay_path.is_none() {
        let app_state_clone = app_state.clone();
        let data_collector_clone = data_collector.clone();
        let config_clone = config.clone();
        let stop_signal_clone = stop_signal.clone();
        Some(
            thread::Builder::new()
                .name("puls-collector".to_string())
                .spawn(move || {
                    data_collection_loop(
                        app_state_clone,
                        data_collector_clone,
                        config_clone,
                        stop_signal_clone,
                    );
                })?,
        )
    } else {
        None
    };

    let app_state_for_sudo = app_state.clone();
    let result = ui_loop(
        &mut terminal,
        app_state,
        data_collector,
        &config,
        &stop_signal,
    );

    {
        let (lock, cvar) = &*stop_signal;
        if let Ok(mut flags) = lock.lock() {
            flags.0 = true;
            cvar.notify_all();
        }
    }
    if let Some(handle) = collector_handle {
        let _ = handle.join();
    }

    disable_raw_mode()?;
    disable_focus_events(terminal.backend_mut())?;
    disable_mouse_capture(terminal.backend_mut())?;
    leave_alternate_screen(terminal.backend_mut())?;
    terminal.show_cursor()?;

    if app_state_for_sudo.lock_safe().sudo_reexec_requested {
        if let Err(e) = admin::reexec_with_sudo() {
            eprintln!("Failed to re-exec with sudo: {}", e);
            return Err(e.into());
        }
    }

    if let Err(ref e) = result {
        crate::error_logger::log_error(&format!("Application error: {}", e));
    }

    result.map_err(|e| e.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_error_display() {
        let io_error = AppError::Io(io::Error::new(io::ErrorKind::NotFound, "test"));
        assert!(format!("{}", io_error).contains("IO Error"));

        let config_error = AppError::Config("test config error".to_string());
        assert!(format!("{}", config_error).contains("Configuration Error"));

        let monitor_error = AppError::Monitor("test monitor error".to_string());
        assert!(format!("{}", monitor_error).contains("Monitoring Error"));
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn test_modify_setting_cycles() {
        let mut state = AppState::default();

        state.settings_selected_idx = 0;
        state.refresh_rate_ms = 1000;
        modify_setting(&mut state, 1);
        assert_eq!(state.refresh_rate_ms, 2000);
        modify_setting(&mut state, 1);
        assert_eq!(state.refresh_rate_ms, 5000);
        modify_setting(&mut state, 1);
        assert_eq!(state.refresh_rate_ms, 500);
        modify_setting(&mut state, -1);
        assert_eq!(state.refresh_rate_ms, 5000);

        state.settings_selected_idx = 1;
        state.temp_unit_fahrenheit = false;
        modify_setting(&mut state, 1);
        assert!(state.temp_unit_fahrenheit);
        modify_setting(&mut state, -1);
        assert!(!state.temp_unit_fahrenheit);

        state.settings_selected_idx = 2;
        state.current_theme = 0;
        modify_setting(&mut state, 1);
        assert_eq!(state.current_theme, 1);
        modify_setting(&mut state, -1);
        assert_eq!(state.current_theme, 0);
        modify_setting(&mut state, -1);
        assert_eq!(state.current_theme, crate::ui::colors::THEME_COUNT - 1);

        state.settings_selected_idx = 3;
        state.default_tab = 0;
        modify_setting(&mut state, 1);
        assert_eq!(state.default_tab, 1);
        modify_setting(&mut state, -1);
        assert_eq!(state.default_tab, 0);
        modify_setting(&mut state, -1);
        assert_eq!(state.default_tab, 13);

        state.settings_selected_idx = 4;
        state.process_tree_mode = false;
        modify_setting(&mut state, 1);
        assert!(state.process_tree_mode);
        modify_setting(&mut state, 1);
        assert!(!state.process_tree_mode);

        state.settings_selected_idx = 5;
        state.language = crate::language::Language::English;
        modify_setting(&mut state, 1);
        assert_eq!(state.language, crate::language::Language::Turkish);
        modify_setting(&mut state, 1);
        assert_eq!(state.language, crate::language::Language::French);
        modify_setting(&mut state, 1);
        assert_eq!(state.language, crate::language::Language::German);
        modify_setting(&mut state, 1);
        assert_eq!(state.language, crate::language::Language::Spanish);
        modify_setting(&mut state, 1);
        assert_eq!(state.language, crate::language::Language::Italian);
        modify_setting(&mut state, 1);
        assert_eq!(state.language, crate::language::Language::Russian);
        modify_setting(&mut state, 1);
        assert_eq!(state.language, crate::language::Language::English);
        modify_setting(&mut state, -1);
        assert_eq!(state.language, crate::language::Language::Russian);
    }

    #[test]
    fn test_wait_or_stop_immediate_wakeup() {
        let signal = Arc::new((Mutex::new((false, false)), Condvar::new()));
        let sig_clone = signal.clone();
        let start = Instant::now();

        let handle = thread::spawn(move || wait_or_stop(&sig_clone, Duration::from_secs(5)));

        thread::sleep(Duration::from_millis(20));
        {
            let (lock, cvar) = &*signal;
            let mut flags = lock.lock_safe();
            flags.0 = true;
            cvar.notify_all();
        }

        assert!(handle.join().unwrap());
        assert!(start.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn test_generated_man_page_is_valid() {
        let man = include_str!(concat!(env!("OUT_DIR"), "/puls.1"));
        assert!(man.contains(".TH PULS 1"));
        assert!(man.contains(env!("CARGO_PKG_VERSION")));
        assert!(man.contains("\\-\\-completions"));
        assert!(man.contains("\\-\\-dry\\-run"));
        assert!(man.contains("\\-\\-prometheus"));
        assert!(man.contains("\\-\\-watch"));
        assert!(man.contains(".SH KEYBINDINGS"));
    }
}
