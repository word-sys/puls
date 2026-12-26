use std::env;
use std::fs;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");

    let version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".to_string());
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR must be set");

    let man = format!(
        r#".TH PULS 1 "2026-12-26" "puls {version}" "User Commands"
.SH NAME
puls \- zero-dependency Linux system monitor and administration tool
.SH SYNOPSIS
.B puls
[\fIOPTIONS\fR]
.SH DESCRIPTION
.B puls
is a pure-Rust, zero-dependency terminal system monitor and administration tool for Linux.
It collects telemetry directly from \fI/proc\fR, \fI/sys\fR, DRM/NVML, systemd, and container Unix sockets,
and renders a high-contrast TUI preserving your terminal's native background by default.
.SH OPTIONS
.TP
.BR \-s ", " \-\-safe
Enable safe read-only mode (disables destructive system commands and alert command hooks).
.TP
.B \-\-dry\-run
Simulate all administrative operations without modifying system state (logged to actions.log).
.TP
.BR \-r ", " \-\-refresh " " \fIMS\fR
Refresh interval in milliseconds (default: 1000).
.TP
.B \-\-history \fISIZE\fR
History chart buffer length (default: 60).
.TP
.B \-\-show\-system
Include system/kernel processes by default.
.TP
.B \-\-no\-docker
Disable Docker/Podman container monitoring.
.TP
.B \-\-no\-gpu
Disable GPU monitoring queries.
.TP
.B \-\-no\-network
Disable advanced network metrics collection.
.TP
.B \-\-auto\-scroll
Enable automatic scroll for logs.
.TP
.B \-\-lang \fILANG\fR
Interface language: auto, en, tr, fr, de, es, it, ru.
.TP
.B \-\-tr
Shortcut for Turkish interface language.
.TP
.BR \-v ", " \-\-verbose
Enable verbose stderr error logging.
.TP
.B \-\-telemetry
Print initialization telemetry timing.
.TP
.B \-\-compact
Start in compact layout mode.
.TP
.B \-\-no\-color
Disable ANSI colors (also respects NO_COLOR).
.TP
.B \-\-snapshot [\fIPATH\fR]
Capture a single telemetry snapshot (stdout JSON, or .json/.md file) and exit.
.TP
.B \-\-watch
Run headless alert evaluation mode (exit 0 clean, exit 2 alerts fired).
.TP
.B \-\-watch\-count \fIN\fR
Number of evaluation cycles in \-\-watch mode (default: 1, 0=loop).
.TP
.B \-\-watch\-json
Emit NDJSON alerts in \-\-watch mode.
.TP
.B \-\-config \fIPATH\fR
Override path to config.ini.
.TP
.B \-\-prometheus \fIADDR\fR
Serve a minimal Prometheus /metrics and /health HTTP endpoint on ADDR.
.TP
.B \-\-json\-stream
Stream continuous NDJSON telemetry frames to stdout.
.TP
.B \-\-stream\-count \fIN\fR
Number of frames in \-\-json\-stream mode (default: 0=loop).
.TP
.B \-\-record \fIFILE\fR
Record telemetry frames to a JSONL flight log.
.TP
.B \-\-record\-interval \fIMS\fR
Minimum interval between recorded frames (default: 0).
.TP
.B \-\-record\-max\-mb \fIMB\fR
Rotate flight log when file reaches MB (default: 50).
.TP
.B \-\-record\-rotations \fIN\fR
Keep N rotated flight log backups (default: 3).
.TP
.B \-\-replay \fIFILE\fR
Replay a recorded JSONL flight log offline.
.TP
.B \-\-export\-csv \fIFILE\fR
Export \-\-replay frames to CSV (use \- for stdout).
.TP
.B \-\-from \fITS\fR
Filter \-\-export\-csv start unix timestamp.
.TP
.B \-\-to \fITS\fR
Filter \-\-export\-csv end unix timestamp.
.TP
.B \-\-diff \fIA B\fR
Print a human-readable diff between two snapshot JSON files.
.TP
.B \-\-report [\fIPATH\fR]
Generate a Markdown system health report with findings and suggested fixes.
.TP
.B \-\-completions \fISHELL\fR
Generate shell completions for bash, zsh, or fish and exit.
.TP
.BR \-h ", " \-\-help
Print help information and exit.
.SH KEYBINDINGS
.TP
.B 1\-9, 0, \-, =, +, \e
Switch between the 14 tabs (Dashboard, Processes, CPU, Memory, Disks, Network, GPU, System, Services, Logs, Config, Containers, Sensors, Cgroups).
.TP
.B Left / Right
Switch subtabs (Disks, Network, System, Services, Containers, Sensors, Config) or selected GPU.
.TP
.B : / Ctrl+P
Open fuzzy Command Palette.
.TP
.B ? / F1
Open live Keybindings and Help overlay.
.TP
.B A / x
Open Alerts & Anomaly History modal / dismiss alert banner.
.TP
.B F2 / Shift+S
Open Settings modal (includes Dry-Run and Transparent Background toggles).
.TP
.B Ctrl+Z / Z
Undo the last sysctl or renice change in the current session.
.TP
.B R (Config tab)
Roll back the latest bootloader backup file.
.TP
.B Space / [ / ] / n / N / m / X
Offline replay controls: play/pause, speed down/up, next/previous alert, mark range, export CSV.
.TP
.B q / Esc
Quit PULS or close active modal.
.SH FILES
.TP
.I ~/.config/puls/config.ini
User preferences, keybindings, saved filters, pinned items, and alert rules.
.TP
.I ~/.config/puls/themes/*.toml
Custom color theme files.
.TP
.I ~/.local/state/puls/actions.log
Audit log of live and dry-run administrative actions (respects XDG_STATE_HOME).
.SH EXIT STATUS
.TP
.B 0
Success (or no alerts fired in \-\-watch mode).
.TP
.B 1
Error (invalid arguments, unreadable file, or runtime failure).
.TP
.B 2
One or more alert rules fired in \-\-watch mode.
.SH LICENSE
GNU General Public License v3.0.
"#,
        version = version
    );

    let out_path = Path::new(&out_dir).join("puls.1");
    fs::write(&out_path, &man).expect("failed to write puls.1 to OUT_DIR");

    if let Ok(extra_dir) = env::var("PULS_MAN_OUT_DIR") {
        let trimmed = extra_dir.trim();
        if !trimmed.is_empty() {
            let dir = Path::new(trimmed);
            fs::create_dir_all(dir).expect("failed to create PULS_MAN_OUT_DIR");
            fs::write(dir.join("puls.1"), &man)
                .expect("failed to write puls.1 to PULS_MAN_OUT_DIR");
        }
    }
}
