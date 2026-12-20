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

pub fn render_ui(f: &mut Frame, state: &mut AppState, is_safe_mode: bool, translator: &Translator) {
    let theme_manager = crate::ui::colors::ThemeManager::from_index(state.current_theme);
    let theme = theme_manager.get_theme();
    let canvas_bg = if state.transparent_background {
        Color::Reset
    } else {
        theme.background
    };
    f.render_widget(
        Block::default().style(Style::default().bg(canvas_bg).fg(theme.text)),
        f.size(),
    );

    let main_layout = create_main_layout(f.size());

    render_tab_bar(
        f,
        state,
        main_layout.tab_area,
        is_safe_mode,
        translator,
        theme,
    );

    render_summary_bar(f, state, main_layout.summary_area, translator, theme);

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
        render_service_status_modal(f, name, status, translator, theme);
    }

    if let Some(pid) = state.pending_kill_pid {
        render_kill_confirmation(f, pid, translator, theme);
    }

    if let Some((pid, name, selected_idx)) = &state.signal_modal {
        render_signal_modal(f, *pid, name, *selected_idx, translator, theme);
    }

    if let Some((action, name)) = &state.pending_service_action {
        render_service_action_confirmation(f, action, name, translator, theme);
    }

    if let Some((action, name, id)) = &state.pending_container_action {
        render_container_action_confirmation(f, action, name, id, translator, theme);
    }

    if let Some((name, id, logs, scroll)) = &state.viewing_container_logs {
        render_container_logs_modal(f, name, id, logs, *scroll, translator, theme);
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
        render_log_details_modal(f, log, translator, theme);
    }

    if state.pending_grub_update_confirmation {
        render_grub_update_modal(f, state, translator, theme);
    }

    if let Some((pid, name, mask, cursor)) = &state.affinity_modal {
        render_affinity_modal(f, *pid, name, mask, *cursor, theme);
    }

    if let Some((pid, name, selected_idx)) = &state.ioprio_modal {
        render_ioprio_modal(f, *pid, name, *selected_idx, theme);
    }

    if state.show_settings_modal {
        render_settings_modal(f, state, translator, theme);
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
}
