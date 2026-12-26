# Changelog

All notable changes to this project will be documented in this file

## [v0.11.0] - 2026-12-26

### Added
- **Command Palette, Help Overlay & Custom Keybindings**: Added fuzzy Command Palette (`:` / `Ctrl+P`), live keymap Help Overlay (`?` / `F1`), customizable `[keybindings]` in `config.ini`, clickable column sorting, and modal mouse interaction
- **Process Filtering, Multi-Select & Per-Process History**: Added multi-select (`Space`) batch signal and renice actions, regex and structured process filters (`user:`, `port:`, `file:`, `re:`) with saved filters, and per-process CPU/RSS history sparklines
- **Dashboard Pins, Compact Mode, Custom Themes & `NO_COLOR`**: Added pinned processes strip (`f`) on the Dashboard, narrow-terminal compact mode (`C`), custom user themes (`~/.config/puls/themes/*.toml`), `transparent_background` toggle in Settings (`F2`), and `NO_COLOR` support
- **Threshold Alerts, Anomaly Detection & Watch Mode**: Added `[alerts]` INI threshold rules with cooldown, alert banner and history modal (`A` / `x`), `notify-send` / `log_file` / `on_alert_cmd` actions (command hook blocked in `--safe`), CPU/RSS spike anomalies, OOM-kill detector, monotonic RSS leak suspects, OLS disk-full ETA predictor, and headless `--watch` mode (exit `0` clean, `2` alerts fired)
- **Prometheus Exporter, JSON Streaming & Flight Recorder Controls**: Added built-in Prometheus exporter (`--prometheus <ADDR>` serving `/metrics` and `/health`), `--json-stream` NDJSON (`--stream-count`), rotating size-capped flight recorder (`--record-interval`, `--record-max-mb`, `--record-rotations`), and offline replay controls (`Space`, `[`/`]`, `n`/`N`, `m`, `X`, `--export-csv` with `--from`/`--to`)
- **Snapshot Diff & Health Reports**: Added snapshot comparison (`--diff A B`) and Markdown system health report generation (`--report [PATH]`)
- **Cgroup v2 Tab & Deeper System Coverage**: Added dedicated cgroup v2 tab (`\`), Disks subtabs (`SMART & Health`, `Pools & Mount Audit`), Network subtabs (per-interface RX/TX sparklines, DNS/routes/gateway latency, per-process bandwidth and connection rate), System subtabs (`Kernel & dmesg` with taint flags, modules, and `f` filter; `Security & Firewall` with SELinux/AppArmor, auth events, port audit, and read-only nftables/iptables counters), Services `Calendar & Cron`, Containers `VMs & Guests` & read-only `Kubernetes Node`, and Sensors `Power & Wake-ups`
- **Safe Administration, Audit Log, Undo & Dry-Run Mode**: Added confirmation modals with impact summaries for destructive actions, append-only audit log (`~/.local/state/puls/actions.log`), in-session undo for `sysctl` and `renice` (`Ctrl+Z` / `Z`), bootloader backups with one-key rollback (`R` on Config tab), global simulation mode (`--dry-run` / F2 Settings), and in-place `sudo` re-exec prompt
- **Shell Completions, Man Page & Packaging Recipes**: Added `--completions <bash|zsh|fish>`, zero-crate build-time `puls.1` man page (`build.rs`), and packaging recipes (`packaging/{aur,rpm,nix,homebrew}`)

### Changed
- **Terminal-Native Background**: Defaulted buffer cell background to `Color::Reset` across rendering, clears, and gauge tracks so PULS preserves the terminal's native background and opacity
- **Unified Multi-GPU Telemetry (NVIDIA, Intel, AMD)**: Added unified GPU layout and multi-GPU switcher (`Left`/`Right`), cached `pci.ids` names, runtime-PM `D3cold` awareness, dynamic NVML + `nvidia-smi` (`pmon` attribution, power-spike guard), Intel `i915`/`xe` (`rc6`/idle residency, RAPL `uncore` power, throttle flags), and AMD (label-based hwmon temps, GTT/visible VRAM, DPM profile, core voltage, `pwm1_max`)
- **Rendering & Collector Performance**: Replaced `BufferCell.symbol: String` with inline `Copy` `CellSymbol` (4-byte UTF-8 buffer), gated collectors per visible tab/subtab, added focus-aware adaptive refresh (`\x1b[?1004h`), static DMI/mount caching, and footer self-overhead readout (`PULS: CPU% / RSS`)
- **Modular Architecture & Code Health**: Split UI (`src/ui/*`), input handling (`src/input/*`, ordered `key_handlers/*`), and translations (`src/language/*`) into focused modules, enforced poison-tolerant `lock_safe()` mutexes, JSON nesting depth limits, fixture/fuzz parser tests, and CI checks (`fmt`, `clippy -D warnings`, `test`, release build)
- **Signed Release Pipeline & Documentation**: Switched release workflow to AppImage-free signed static musl archives with `SHA256SUMS.txt` and GPG/cosign signing, and refreshed all 7 README files

### Fixed
- **Sensorless GPU Temperatures**: Changed `GpuInfo.temperature` to `Option<u32>` so GPUs without thermal sensors display `N/A` instead of `0°C`, and renamed `vram_temp` to `junction_temp`
- **Duplicate Subtab Bars & RAPL Domains**: Removed duplicate subtab headers in Disks, Containers, and Sensors tabs, and deduplicated RAPL MSR/MMIO `package-0` domains
- **Wide-Character & RTL Buffer Handling**: Fixed Unicode display width calculation and terminal buffer clipping for wide and RTL characters

## [v0.10.1] - 2026-12-18

### Changed
- **Application Module Split**: Extracted application lifecycle, input handling, key handlers, mouse handling, navigation, settings, UI modules, and language resources into focused source modules for clearer ownership and maintainability
- **Background Collection Wakeups**: Fixed tab-driven data collection wakeups so lazy tab changes signal the collector immediately instead of waiting for the next collection interval
- **CI Reliability**: Added a GitHub Actions pipeline for formatting, Clippy, tests, and release builds, and corrected CI build and performance-test issues
- **Code Quality**: Resolved Clippy warnings across input dispatch, terminal, system FFI, and package metadata while preserving the zero-dependency architecture

## [v0.10.0] - 2026-11-24

### Zero-Dependency Architecture & Native Linux Engine
- **Zero External Crates (`0` Dependencies)**: Eliminated every single external crate (`ratatui`, `crossterm`, `sysinfo`, `bollard`, `futures-util`, `tokio`, `log`, `env_logger`), shrinking `Cargo.lock` from **230 packages to 1** (just `puls` itself) and producing a **~1.6 MB** stripped static binary
- **Native Linux Terminal Engine (`src/term/`)**: Built a custom zero-dependency terminal backend using direct `termios` (`tcgetattr`/`cfmakeraw`/`tcsetattr`), `ioctl(TIOCGWINSZ)`, `SIGWINCH`, `poll(2)`, ANSI/VT/UTF-8 keyboard + SGR 1006 mouse parsing, DEC Synchronized Output double-buffered cell diff rendering, layout constraint solver, and full widget suite (rounded blocks, high-contrast gauges, sparklines, stateful tables, and 2×4 Unicode Braille line charts)
- **Native `/proc`, `/sys` & Container Engine (`src/sys/`)**: Replaced `sysinfo` with direct single-pass `/proc` and `/sys` parsers (`procfs.rs`, `sysfs.rs`), replaced `bollard` with a zero-dep HTTP/1.1 + JSON + multiplexed log client over Unix domain sockets (`unix_http.rs`) with Cgroup v2 fast-path stats, and replaced `tokio` with lightweight `std::thread` + `Condvar` loops and an in-memory 200-entry ring-buffer logger
- **Direct Linux FFI & Hardware Parsers**: Eliminated runtime shell-outs via direct `kill(2)`, `setpriority(2)`, `sethostname(2)`, `sched_getaffinity`/`sched_setaffinity`, `ioprio_get`/`ioprio_set` (`x86_64` & `aarch64`), atomic file writes, binary `utmp`/`logind` session parsing, SMBIOS DSP0134 Type 17 DMI memory table decoding, runtime `dlopen("libnvidia-ml.so.1")` NVML telemetry (with clean `musl` fallback), and `/proc/[pid]/fdinfo` DRM VRAM attribution for AMD/Intel GPUs

### Added
- **Linux Pressure Stall Information (PSI)**: Native `/proc/pressure/{cpu,memory,io}` telemetry (`some`/`full` 10s/60s/300s) integrated into Dashboard diagnostics alerts, CPU, Memory, and Disks tabs
- **Process Cgroup, PSS Accounting, CPU Affinity & I/O Priority**: Added `Unit / Cgroup` column in Processes, `/proc/[pid]/smaps_rollup` PSS/Shared/Private Dirty/Swap metrics in Process Inspector, interactive CPU Affinity bitmask modal (`a`), and `ionice` I/O scheduling priority modal (`i`)
- **Storage Latency, Scheduler & ZRAM Telemetry**: Added `/proc/diskstats` `await_ms` and `busy_pct`, active `/sys/block/*/queue/scheduler`, and `/sys/block/zram*/mm_stat` compression ratios across Disks and Memory tabs
- **Enhanced Network & Socket Inspector**: Added `TxQ/RxQ` socket queues and TCP retransmits, `/proc/net/wireless` Wi-Fi dBm/quality, `/sys/class/net/*/{speed,mtu}`, live `/` socket filtering, and `Enter` jump-to-Process Inspector
- **Systemd `--user` Scope, Accurate Journal Priorities & Boot Blame**: Added rootless `systemctl --user` scope toggle (`u`), structured `journalctl --output=json` `PRIORITY` parsing (`EMERG..DEBUG`), unit file viewer (`v`), and `Boot Blame` subtab with visual startup impact bars
- **Multi-Bootloader (`systemd-boot`) & Live Kernel `sysctl` Editor**: Auto-detects GRUB, `systemd-boot` (`/boot/efi/loader/loader.conf`), or `/etc/kernel/cmdline`, and adds a `Kernel sysctl` subtab in Tab 10 applying live `/proc/sys` changes and persisting atomically to `/etc/sysctl.d/99-puls.conf` via the transactional `u` diff modal
- **Telemetry Snapshot Export & Flight Recorder**: Added headless `puls --snapshot [PATH]` (stdout JSON or `.json`/`.md` file) and in-UI `E` snapshot export, plus `puls --record <FILE.jsonl>` and offline `puls --replay <FILE.jsonl>` with `<`/`>` timeline scrubbing

### Changed
- **Server-Grade TUI Redesign**: Full-black server terminal canvas (`\x1b[40m`), horizontal table header dividers, active tab pill highlight, dedicated high-contrast multi-row gauges, right-aligned Braille chart axes with midpoint ticks, persistent scroll state across all tables, and redesigned multi-panel layouts for Disks, Memory, System Info, Services, and Logs

## [v0.9.4] - 2026-09-20

### Added
- **Multi-Language Expansion (7 Languages)**: Added complete localization and automatic environment detection for English (default), Turkish, French, German, Spanish, Italian, and Russian. Supported runtime cycling with hotkeys (`L` / `l`) and from the settings dialog
- **Granular Settings Modal & Configuration Persistence**: Added an interactive Settings dialog (`F2` / `Shift+S` / `s`) supporting direct configuration of Interface Language, Color Theme, Default Startup Tab, Temperature Units (Celsius / Fahrenheit), Refresh Rate (500ms - 5000ms), and Process Tree View default. Automatically persisted across sessions to `~/.config/puls/config.ini`
- **Terminal Mouse Event Capture**: Full mouse click and scroll support across the TUI. Left click on tab titles to navigate, click the Settings button in the header, and scroll tables, logs, and modal windows using the mouse wheel. Protected with a safe panic hook to ensure terminal state is cleanly restored
- **Hierarchical Process Tree View**: Added parent-child process tree mode (`t` toggle) with branch tree glyphs (`├─`, `└─`) for intuitive hierarchy navigation
- **POSIX Signal Selector & Dynamic Niceness**: Added interactive process signal selector modal (`k` / `F9`) supporting SIGTERM, SIGKILL, SIGHUP, SIGSTOP, SIGCONT, and SIGINT. Added dynamic priority renicing with `[` (increase priority / lower nice) and `]` (decrease priority / raise nice)
- **Extended Process Inspector**: Deep-dive process inspection modal (`Enter`) displaying open file descriptor counts (`/proc/[pid]/fd`), active socket counts, and per-thread metrics with thread CPU utilization (`/proc/[pid]/task`)
- **Filesystem Inodes & Per-Process Disk I/O**: Real-time per-process disk read/write bandwidth calculations (`/proc/[pid]/io`). Partition view now reports inode capacity, usage percentages, and mount flags via `statvfs`
- **Network Sockets & Active Connection Mapping**: Parsed native `/proc/net/tcp`, `/proc/net/udp`, `/proc/net/tcp6`, and `/proc/net/udp6` to track active network sockets, remote endpoints, connection states, and mapped owning PIDs
- **Container Management & Logs**: Added interactive container management in the Containers tab (`s` start, `x` stop, `r` restart, `p` pause) and live container log streaming (`Enter` / `l`). Supported Podman socket detection fallback
- **GPU Extended Telemetry & Throttling Flags**: Added power limit and current power draw, PCIe link generation and width indicators (current vs maximum), fan RPM, and hardware thermal throttling indicators for NVIDIA, AMD, and Intel GPUs
- **Hardware Power & System Administration**: Added battery telemetry (charge percentage, capacity, wattage, health, AC status via `/sys/class/power_supply/`), CPU frequency scaling governors, systemd scheduled timers overview (`systemctl list-timers`), active user login sessions (`who`/`utmp`), and `/var/run/reboot-required` pending reboot detection
- **Multi-Core Scalability & NUMA Node Awareness**: Adaptive grid layouts for systems with up to 128+ logical cores. Parsed NUMA node topologies (`/sys/devices/system/node/`) with per-node core affinity and memory distribution
- **New Color Themes**: Added Dracula, Solarized Dark, and High Contrast themes alongside Default, Dark Blue, and Light (`THEME_COUNT = 6`)
- **Multi-Architecture Release Pipeline**: CI/CD automation for building static MUSL binaries and Debian packages for both `x86_64` (AMD64) and `aarch64` (ARM64) with buildinfo, changes, and SHA256 checksums, builds from now on will be more improved

### Changed
- **No New Dependencies**: All new features implemented natively using standard library interfaces, `/proc`, `/sys`, and core Unix APIs without adding external crates
- **Optimized Tokio Features**: Trimmed Tokio features to only required runtime modules (`rt-multi-thread`, `time`, `sync`, `macros`) reducing binary size
- **Documentation Changes**: Documentation changed to 7 interconnected README files (`README.md`, `README.tr.md`, `README.fr.md`, `README.de.md`, `README.es.md`, `README.it.md`, `README.ru.md`)

## [v0.9.3] - 2026-07-19

### Added
- **Language Support**: Added full Turkish language support

## [v0.9.2] - 2026-06-04

### Added
- **Initialization Telemetry**: Added a `--telemetry` command line option to print startup initialization logs 

### Changed
- **Lazy Loading**: Deferred retrieval of system services, logs, boot history, and GRUB config until their respective tabs are actively opened
- **Fast Journal Queries**: Added the `--boot=0` parameter to journalctl logs command by default to only load log entries from the current boot state, drastically increasing query performance

### Fixed
- **Shortcut Interference**: Protected global TUI keyboard shortcuts (such as `p` for pausing, `t` for theme cycles, etc.) in editing states, allowing typing these characters in the process filter, log filter, and GRUB/System configuration fields

## [v0.9.1] - 2026-05-27

### Added
- **Language Auto-Detection**: PULS now reads `LANG`/`LC_ALL` on launch and automatically selects Turkish or English
- **Interactive Process Filtering**: Press `/` on the Process tab to filter by name in real-time; `Esc` clears the filter
- **Service Log Viewer**: Press `g` on the Services tab to view the last 50 `journald` log lines for the selected service
- **Diagnostics Panel**: Dashboard now highlights system anomalies (high CPU temp, memory pressure, storage critical) inline
- **GPU Dashboard Summary**: GPU utilization and temperature shown directly in the dashboard overview header
- **L1/L2/L3 Cache Info**: CPU tab now shows L1 data/instruction, L2, and L3 cache sizes parsed from `/sys/devices/system/cpu/cpu0/cache/`
- **Transactional GRUB Editor**: Edits are staged in memory; pressing `u` opens a comparison modal showing all pending changes before any write; requires sudo

### Changed
- **Dependency Reduction**: Replaced `users`, `chrono`, `clap`, and `parking_lot` with standard library code and custom Unix FFI helpers
- **Tab Footer Hints**: Footer key indicators now show controls accurate to each active tab
- **Config Column Layout**: Config table columns changed to percentage-based widths for better readability
- **TTY-Safe Symbols**: All Unicode emoji/symbols replaced with ASCII alternatives (`[+]`, `[*]`, `[-]`, `->`, `v`, `^`) for terminal compatibility

### Fixed
- **Docker Tab Navigation**: Up/Down selection and automatic first-row focus now work correctly on the containers tab
- **Number Keys During Edit**: Pressing digit keys while editing a config field no longer switches tabs

## [v0.9.0] - 2026-05-06

### Added
- **CPU Telemetry**: Added hardware metadata parsing for CPU Vendor, Family, L3 Cache, BogoMIPS, and Virtualization status to the CPU tab
- **GPU Tab Refinements**: Restructured the GPU interface to prevent device name truncation and added PCIe link generation/width details
- **Memory Visibility**: Explicitly labeled available memory as "FREE" in the Dashboard System Overview for better clarity

### Changed
- **Aesthetic**: Standardized all history charts (CPU, Memory, GPU) to use high-fidelity Braille "dot" traces with simplified 0%/100% Y-axis labels for a cleaner, professional look
- **Visual Stability**: Fixed GPU chart X-axis to a stable 60-second window, preventing "squashing" as history fills up
- **Rebrand**: The project has been rebranded back to **PULS** from FOSPX SYSMON

### Fixed
- **Core Temperature Mapping**: Fixed core-to-sensor mapping for hyperthreaded systems, ensuring each logical thread reports accurate thermal data
- **GPU Layout**: Fixed overlapping widgets and incorrect indexing in the GPU detail panels

## [v0.8.1] - 2026-04-26

### Added
- **Hardware Limits**: Thermal limit readings added to the Sensors tab directly from `hwmon`
- **GPU Telemetry**: Added Memory Utilization, VRAM Temperature, and Fan RPM readouts for AMD, NVIDIA, and Intel architectures

### Changed
- **Rebrand**: The project was rebranded from PULS to FOSPX SYSMON (Reverted in v0.8.2)
- **Sensors UI**: Renamed the old "Limit" column to "Max Seen" and introduced a new dedicated "Limit" column for actual hardware maximums

### Removed
- **Dependencies Cleaned**: Removed some unnecessary dependencies to reduce binary bloat and improve compile times, but this also means that some planned changes will not be added, sorry :( 

## [v0.8.0] - 2026-02-26

### Added
- **Memory Tab**: Displays Memory Type, Generation, Speed (MT/s), and Temperature, may require sudo
- **Disks Tab**: Added Read and Write rate columns for individual disks
- **GPU Tab**: Restored Memory Clock and added PCIe version/width display

### Fixed
- **NVMe Detection**: Improved detection for NVMe health, power cycles, and temperature
- **AMD GPU Support**: Added more fallback paths for utilization and clock reporting
- **CPU Efficiency**: Normalized load average by core count for accurate efficiency ratings
- **Sensors Tab**: Fixed border color mismatch in dark themes

### Changed
- **CPU Cores Tab**: Fixed layout to 8 columns for better visibility
- **GPU Tab Layout**: Resized graphs to accommodate more hardware details

## [v0.7.1] - 2026-02-23

### Fixed
- **Sensors Tab**: Updated sensors tab to show all sensors correctly
- **CPU Temp N/A Issue**: CPU Temp monitoring now also looks into /sys/class/hwmon/*/name for k10temp, coretemp, k8temp, zenpower
- **Docker Change**: For some reason, to access Docker containers info for monitoring requires PULS ran with "sudo". Until i find a solution to that problem users has Docker containers and wants to monitor them needed to run PULS with "sudo"
- **Color Fix**: Some places used secondary color instead of primary color, all fixed now

## [v0.7.0] - 2026-02-18

### Added
- **Real-Time Sensors**: Temperatures and sensor data refresh in real-time and used on different tabs
- **Disk SMART Data**: NVMe health percentage, power cycle count, and disk type (NVMe/SSD/HDD) shown on Disks tab
- **Sensors Tab Redesign**: Sensors tried to be grouped by category (CPU, GPU, Memory, Disk, Fan, Other) with visual temperature bars
- **CPU Cores**: Enlarged gauges with borders and temperature display in info panel
- **Memory Temperature**: Temperature row added to Memory tab details, not every computer gaves this info so dont expect much
- **Log Detail Modal**: Styled to match service status modal (larger, consistent borders)

### Fixed
- **Docker Compatibility**: Updated bollard to v0.19, fixed legacy client errors for newer Docker APIs
- **AMD GPU Monitoring**: (I hope again) Fixed 0Hz/0Usage on AMD cards with hwmon sensor fallback
- **NVMe Temperature**: Added sysfs hwmon fallback when component label matching fails

## [v0.6.2] - 2026-02-17

### Added
- **Container Logs**: Added a new feature to view Docker container logs directly in the UI (press 'l' in the containers tab)
- **Quick Launch**: Release executable PULS file now opens terminal for itself, result is working like AppImage application but executable way

### Fixes
- **Docker Compatibility**: Updated bollard to v0.19 and refactored codebase to fix legacy client errors and support newer Docker APIs
- **AMD GPU Monitoring**: (I hope) Fixed 0Hz/0Usage reporting on AMD cards by implementing a fallback to hwmon sensors when legacy pp_dpm_* files are missing
- **Build Cleanliness**: Removed unused "add implementation later" code and parameters, resolving compiler warnings and lowering binary size

## [v0.6.1] - 2026-02-08

### Added
- **GPU Memory Monitoring**: Added memory usage tracking and history chart for NVIDIA, AMD, and Intel GPUs
- **AMD GPU Fix**: Robust fallback parsing for AMD GPU utilization to resolve "zeros" reporting issue
- **Debian Packaging**: Support for building `.deb` packages using pre-compiled musl binaries
- **Detailed Resource Info**: Added CPU efficiency, Swap usage, and more detailed system status line

### Changed
- **UI Layout**: Expanded Process list and reduced Container list for better focus on processes
- **Summary Bar**: Increased height to 4 lines and restored borders to Network/Disk I/O sections with sparklines for better visibility
- **Performance**: Optimized system monitoring
- **UI Performance**: Adjusted refresh rate to 30 FPS (33ms) for fixing rendering and data problems

### Fixed
- **Docker**: Resolved "Legacy error" by updating `bollard` dependency to 0.18
- **Service Management**: Fixed issue where stopped services would disappear from the list. Services are now enumerated using `list-unit-files` to ensure all installed services are visible regardless of state

## [v0.6.0] - 2026-01-28

### Added
- **Multi-Vendor GPU Support**: Support for NVIDIA (via `nvidia-smi`), AMD, and Intel GPUs (via `/sys/class/drm`)
- **Multi-GPU Monitoring**: Support for tracking and displaying telemetry for multiple GPUs simultaneously
- **GPU History Visualization**: Real-time utilization history rendered using Braille dot patterns on the dashboard
- **"General" Process Sorting**: New sorting mode that combines CPU and Memory usage for a balanced resource view (Ctrl+G)
- **Service Action Confirmations**: Confirmation dialogs for stopping system services to prevent accidental interruptions
- **Sudo Privilege Detection**: Automatic detection of root privileges with read-only fallback for non-root users

### Fixed
- **Process Kill Logic**: Fixed the `kill` command to correctly target the currently highlighted process in the list
- **Dashboard UI**: Restored missing navigation hints in the footer
- **UI Consistency**: Standardized footer keybindings across all tabs

### Changed
- Refactored GPU monitoring to be more resilient and support multi-vram/multi-core telemetry
- Updated Dashboard layout for better information density
- Improved system service management safety checks

## [v0.5.1] - 2026-01-21

### Added
- **Backwards Compatibility**: Added backwards compatibility, after this update from Debian 10 or Ubuntu 20.04 up to Bleeding Edge Linux distributions can use PULS

## [v0.5.0] - 2026-01-20

### Added
- **Memory Tab**: Added Memory Tab (Key 4) with RAM/Swap usage and breakdown
- **Containers Tab**: Restored Containers Tab (Key =) with graceful handling for inactive Docker services
- **"Detailed CPU Info"**: Added detailed CPU information block (Model, Cores) and usage chart to CPU tab
- **Disk I/O**: Added Disk I/O rates and IOPS metrics to Disks tab

### Fixed
- **Process Logic**: Fixed "0 Running Processes" issue; active processes now tracked correctly
- **UI Layout**: Widened columns for Disk Devices and GPU names to fix text truncation
- **UI Theme**: Updated UI theme for better high-contrast support
- **Shortcuts and Translations**: Standardized tab shortcuts and improved Turkish translations

## [v0.4.0] - 2025-12-30

### Added
- **Turkish**: Added Turkish language support
- **Services**: Added system service editing, watching tool and system logs tool
- **GRUB**: Added GRUB editing tool

### Fixed
- **Stability**: Improved stability
- **MHz Bug**: Corrected CPU Mhz calculation

## [v0.3.0] - 2025-08-19

### Fixed
- **CPU Usage**: Corrected CPU usage calculation per process
- **Smooth UI**: 1-second refresh rate with smooth 60 FPS UI
- **Memory Leaks**: Reduced memory footprint and eliminated memory leaks

## [v0.2.0] - 2025-08-7

### Added
- **Safe Mode**: Added Safe Mode (use --safe)
- **Optimizations**: Added Optimizations

## [v0.1.0] - 2025-08-6

### Added
- **Initial Release**: Initial release of PULS
