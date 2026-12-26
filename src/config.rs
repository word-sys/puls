use crate::language::Language;
use crate::types::AppConfig;

#[derive(Debug, Clone)]
pub struct Cli {
    pub safe: bool,
    pub refresh: u64,
    pub history: usize,
    pub show_system: bool,
    pub no_docker: bool,
    pub no_gpu: bool,
    pub no_network: bool,
    pub auto_scroll: bool,
    pub lang: String,
    pub tr: bool,
    pub verbose: bool,
    pub telemetry: bool,
    pub compact: bool,
    pub no_color: bool,
    pub snapshot: Option<String>,
    pub watch: bool,
    pub watch_count: usize,
    pub watch_json: bool,
    pub config_path: Option<String>,
    pub prometheus: Option<String>,
    pub json_stream: bool,
    pub stream_count: usize,
    pub record_interval_ms: u64,
    pub record_max_mb: u64,
    pub record_rotations: usize,
    pub export_csv: Option<String>,
    pub from_ts: Option<u64>,
    pub to_ts: Option<u64>,
    pub diff: Option<(String, String)>,
    pub report: Option<String>,
    pub record: Option<String>,
    pub replay: Option<String>,
    pub dry_run: bool,
    pub completions: Option<String>,
}

impl Cli {
    pub fn parse() -> Self {
        let mut cli = Self {
            safe: false,
            refresh: 1000,
            history: 60,
            show_system: false,
            no_docker: false,
            no_gpu: false,
            no_network: false,
            auto_scroll: false,
            lang: "auto".to_string(),
            tr: false,
            verbose: false,
            telemetry: false,
            compact: false,
            no_color: false,
            snapshot: None,
            watch: false,
            watch_count: 1,
            watch_json: false,
            config_path: None,
            prometheus: None,
            json_stream: false,
            stream_count: 0,
            record_interval_ms: 0,
            record_max_mb: 50,
            record_rotations: 3,
            export_csv: None,
            from_ts: None,
            to_ts: None,
            diff: None,
            report: None,
            record: None,
            replay: None,
            dry_run: false,
            completions: None,
        };

        let args: Vec<String> = std::env::args().collect();
        let mut i = 1;
        while i < args.len() {
            let arg = &args[i];
            match arg.as_str() {
                "-h" | "--help" => {
                    println!(
                        "puls v{} - A unified system monitoring and management tool for Linux",
                        env!("CARGO_PKG_VERSION")
                    );
                    println!("\nUsage: puls [OPTIONS]");
                    println!("\nOptions:");
                    println!("  -s, --safe           Enable safe mode (read-only diagnostics, disable destructive system commands)");
                    println!("  --dry-run            Simulate all admin operations without modifying system state");
                    println!("  -r, --refresh <MS>   Refresh rate in milliseconds (default: 1000)");
                    println!("  --history <SIZE>     History log/chart length (default: 60)");
                    println!("  --show-system        Show system processes (default: false)");
                    println!("  --no-docker          Disable Docker containers monitoring");
                    println!("  --no-gpu             Disable GPU usage queries");
                    println!("  --no-network         Disable advanced network metrics collection");
                    println!("  --auto-scroll        Enable automatic scroll for logs");
                    println!("  --lang <LANG>        Language setting (\"auto\", \"en\", \"tr\", \"fr\", \"de\", \"es\", \"it\", \"ru\")");
                    println!("  --tr                 Shortcut for Turkish language");
                    println!("  -v, --verbose        Enable verbose stderr error logging");
                    println!("  --telemetry          Show initialization telemetry");
                    println!("  --compact            Start in compact layout mode");
                    println!("  --no-color           Disable ANSI colors (also respects NO_COLOR)");
                    println!("  --snapshot [PATH]    Capture single telemetry snapshot (stdout JSON, or .json/.md file) and exit");
                    println!("  --watch              Headless alert watch mode (exit 0 clean, exit 2 alerts fired)");
                    println!("  --watch-count <N>    Alert evaluation cycles in --watch mode (default: 1, 0=loop)");
                    println!("  --watch-json         Emit NDJSON alerts in --watch mode");
                    println!("  --config <PATH>      Override config.ini path");
                    println!("  --prometheus <ADDR>  Serve Prometheus /metrics endpoint on ADDR (e.g. 127.0.0.1:9108)");
                    println!("  --json-stream        Stream continuous NDJSON telemetry frames to stdout");
                    println!("  --stream-count <N>   Number of frames in --json-stream mode (default: 0=loop)");
                    println!(
                        "  --record <FILE>      Record telemetry frames to a JSONL flight log"
                    );
                    println!("  --record-interval <MS> Minimum interval between recorded frames (default: 0)");
                    println!("  --record-max-mb <MB> Rotate flight log when file reaches MB (default: 50)");
                    println!(
                        "  --record-rotations <N> Keep N rotated flight log backups (default: 3)"
                    );
                    println!("  --replay <FILE>      Replay a recorded JSONL flight log offline");
                    println!(
                        "  --export-csv <FILE>  Export --replay frames to CSV (use - for stdout)"
                    );
                    println!("  --from <TS>          Filter --export-csv start unix timestamp");
                    println!("  --to <TS>            Filter --export-csv end unix timestamp");
                    println!("  --diff <A> <B>       Print human-readable diff between two snapshot JSON files");
                    println!("  --report [PATH]      Generate Markdown health report with suggested fixes");
                    println!("  --completions <SHELL> Generate shell completions (bash, zsh, fish) and exit");
                    println!("  -h, --help           Print help information");
                    std::process::exit(0);
                }
                "-s" | "--safe" => {
                    cli.safe = true;
                }
                "--dry-run" => {
                    cli.dry_run = true;
                }
                "-r" | "--refresh" => {
                    if i + 1 < args.len() {
                        i += 1;
                        if let Ok(r) = args[i].parse::<u64>() {
                            cli.refresh = r;
                        }
                    }
                }
                "--history" => {
                    if i + 1 < args.len() {
                        i += 1;
                        if let Ok(h) = args[i].parse::<usize>() {
                            cli.history = h;
                        }
                    }
                }
                "--show-system" => {
                    cli.show_system = true;
                }
                "--no-docker" => {
                    cli.no_docker = true;
                }
                "--no-gpu" => {
                    cli.no_gpu = true;
                }
                "--no-network" => {
                    cli.no_network = true;
                }
                "--auto-scroll" => {
                    cli.auto_scroll = true;
                }
                "--lang" => {
                    if i + 1 < args.len() {
                        i += 1;
                        cli.lang = args[i].clone();
                    }
                }
                "--tr" => {
                    cli.tr = true;
                }
                "-v" | "--verbose" => {
                    cli.verbose = true;
                }
                "--telemetry" => {
                    cli.telemetry = true;
                }
                "--compact" => {
                    cli.compact = true;
                }
                "--no-color" => {
                    cli.no_color = true;
                }
                "--snapshot" => {
                    if i + 1 < args.len() && !args[i + 1].starts_with('-') {
                        i += 1;
                        cli.snapshot = Some(args[i].clone());
                    } else {
                        cli.snapshot = Some(String::new());
                    }
                }
                "--watch" => {
                    cli.watch = true;
                }
                "--watch-count" => {
                    if i + 1 < args.len() {
                        i += 1;
                        if let Ok(n) = args[i].parse::<usize>() {
                            cli.watch_count = n;
                        }
                    }
                }
                "--watch-json" => {
                    cli.watch_json = true;
                }
                "--config" => {
                    if i + 1 < args.len() {
                        i += 1;
                        cli.config_path = Some(args[i].clone());
                    }
                }
                "--prometheus" => {
                    if i + 1 < args.len() {
                        i += 1;
                        cli.prometheus = Some(args[i].clone());
                    }
                }
                "--json-stream" => {
                    cli.json_stream = true;
                }
                "--stream-count" => {
                    if i + 1 < args.len() {
                        i += 1;
                        if let Ok(n) = args[i].parse::<usize>() {
                            cli.stream_count = n;
                        }
                    }
                }
                "--record-interval" => {
                    if i + 1 < args.len() {
                        i += 1;
                        if let Ok(ms) = args[i].parse::<u64>() {
                            cli.record_interval_ms = ms;
                        }
                    }
                }
                "--record-max-mb" => {
                    if i + 1 < args.len() {
                        i += 1;
                        if let Ok(mb) = args[i].parse::<u64>() {
                            cli.record_max_mb = mb;
                        }
                    }
                }
                "--record-rotations" => {
                    if i + 1 < args.len() {
                        i += 1;
                        if let Ok(n) = args[i].parse::<usize>() {
                            cli.record_rotations = n;
                        }
                    }
                }
                "--export-csv" => {
                    if i + 1 < args.len() {
                        i += 1;
                        cli.export_csv = Some(args[i].clone());
                    }
                }
                "--from" => {
                    if i + 1 < args.len() {
                        i += 1;
                        if let Ok(ts) = args[i].parse::<u64>() {
                            cli.from_ts = Some(ts);
                        }
                    }
                }
                "--to" => {
                    if i + 1 < args.len() {
                        i += 1;
                        if let Ok(ts) = args[i].parse::<u64>() {
                            cli.to_ts = Some(ts);
                        }
                    }
                }
                "--diff" => {
                    if i + 2 < args.len() {
                        let a = args[i + 1].clone();
                        let b = args[i + 2].clone();
                        i += 2;
                        cli.diff = Some((a, b));
                    }
                }
                "--report" => {
                    if i + 1 < args.len() && !args[i + 1].starts_with('-') {
                        i += 1;
                        cli.report = Some(args[i].clone());
                    } else {
                        cli.report = Some(String::new());
                    }
                }
                "--record" => {
                    if i + 1 < args.len() {
                        i += 1;
                        cli.record = Some(args[i].clone());
                    }
                }
                "--replay" => {
                    if i + 1 < args.len() {
                        i += 1;
                        cli.replay = Some(args[i].clone());
                    }
                }
                "--completions" => {
                    if i + 1 < args.len() {
                        i += 1;
                        cli.completions = Some(args[i].clone());
                    }
                }
                other if other.starts_with('-') && !other.starts_with("--") => {
                    for c in other.chars().skip(1) {
                        match c {
                            's' => cli.safe = true,
                            'v' => cli.verbose = true,
                            'h' => {
                                println!("puls v{} - A unified system monitoring and management tool for Linux", env!("CARGO_PKG_VERSION"));
                                std::process::exit(0);
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
            i += 1;
        }

        cli
    }
}

pub fn get_config_dir() -> std::path::PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            return std::path::PathBuf::from(xdg).join("puls");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return std::path::PathBuf::from(home).join(".config").join("puls");
    }
    std::path::PathBuf::from(".config").join("puls")
}

pub fn get_config_file_path() -> std::path::PathBuf {
    get_config_dir().join("config.ini")
}

#[derive(Debug, Clone, Default)]
pub struct UserSettings {
    pub language: Option<Language>,
    pub theme: Option<usize>,
    pub refresh_rate_ms: Option<u64>,
    pub temp_unit_fahrenheit: Option<bool>,
    pub default_tab: Option<usize>,
    pub process_tree_view: Option<bool>,
    pub transparent_background: Option<bool>,
    pub compact_mode: Option<bool>,
    pub keybindings: std::collections::HashMap<String, String>,
    pub saved_filters: Vec<(String, String)>,
    pub pinned_processes: Vec<String>,
    pub pinned_services: Vec<String>,
    pub alert_rules: crate::alerts::AlertRules,
}

pub fn load_user_settings() -> UserSettings {
    let path = get_config_file_path();
    parse_settings_from_path(&path)
}

pub fn parse_settings_from_path(path: &std::path::Path) -> UserSettings {
    let mut settings = UserSettings::default();
    let mut section = String::from("puls");
    if let Ok(content) = std::fs::read_to_string(path) {
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            if let Some(sec) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                section = sec.trim().to_ascii_lowercase();
                continue;
            }
            if let Some((key, val)) = line.split_once('=') {
                let raw_key = key.trim();
                let key = raw_key.to_lowercase();
                let val = val.trim();
                match section.as_str() {
                    "keybindings" => {
                        if !raw_key.is_empty() && !val.is_empty() {
                            settings.keybindings.insert(key, val.to_string());
                        }
                    }
                    "filters" => {
                        if !raw_key.is_empty() && !val.is_empty() {
                            settings
                                .saved_filters
                                .push((raw_key.to_string(), val.to_string()));
                        }
                    }
                    "pins" => match key.as_str() {
                        "processes" => {
                            settings.pinned_processes = val
                                .split(',')
                                .map(|s| s.trim().to_string())
                                .filter(|s| !s.is_empty())
                                .collect();
                        }
                        "services" => {
                            settings.pinned_services = val
                                .split(',')
                                .map(|s| s.trim().to_string())
                                .filter(|s| !s.is_empty())
                                .collect();
                        }
                        _ => {}
                    },
                    "alerts" => match key.as_str() {
                        "cpu_pct" => {
                            if let Ok(v) = val.parse::<f32>() {
                                settings.alert_rules.cpu_pct = v.clamp(0.0, 100.0);
                            }
                        }
                        "mem_pct" => {
                            if let Ok(v) = val.parse::<f32>() {
                                settings.alert_rules.mem_pct = v.clamp(0.0, 100.0);
                            }
                        }
                        "disk_pct" => {
                            if let Ok(v) = val.parse::<f32>() {
                                settings.alert_rules.disk_pct = v.clamp(0.0, 100.0);
                            }
                        }
                        "temp_c" => {
                            if let Ok(v) = val.parse::<f32>() {
                                settings.alert_rules.temp_c = v.clamp(0.0, 150.0);
                            }
                        }
                        "psi_cpu" => {
                            if let Ok(v) = val.parse::<f32>() {
                                settings.alert_rules.psi_cpu = v.clamp(0.0, 100.0);
                            }
                        }
                        "psi_mem" => {
                            if let Ok(v) = val.parse::<f32>() {
                                settings.alert_rules.psi_mem = v.clamp(0.0, 100.0);
                            }
                        }
                        "psi_io" => {
                            if let Ok(v) = val.parse::<f32>() {
                                settings.alert_rules.psi_io = v.clamp(0.0, 100.0);
                            }
                        }
                        "load_per_core" => {
                            if let Ok(v) = val.parse::<f32>() {
                                settings.alert_rules.load_per_core = v.max(0.0);
                            }
                        }
                        "container_restarts" => {
                            if let Ok(v) = val.parse::<u32>() {
                                settings.alert_rules.container_restarts = v;
                            }
                        }
                        "cooldown_secs" => {
                            if let Ok(v) = val.parse::<u64>() {
                                settings.alert_rules.cooldown_secs = v;
                            }
                        }
                        "notify_desktop" => {
                            settings.alert_rules.notify_desktop = val == "true" || val == "1";
                        }
                        "on_alert_cmd" => {
                            if !val.is_empty() {
                                settings.alert_rules.on_alert_cmd = Some(val.to_string());
                            }
                        }
                        "log_file" => {
                            if !val.is_empty() {
                                settings.alert_rules.log_file = Some(val.to_string());
                            }
                        }
                        "cpu_spike_delta" => {
                            if let Ok(v) = val.parse::<f32>() {
                                settings.alert_rules.cpu_spike_delta = v.max(0.0);
                            }
                        }
                        "rss_spike_mb" => {
                            if let Ok(v) = val.parse::<u64>() {
                                settings.alert_rules.rss_spike_mb = v;
                            }
                        }
                        "leak_samples" => {
                            if let Ok(v) = val.parse::<usize>() {
                                settings.alert_rules.leak_samples = v;
                            }
                        }
                        "leak_min_growth_mb" => {
                            if let Ok(v) = val.parse::<u64>() {
                                settings.alert_rules.leak_min_growth_mb = v;
                            }
                        }
                        "disk_eta_warn_hours" => {
                            if let Ok(v) = val.parse::<f64>() {
                                settings.alert_rules.disk_eta_warn_hours = v.max(0.0);
                            }
                        }
                        _ => {}
                    },
                    _ => match key.as_str() {
                        "language" | "lang" => {
                            settings.language = Some(Language::from_str(val));
                        }
                        "theme" => {
                            if let Ok(t) = val.parse::<usize>() {
                                settings.theme = Some(t);
                            }
                        }
                        "refresh_rate_ms" | "refresh" => {
                            if let Ok(r) = val.parse::<u64>() {
                                settings.refresh_rate_ms = Some(r.clamp(100, 10000));
                            }
                        }
                        "temp_unit" | "temp_unit_fahrenheit" | "fahrenheit" => {
                            settings.temp_unit_fahrenheit = Some(
                                val == "true" || val == "1" || val == "f" || val == "fahrenheit",
                            );
                        }
                        "default_tab" | "start_tab" => {
                            if let Ok(t) = val.parse::<usize>() {
                                settings.default_tab = Some(t.min(12));
                            }
                        }
                        "tree_view" | "process_tree_view" => {
                            settings.process_tree_view = Some(val == "true" || val == "1");
                        }
                        "transparent" | "transparent_background" => {
                            settings.transparent_background = Some(val == "true" || val == "1");
                        }
                        "compact" | "compact_mode" => {
                            settings.compact_mode = Some(val == "true" || val == "1");
                        }
                        _ => {}
                    },
                }
            }
        }
    }
    settings
}

#[allow(clippy::too_many_arguments)]
pub fn save_full_user_settings(
    path: &std::path::Path,
    language: Language,
    theme: usize,
    refresh_rate_ms: u64,
    temp_unit_fahrenheit: bool,
    default_tab: usize,
    process_tree_view: bool,
    transparent_background: bool,
    compact_mode: bool,
    keybindings: &std::collections::HashMap<String, String>,
    saved_filters: &[(String, String)],
    pinned_processes: &[String],
    pinned_services: &[String],
    alert_rules: &crate::alerts::AlertRules,
) -> Result<(), std::io::Error> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let lang_str = language.code();
    let mut content = format!(
        "[puls]\nlanguage = {}\ntheme = {}\nrefresh_rate_ms = {}\ntemp_unit_fahrenheit = {}\ndefault_tab = {}\nprocess_tree_view = {}\ntransparent_background = {}\ncompact_mode = {}\n",
        lang_str, theme, refresh_rate_ms, temp_unit_fahrenheit, default_tab, process_tree_view, transparent_background, compact_mode
    );
    if !keybindings.is_empty() {
        content.push_str("\n[keybindings]\n");
        let mut keys: Vec<_> = keybindings.iter().collect();
        keys.sort_by(|a, b| a.0.cmp(b.0));
        for (k, v) in keys {
            content.push_str(&format!("{} = {}\n", k, v));
        }
    }
    if !saved_filters.is_empty() {
        content.push_str("\n[filters]\n");
        for (name, query) in saved_filters {
            content.push_str(&format!("{} = {}\n", name, query));
        }
    }
    if !pinned_processes.is_empty() || !pinned_services.is_empty() {
        content.push_str("\n[pins]\n");
        if !pinned_processes.is_empty() {
            content.push_str(&format!("processes = {}\n", pinned_processes.join(",")));
        }
        if !pinned_services.is_empty() {
            content.push_str(&format!("services = {}\n", pinned_services.join(",")));
        }
    }
    if !alert_rules.is_default() {
        content.push_str("\n[alerts]\n");
        content.push_str(&format!("cpu_pct = {}\n", alert_rules.cpu_pct));
        content.push_str(&format!("mem_pct = {}\n", alert_rules.mem_pct));
        content.push_str(&format!("disk_pct = {}\n", alert_rules.disk_pct));
        content.push_str(&format!("temp_c = {}\n", alert_rules.temp_c));
        content.push_str(&format!("psi_cpu = {}\n", alert_rules.psi_cpu));
        content.push_str(&format!("psi_mem = {}\n", alert_rules.psi_mem));
        content.push_str(&format!("psi_io = {}\n", alert_rules.psi_io));
        content.push_str(&format!("load_per_core = {}\n", alert_rules.load_per_core));
        content.push_str(&format!(
            "container_restarts = {}\n",
            alert_rules.container_restarts
        ));
        content.push_str(&format!("cooldown_secs = {}\n", alert_rules.cooldown_secs));
        content.push_str(&format!(
            "notify_desktop = {}\n",
            alert_rules.notify_desktop
        ));
        if let Some(ref cmd) = alert_rules.on_alert_cmd {
            content.push_str(&format!("on_alert_cmd = {}\n", cmd));
        }
        if let Some(ref lf) = alert_rules.log_file {
            content.push_str(&format!("log_file = {}\n", lf));
        }
        content.push_str(&format!(
            "cpu_spike_delta = {}\n",
            alert_rules.cpu_spike_delta
        ));
        content.push_str(&format!("rss_spike_mb = {}\n", alert_rules.rss_spike_mb));
        content.push_str(&format!("leak_samples = {}\n", alert_rules.leak_samples));
        content.push_str(&format!(
            "leak_min_growth_mb = {}\n",
            alert_rules.leak_min_growth_mb
        ));
        content.push_str(&format!(
            "disk_eta_warn_hours = {}\n",
            alert_rules.disk_eta_warn_hours
        ));
    }
    std::fs::write(path, content)?;
    Ok(())
}

impl From<Cli> for AppConfig {
    fn from(cli: Cli) -> Self {
        let saved = if let Some(ref custom_path) = cli.config_path {
            parse_settings_from_path(std::path::Path::new(custom_path))
        } else {
            load_user_settings()
        };

        let language = if cli.tr {
            Language::Turkish
        } else if cli.lang != "auto" {
            Language::from_str(&cli.lang)
        } else if let Some(saved_lang) = saved.language {
            saved_lang
        } else {
            Language::detect()
        };

        let refresh_rate_ms = if cli.refresh != 1000 {
            cli.refresh.clamp(100, 10000)
        } else {
            saved.refresh_rate_ms.unwrap_or(1000)
        };

        let theme = saved.theme.unwrap_or(0);
        let temp_unit_fahrenheit = saved.temp_unit_fahrenheit.unwrap_or(false);
        let default_tab = saved.default_tab.unwrap_or(0);
        let process_tree_view = saved.process_tree_view.unwrap_or(false);
        let transparent_background = saved.transparent_background.unwrap_or(false);
        let compact_mode = cli.compact || saved.compact_mode.unwrap_or(false);
        let no_color = cli.no_color || std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());

        Self {
            safe_mode: cli.safe,
            refresh_rate_ms,
            history_length: cli.history.clamp(10, 300),
            enable_docker: !cli.safe && !cli.no_docker,
            enable_gpu_monitoring: !cli.safe && !cli.no_gpu,
            enable_network_monitoring: !cli.safe && !cli.no_network,
            language,
            theme,
            telemetry: cli.telemetry,
            temp_unit_fahrenheit,
            default_tab,
            process_tree_view,
            transparent_background,
            compact_mode,
            no_color,
            keybindings: saved.keybindings,
            saved_filters: saved.saved_filters,
            pinned_processes: saved.pinned_processes,
            pinned_services: saved.pinned_services,
            alert_rules: saved.alert_rules,
            watch_count: cli.watch_count,
            watch_json: cli.watch_json,
            record_path: cli.record,
            record_interval_ms: cli.record_interval_ms,
            record_max_bytes: cli.record_max_mb.saturating_mul(1024 * 1024),
            record_rotations: cli.record_rotations,
            stream_count: cli.stream_count,
            replay_path: cli.replay,
            dry_run: cli.dry_run,
        }
    }
}

pub fn compute_adaptive_ui_interval_ms(idle_ms: u64, focused: bool, active_ms: u64) -> u64 {
    if !focused {
        250
    } else if idle_ms < 2_000 {
        active_ms.max(16)
    } else {
        150
    }
}

pub fn compute_adaptive_collection_ms(base_ms: u64, focused: bool) -> u64 {
    let base = base_ms.max(100);
    if focused {
        base
    } else {
        base.saturating_mul(2).min(5000)
    }
}

impl AppConfig {
    pub fn get_operation_timeout(&self) -> std::time::Duration {
        std::time::Duration::from_millis(self.refresh_rate_ms / 2)
    }

    pub fn ui_refresh_rate_ms(&self) -> u64 {
        33
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            safe_mode: false,
            refresh_rate_ms: 1000,
            history_length: 60,
            enable_docker: true,
            enable_gpu_monitoring: true,
            enable_network_monitoring: true,
            language: Language::English,
            theme: 0,
            telemetry: false,
            temp_unit_fahrenheit: false,
            default_tab: 0,
            process_tree_view: false,
            transparent_background: false,
            compact_mode: false,
            no_color: false,
            keybindings: std::collections::HashMap::new(),
            saved_filters: Vec::new(),
            pinned_processes: Vec::new(),
            pinned_services: Vec::new(),
            alert_rules: crate::alerts::AlertRules::default(),
            watch_count: 1,
            watch_json: false,
            record_path: None,
            record_interval_ms: 0,
            record_max_bytes: 50 * 1024 * 1024,
            record_rotations: 3,
            stream_count: 0,
            replay_path: None,
            dry_run: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_settings() {
        let temp_dir = std::env::temp_dir().join(format!("puls_test_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&temp_dir);
        let config_file = temp_dir.join("config.ini");
        std::fs::write(&config_file, "[puls]\nlanguage = tr\ntheme = 2\nrefresh_rate_ms = 500\ntemp_unit_fahrenheit = true\ndefault_tab = 2\nprocess_tree_view = true\ntransparent_background = true\n").unwrap();

        let parsed = parse_settings_from_path(&config_file);
        assert_eq!(parsed.language, Some(Language::Turkish));
        assert_eq!(parsed.theme, Some(2));
        assert_eq!(parsed.refresh_rate_ms, Some(500));
        assert_eq!(parsed.temp_unit_fahrenheit, Some(true));
        assert_eq!(parsed.default_tab, Some(2));
        assert_eq!(parsed.process_tree_view, Some(true));
        assert_eq!(parsed.transparent_background, Some(true));

        let roundtrip_file = temp_dir.join("roundtrip.ini");
        let mut kb = std::collections::HashMap::new();
        kb.insert("command_palette".to_string(), "Ctrl+K".to_string());
        let filters = vec![("web".to_string(), "port:443".to_string())];
        let pin_p = vec!["sshd".to_string(), "nginx".to_string()];
        let pin_s = vec!["ssh.service".to_string()];
        let alert_rules = crate::alerts::AlertRules {
            cpu_pct: 75.0,
            mem_pct: 80.0,
            notify_desktop: true,
            log_file: Some("/tmp/puls_alerts.log".to_string()),
            on_alert_cmd: Some("echo alert".to_string()),
            cooldown_secs: 120,
            ..Default::default()
        };
        save_full_user_settings(
            &roundtrip_file,
            Language::German,
            7,
            2000,
            true,
            1,
            true,
            true,
            true,
            &kb,
            &filters,
            &pin_p,
            &pin_s,
            &alert_rules,
        )
        .unwrap();
        let rt = parse_settings_from_path(&roundtrip_file);
        assert_eq!(rt.language, Some(Language::German));
        assert_eq!(rt.theme, Some(7));
        assert_eq!(rt.compact_mode, Some(true));
        assert_eq!(
            rt.keybindings.get("command_palette").map(String::as_str),
            Some("Ctrl+K")
        );
        assert_eq!(rt.saved_filters, filters);
        assert_eq!(rt.pinned_processes, pin_p);
        assert_eq!(rt.pinned_services, pin_s);
        assert_eq!(rt.alert_rules, alert_rules);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_adaptive_refresh_intervals() {
        assert_eq!(compute_adaptive_ui_interval_ms(100, true, 33), 33);
        assert_eq!(compute_adaptive_ui_interval_ms(5_000, true, 33), 150);
        assert_eq!(compute_adaptive_ui_interval_ms(100, false, 33), 250);
        assert_eq!(compute_adaptive_collection_ms(1000, true), 1000);
        assert_eq!(compute_adaptive_collection_ms(1000, false), 2000);
        assert_eq!(compute_adaptive_collection_ms(4000, false), 5000);
        assert_eq!(compute_adaptive_collection_ms(50, true), 100);
    }
}
