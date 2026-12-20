pub mod colors;
pub mod layouts;

use crate::term::{
    prelude::*,
    symbols::Marker,
    widgets::{
        Axis, Block, BorderType, Borders, Cell, Chart, Dataset, Gauge, GraphType, Paragraph, Row,
        Sparkline, Table, Tabs,
    },
};

use crate::language::Translator;
use crate::types::AppState;
use crate::utils::{
    format_count, format_percentage, format_rate, format_size, get_usage_color, truncate_string,
};

pub use layouts::*;

mod modals;
use self::modals::*;
mod chrome;
use self::chrome::*;
mod dashboard;
use self::dashboard::*;
mod processes;
use self::processes::*;
mod cpu;
use self::cpu::*;
mod disks;
use self::disks::*;
mod network;
use self::network::*;
mod containers;
use self::containers::*;
mod gpu;
use self::gpu::*;
mod system_info;
use self::system_info::*;
mod services;
use self::services::*;
mod logs;
use self::logs::*;
mod config_tab;
use self::config_tab::*;
mod memory;
use self::memory::*;
mod sensors;
use self::sensors::*;

fn format_psi_total(us: u64) -> String {
    if us >= 1_000_000 {
        format!("{:.2}s", us as f64 / 1_000_000.0)
    } else if us >= 1_000 {
        format!("{:.1}ms", us as f64 / 1_000.0)
    } else {
        format!("{}us", us)
    }
}

fn inline_bar_spans(filled: usize, total: usize, fill_color: Color) -> Vec<Span<'static>> {
    let filled = filled.min(total);
    let empty = total.saturating_sub(filled);
    let mut spans = Vec::with_capacity(4);
    spans.push(Span::styled("▐", Style::default().fg(Color::DarkGray)));
    if filled > 0 {
        spans.push(Span::styled(
            "█".repeat(filled),
            Style::default().fg(fill_color),
        ));
    }
    if empty > 0 {
        spans.push(Span::styled(
            "░".repeat(empty),
            Style::default().fg(Color::DarkGray),
        ));
    }
    spans.push(Span::styled("▌", Style::default().fg(Color::DarkGray)));
    spans
}

pub(super) fn sort_header(label: &str, active: bool, ascending: bool) -> String {
    if !active {
        label.to_string()
    } else if ascending {
        format!("{} ▲", label)
    } else {
        format!("{} ▼", label)
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn record_table_hit(
    hit_map: &mut crate::types::UiHitMap,
    tab: usize,
    table_id: u8,
    table_area: Rect,
    widths: &[Constraint],
    left_inset: u16,
    header_bottom_margin: u16,
    row_offset: usize,
    data_len: usize,
) {
    if table_area.height < 3 || table_area.width < 4 {
        return;
    }
    let inner_x = table_area.x.saturating_add(1).saturating_add(left_inset);
    let inner_w = table_area
        .width
        .saturating_sub(2)
        .saturating_sub(left_inset);
    let header_row = table_area.y.saturating_add(1);
    let data_start_row = header_row
        .saturating_add(1)
        .saturating_add(header_bottom_margin);
    let data_end_row = table_area.bottom().saturating_sub(1);

    let inner_rect = Rect::new(inner_x, header_row, inner_w, 1);
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(widths)
        .split(inner_rect);
    let col_bounds: Vec<(u16, u16)> = cols.iter().map(|r| (r.x, r.right())).collect();

    hit_map.tables.push(crate::types::TableHitArea {
        tab,
        table_id,
        header_row,
        data_start_row,
        data_end_row,
        left: table_area.x,
        right: table_area.right(),
        col_bounds,
        row_offset,
        data_len,
    });
}

pub fn render_ui(f: &mut Frame, state: &mut AppState, is_safe_mode: bool, translator: &Translator) {
    state.ui_hit_map.clear();
    let theme = crate::ui::colors::ThemeManager::resolve(
        state.current_theme,
        &state.custom_themes,
        state.no_color,
    );
    let theme = &theme;
    let canvas_bg = if state.transparent_background || state.no_color {
        Color::Reset
    } else {
        theme.background
    };
    let area = f.size();
    f.render_widget(
        Block::default().style(Style::default().bg(canvas_bg).fg(theme.text)),
        area,
    );

    if area.width < 40 || area.height < 12 {
        let msg = translator
            .t("ui.too_small")
            .replacen("{}", &area.width.to_string(), 1)
            .replacen("{}", &area.height.to_string(), 1);
        let p = Paragraph::new(msg)
            .alignment(Alignment::Center)
            .style(
                Style::default()
                    .fg(theme.warning)
                    .add_modifier(Modifier::BOLD),
            )
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(theme.border)),
            );
        f.render_widget(p, area);
        return;
    }

    let is_compact = state.compact_mode || area.width < 80 || area.height < 24;
    let show_alert_banner = !state.alerts.active.is_empty() && !state.alert_banner_dismissed;
    state.ui_hit_map.compact = is_compact;
    let main_layout = create_main_layout_full(area, is_compact, show_alert_banner);

    if is_compact {
        render_compact_tab_bar(
            f,
            state,
            main_layout.tab_area,
            is_safe_mode,
            translator,
            theme,
        );
        render_compact_summary_bar(f, state, main_layout.summary_area, translator, theme);
    } else {
        render_tab_bar(
            f,
            state,
            main_layout.tab_area,
            is_safe_mode,
            translator,
            theme,
        );
        render_summary_bar(f, state, main_layout.summary_area, translator, theme);
    }

    if let Some(banner_area) = main_layout.alert_area {
        render_alert_banner(f, state, banner_area, translator, theme);
    }

    match state.active_tab {
        0 => render_dashboard_tab(f, state, main_layout.content_area, translator, theme),
        1 => render_processes_tab(f, state, main_layout.content_area, translator, theme),
        2 => render_cpu_cores_tab(f, state, main_layout.content_area, translator, theme),
        3 => render_memory_tab(f, state, main_layout.content_area, translator, theme),
        4 => render_disks_tab(f, state, main_layout.content_area, translator, theme),
        5 => render_network_tab(
            f,
            state,
            main_layout.content_area,
            is_safe_mode,
            translator,
            theme,
        ),
        6 => render_gpu_tab(
            f,
            state,
            main_layout.content_area,
            is_safe_mode,
            translator,
            theme,
        ),
        7 => render_system_info_tab(f, state, main_layout.content_area, translator, theme),
        8 => render_services_tab(f, state, main_layout.content_area, translator, theme),
        9 => render_logs_tab(f, state, main_layout.content_area, translator, theme),
        10 => render_config_tab(f, state, main_layout.content_area, translator, theme),
        11 => render_containers_tab(f, state, main_layout.content_area, translator, theme),
        12 => render_sensors_tab(f, state, main_layout.content_area, translator, theme),
        _ => {}
    }

    render_footer(f, state, main_layout.footer_area, translator);

    if let Some((name, status)) = &state.service_status_modal {
        render_service_status_modal(f, &mut state.ui_hit_map, name, status, translator, theme);
    }

    if let Some(pid) = state.pending_kill_pid {
        render_kill_confirmation(f, pid, translator, theme);
    }

    if let Some((pid, name, selected_idx)) = &state.signal_modal {
        render_signal_modal(
            f,
            &mut state.ui_hit_map,
            *pid,
            name,
            *selected_idx,
            translator,
            theme,
        );
    }

    if let Some((action, name)) = &state.pending_service_action {
        render_service_action_confirmation(f, action, name, translator, theme);
    }

    if let Some((action, name, id)) = &state.pending_container_action {
        render_container_action_confirmation(f, action, name, id, translator, theme);
    }

    if let Some((name, id, logs, scroll)) = &state.viewing_container_logs {
        render_container_logs_modal(
            f,
            &mut state.ui_hit_map,
            name,
            id,
            logs,
            *scroll,
            translator,
            theme,
        );
    }

    if let Some((idx, new_value)) = &state.pending_config_confirmation {
        if let Some(item) = state.config_items.get(*idx) {
            render_config_confirmation_modal(
                f,
                &item.key,
                &item.value,
                new_value,
                translator,
                theme,
            );
        }
    }

    if let Some(log) = &state.viewing_log {
        render_log_details_modal(f, &mut state.ui_hit_map, log, translator, theme);
    }

    if state.pending_grub_update_confirmation {
        render_grub_update_modal(f, state, translator, theme);
    }

    if let Some((pid, name, mask, cursor)) = &state.affinity_modal {
        render_affinity_modal(f, &mut state.ui_hit_map, *pid, name, mask, *cursor, theme);
    }

    if let Some((pid, name, selected_idx)) = &state.ioprio_modal {
        render_ioprio_modal(f, &mut state.ui_hit_map, *pid, name, *selected_idx, theme);
    }

    if state.show_settings_modal {
        render_settings_modal(f, state, translator, theme);
    }

    if state.show_help_overlay {
        render_help_overlay_modal(f, state, translator, theme);
    }

    if state.show_alerts_modal {
        render_alerts_modal(f, state, translator, theme);
    }

    if state.show_command_palette {
        render_command_palette_modal(f, state, translator, theme);
    }
}

pub fn get_tab_at_column(col: u16, translator: &Translator) -> Option<usize> {
    let tab_keys = [
        "tab.dashboard",
        "tab.process",
        "tab.cpu",
        "tab.memory",
        "tab.disks",
        "tab.network",
        "tab.gpu",
        "tab.system",
        "tab.services",
        "tab.logs",
        "tab.config",
        "tab.containers",
        "tab.sensors",
    ];
    let mut current_x = 1u16;
    for (i, &key) in tab_keys.iter().enumerate() {
        let title = translator.t(key);
        let title_len = title.chars().count() as u16;
        let tab_end = current_x + title_len;
        if col >= current_x && col < tab_end {
            return Some(i);
        }
        current_x = tab_end + 3;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_tab_at_column() {
        let translator = crate::language::Translator::new(crate::language::Language::English);

        assert_eq!(get_tab_at_column(0, &translator), None);

        assert_eq!(get_tab_at_column(1, &translator), Some(0));
        assert_eq!(get_tab_at_column(5, &translator), Some(0));

        assert_eq!(get_tab_at_column(500, &translator), None);
    }

    #[test]
    fn test_localized_ui_keys_all_languages() {
        use crate::language::Language;
        let test_keys = [
            "cpu.overview",
            "cpu.usage_history",
            "cpu.total_usage",
            "cpu.numa_locality",
            "cpu.numa_arch",
            "cpu.detailed_cores",
            "disks.title",
            "disks.mount",
            "disks.device",
            "network.iface",
            "network.active_sockets",
            "containers.title_with_controls",
            "gpu.utilization",
            "gpu.mem_history",
            "system.sessions_title",
            "services.subtab_services",
            "timers.title",
            "logs.filter_title",
            "config.header_key",
            "memory.total_mem",
            "sensors.temperatures",
            "modal.grub_warning",
            "modal.log_details_title",
        ];

        for lang in [
            Language::English,
            Language::Turkish,
            Language::French,
            Language::German,
            Language::Spanish,
            Language::Italian,
            Language::Russian,
        ] {
            let translator = crate::language::Translator::new(lang);
            for key in &test_keys {
                let text = translator.t(key);
                assert!(
                    !text.is_empty(),
                    "Language {:?} returned empty text for key {}",
                    lang,
                    key
                );
                assert_ne!(
                    text, *key,
                    "Language {:?} missing translation for key {}",
                    lang, key
                );
            }
        }
    }

    #[test]
    fn test_render_ui_all_tabs_and_modals() {
        let mut term = crate::term::Terminal::new(Vec::<u8>::new()).unwrap();
        let translator = crate::language::Translator::new(crate::language::Language::English);
        let mut state = AppState::default();
        state.dynamic_data.global_usage.cpu = 45.0;
        state.dynamic_data.global_usage.mem_total = 16 * 1024 * 1024 * 1024;
        state.dynamic_data.global_usage.mem_used = 8 * 1024 * 1024 * 1024;
        state.dynamic_data.global_usage.cpu_history.push_back(45.0);
        state.dynamic_data.global_usage.mem_history.push_back(50.0);
        state.dynamic_data.gpus = Ok(vec![
            crate::types::GpuInfo {
                name: "NVIDIA GeForce RTX 4060 Laptop GPU".to_string(),
                brand: "NVIDIA".to_string(),
                pci_bus_id: Some("0000:01:00.0".to_string()),
                pstate: Some("P0".to_string()),
                temperature: Some(42),
                memory_total: 8 * 1024 * 1024 * 1024,
                memory_used: 512 * 1024 * 1024,
                graphics_clock: 1500,
                max_graphics_clock: Some(3105),
                encoder_utilization: Some(5),
                decoder_utilization: Some(12),
                voltage_mv: Some(850),
                gpu_processes: vec![crate::types::GpuProcessInfo {
                    pid: 1234,
                    name: "blender".to_string(),
                    vram_bytes: 256 * 1024 * 1024,
                    gtt_bytes: 0,
                    kind: "G".to_string(),
                }],
                driver_version: "620.73.04".to_string(),
                ..Default::default()
            },
            crate::types::GpuInfo {
                name: "Intel Alder Lake-P GT1 [UHD Graphics]".to_string(),
                brand: "Intel".to_string(),
                pci_bus_id: Some("0000:00:02.0".to_string()),
                temperature: None,
                gtt_used: Some(128 * 1024 * 1024),
                driver_version: "i915".to_string(),
                ..Default::default()
            },
            crate::types::GpuInfo {
                name: "AMD Radeon RX 7900 XT".to_string(),
                brand: "AMD".to_string(),
                pstate: Some("D3cold".to_string()),
                runtime_suspended: true,
                temperature: None,
                driver_version: "amdgpu".to_string(),
                ..Default::default()
            },
        ]);

        for tab in 0..=12 {
            state.active_tab = tab;
            term.draw(|f| render_ui(f, &mut state, false, &translator))
                .unwrap();
        }
        state.active_tab = 6;
        for idx in 0..3 {
            state.selected_gpu_idx = idx;
            term.draw(|f| render_ui(f, &mut state, false, &translator))
                .unwrap();
        }

        state.show_settings_modal = true;
        term.draw(|f| render_ui(f, &mut state, false, &translator))
            .unwrap();
        assert!(!term.backend_mut().is_empty());
    }

    #[test]
    fn test_phase3_ui_compact_too_small_pins_history_and_modals() {
        let mut term = crate::term::Terminal::new(Vec::<u8>::new()).unwrap();
        let translator = crate::language::Translator::new(crate::language::Language::English);
        let mut state = AppState::default();

        term.draw_at(Rect::new(0, 0, 30, 10), |f| {
            render_ui(f, &mut state, false, &translator)
        })
        .unwrap();
        let too_small_out = String::from_utf8_lossy(term.backend_mut()).to_string();
        assert!(too_small_out.contains("30x10"));
        assert!(!too_small_out.contains("\x1b[40m"));
        assert!(!too_small_out.contains("\x1b[48;2;0;0;0m"));
        term.backend_mut().clear();

        state.pinned_processes.push("sshd".to_string());
        state.pinned_services.push("ssh.service".to_string());
        state
            .dynamic_data
            .processes
            .push(crate::types::ProcessInfo {
                pid: "42".to_string(),
                name: "sshd".to_string(),
                cpu: 2.5,
                mem: 10 * 1024 * 1024,
                disk_read: 0,
                disk_write: 0,
                user: "root".to_string(),
                status: "Running".to_string(),
                parent_pid: None,
                tree_prefix: String::new(),
                nice: 0,
                cgroup_unit: Some("ssh.service".to_string()),
            });
        state.services.push(crate::types::ServiceInfo {
            name: "ssh.service".to_string(),
            status: "active".to_string(),
            enabled: true,
            can_start: true,
            can_stop: true,
        });

        term.draw_at(Rect::new(0, 0, 70, 20), |f| {
            render_ui(f, &mut state, false, &translator)
        })
        .unwrap();
        assert!(state.ui_hit_map.compact);
        let compact_out = String::from_utf8_lossy(term.backend_mut()).to_string();
        assert!(compact_out.contains("sshd"));
        assert!(!compact_out.contains("\x1b[40m"));
        assert!(!compact_out.contains("\x1b[48;2;0;0;0m"));
        term.backend_mut().clear();

        state.active_tab = 1;
        state.selected_pid = Some(crate::types::Pid::from(42u32));
        state.dynamic_data.detailed_process = Some(crate::types::DetailedProcessInfo {
            pid: "42".to_string(),
            name: "sshd".to_string(),
            user: "root".to_string(),
            status: "Running".to_string(),
            cpu_usage: 12.5,
            memory_rss: 16 * 1024 * 1024,
            ..Default::default()
        });
        for i in 0..10 {
            state.process_history.push_sample(
                crate::types::Pid::from(42u32),
                i as f32 * 5.0,
                (10 + i) as u64 * 1024 * 1024,
                i as u64 * 4096,
                60,
            );
        }
        term.draw_at(Rect::new(0, 0, 120, 36), |f| {
            render_ui(f, &mut state, false, &translator)
        })
        .unwrap();
        let detail_out = String::from_utf8_lossy(term.backend_mut()).to_string();
        assert!(detail_out.contains("CPU History"));
        assert!(detail_out.contains("RSS History"));
        assert!(!detail_out.contains("\x1b[40m"));
        term.backend_mut().clear();

        state.show_command_palette = true;
        term.draw_at(Rect::new(0, 0, 100, 30), |f| {
            render_ui(f, &mut state, false, &translator)
        })
        .unwrap();
        let palette_out = String::from_utf8_lossy(term.backend_mut()).to_string();
        assert!(palette_out.contains("Command Palette"));
        assert!(!palette_out.contains("\x1b[40m"));
        term.backend_mut().clear();

        state.show_command_palette = false;
        state.show_help_overlay = true;
        term.draw_at(Rect::new(0, 0, 100, 30), |f| {
            render_ui(f, &mut state, false, &translator)
        })
        .unwrap();
        let help_out = String::from_utf8_lossy(term.backend_mut()).to_string();
        assert!(help_out.contains("Keybindings"));
        assert!(!help_out.contains("\x1b[40m"));
    }

    #[test]
    fn test_phase4_alerts_banner_modal_and_process_markers() {
        let mut term = crate::term::Terminal::new(Vec::<u8>::new()).unwrap();
        let translator = crate::language::Translator::new(crate::language::Language::English);
        let mut state = AppState::default();
        let ev = crate::alerts::AlertEvent {
            timestamp: 1000,
            time_str: "12:00:00".to_string(),
            kind: "cpu".to_string(),
            severity: crate::alerts::AlertSeverity::Critical,
            message: "CPU usage high: 99.0%".to_string(),
            value: "99.0%".to_string(),
        };
        state.alerts.active.push(ev.clone());
        state.alerts.history.push_front(ev);
        state
            .alerts
            .anomalies
            .push(crate::alerts::AnomalyHighlight {
                pid: 42,
                name: "spike_proc".to_string(),
                reason: "CPU +50.0%".to_string(),
            });
        state.alerts.anomalous_pids.insert(42);
        state.alerts.leak_suspects.push(crate::alerts::LeakSuspect {
            pid: 43,
            name: "leak_proc".to_string(),
            initial_rss: 10 * 1024 * 1024,
            current_rss: 50 * 1024 * 1024,
            growth_bytes_per_min: 20 * 1024 * 1024,
            streak: 9,
        });
        state.alerts.leak_pids.insert(43);
        state
            .alerts
            .disk_predictions
            .push(crate::alerts::DiskFullPrediction {
                mount: "/".to_string(),
                used_pct: 88.0,
                bytes_per_sec: 1024.0,
                hours_to_full: 6.5,
            });
        state.alerts.oom_kills.push(crate::alerts::OomKillEvent {
            timestamp: "12:00:01".to_string(),
            pid: Some(99),
            process: "python3".to_string(),
            raw: "Killed process 99 (python3)".to_string(),
        });
        state.alerts.total_fired = 1;

        term.draw_at(Rect::new(0, 0, 120, 36), |f| {
            render_ui(f, &mut state, false, &translator)
        })
        .unwrap();
        let dash_out = String::from_utf8_lossy(term.backend_mut()).to_string();
        assert!(dash_out.contains("CPU usage high"));
        assert!(!dash_out.contains("\x1b[40m"));
        assert!(!dash_out.contains("\x1b[48;2;0;0;0m"));
        term.backend_mut().clear();

        state.active_tab = 1;
        state.dynamic_data.processes = vec![
            crate::types::ProcessInfo {
                pid: "42".to_string(),
                name: "spike_proc".to_string(),
                cpu: 60.0,
                mem: 10 * 1024 * 1024,
                disk_read: 0,
                disk_write: 0,
                user: "root".to_string(),
                status: "Running".to_string(),
                parent_pid: None,
                tree_prefix: String::new(),
                nice: 0,
                cgroup_unit: None,
            },
            crate::types::ProcessInfo {
                pid: "43".to_string(),
                name: "leak_proc".to_string(),
                cpu: 1.0,
                mem: 50 * 1024 * 1024,
                disk_read: 0,
                disk_write: 0,
                user: "root".to_string(),
                status: "Running".to_string(),
                parent_pid: None,
                tree_prefix: String::new(),
                nice: 0,
                cgroup_unit: None,
            },
        ];
        term.draw_at(Rect::new(0, 0, 120, 36), |f| {
            render_ui(f, &mut state, false, &translator)
        })
        .unwrap();
        let proc_out = String::from_utf8_lossy(term.backend_mut()).to_string();
        assert!(proc_out.contains("! spike_proc"));
        assert!(proc_out.contains("↗ leak_proc"));
        term.backend_mut().clear();

        state.show_alerts_modal = true;
        term.draw_at(Rect::new(0, 0, 120, 36), |f| {
            render_ui(f, &mut state, false, &translator)
        })
        .unwrap();
        let modal_out = String::from_utf8_lossy(term.backend_mut()).to_string();
        assert!(modal_out.contains("Alerts & Anomaly History"));
        assert!(modal_out.contains("python3"));
        assert!(modal_out.contains("leak_proc"));
        assert!(!modal_out.contains("\x1b[40m"));
        assert!(!modal_out.contains("\x1b[48;2;0;0;0m"));
    }
}
