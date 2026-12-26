use super::*;

pub(super) fn render_affinity_modal(
    f: &mut Frame,
    hit_map: &mut crate::types::UiHitMap,
    pid: crate::types::Pid,
    name: &str,
    mask: &[bool],
    cursor: usize,
    theme: &crate::ui::colors::ColorScheme,
) {
    let area = f.size();
    let cols = 8usize;
    let rows_needed = mask.len().div_ceil(cols);
    let modal_h = (rows_needed as u16 + 6)
        .min(area.height.saturating_sub(2))
        .max(8);
    let modal_w = 68u16.min(area.width.saturating_sub(2));
    let popup = Rect {
        x: area.width.saturating_sub(modal_w) / 2,
        y: area.height.saturating_sub(modal_h) / 2,
        width: modal_w,
        height: modal_h,
    };

    f.render_widget(crate::term::widgets::Clear, popup);

    let mut lines = vec![
        Line::from(Span::styled(
            format!(" Target: {} (PID {})", name, pid),
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
    ];

    for r in 0..rows_needed {
        let mut spans = Vec::new();
        spans.push(Span::raw(" "));
        for c in 0..cols {
            let idx = r * cols + c;
            if idx >= mask.len() {
                break;
            }
            let mark = if mask[idx] { "x" } else { " " };
            let label = format!("[{}]C{:<2} ", mark, idx);
            let style = if idx == cursor {
                Style::default()
                    .fg(theme.highlight)
                    .add_modifier(Modifier::BOLD | Modifier::REVERSED)
            } else if mask[idx] {
                Style::default().fg(theme.success)
            } else {
                Style::default().fg(theme.text_secondary)
            };
            spans.push(Span::styled(label, style));
        }
        lines.push(Line::from(spans));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        " [Arrows] Move  [Space] Toggle  [a] All/None  [Enter] Apply  [Esc] Cancel",
        Style::default().fg(theme.text_secondary),
    )));

    let p = Paragraph::new(lines).block(
        Block::default()
            .title(" CPU Affinity Mask ")
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.highlight)),
    );
    f.render_widget(p, popup);
    hit_map.modal = Some(crate::types::ModalHitArea {
        kind: crate::types::ModalHitKind::Affinity,
        x: popup.x,
        y: popup.y,
        width: popup.width,
        height: popup.height,
        list_start_row: popup.y.saturating_add(3),
        row_step: 1,
        item_count: mask.len(),
        scroll_offset: 0,
    });
}

pub(super) fn render_ioprio_modal(
    f: &mut Frame,
    hit_map: &mut crate::types::UiHitMap,
    pid: crate::types::Pid,
    name: &str,
    selected_idx: usize,
    theme: &crate::ui::colors::ColorScheme,
) {
    let area = f.size();
    let presets = crate::types::IO_PRIORITY_PRESETS;
    let modal_h = (presets.len() as u16 + 6).min(area.height.saturating_sub(2));
    let modal_w = 68u16.min(area.width.saturating_sub(2));
    let popup = Rect {
        x: area.width.saturating_sub(modal_w) / 2,
        y: area.height.saturating_sub(modal_h) / 2,
        width: modal_w,
        height: modal_h,
    };

    f.render_widget(crate::term::widgets::Clear, popup);

    let mut lines = vec![
        Line::from(Span::styled(
            format!(" Target: {} (PID {})", name, pid),
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
    ];

    for (i, preset) in presets.iter().enumerate() {
        let style = if i == selected_idx {
            Style::default()
                .fg(theme.highlight)
                .add_modifier(Modifier::BOLD | Modifier::REVERSED)
        } else {
            Style::default().fg(theme.text)
        };
        lines.push(Line::from(Span::styled(
            format!(" {:<28} - {}", preset.label, preset.desc),
            style,
        )));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        " [Up/Down] Select  [Enter] Apply  [Esc] Cancel",
        Style::default().fg(theme.text_secondary),
    )));

    let p = Paragraph::new(lines).block(
        Block::default()
            .title(" I/O Scheduling Priority ")
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.highlight)),
    );
    f.render_widget(p, popup);
    hit_map.modal = Some(crate::types::ModalHitArea {
        kind: crate::types::ModalHitKind::Ioprio,
        x: popup.x,
        y: popup.y,
        width: popup.width,
        height: popup.height,
        list_start_row: popup.y.saturating_add(3),
        row_step: 1,
        item_count: presets.len(),
        scroll_offset: 0,
    });
}

pub(super) fn render_service_status_modal(
    f: &mut Frame,
    hit_map: &mut crate::types::UiHitMap,
    name: &str,
    status: &str,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let area = f.size();
    let popup_area = Rect {
        x: area.width / 10,
        y: area.height / 10,
        width: area.width * 8 / 10,
        height: area.height * 8 / 10,
    };

    f.render_widget(crate::term::widgets::Clear, popup_area);

    let block = Block::default()
        .title(translator.t("modal.status_title").replace("{}", name))
        .borders(Borders::ALL)
        .border_type(crate::term::widgets::BorderType::Rounded)
        .border_style(Style::default().fg(theme.highlight));

    let paragraph = Paragraph::new(status)
        .block(block)
        .style(Style::default().fg(theme.text))
        .wrap(crate::term::widgets::Wrap { trim: false });

    f.render_widget(paragraph, popup_area);
    hit_map.modal = Some(crate::types::ModalHitArea {
        kind: crate::types::ModalHitKind::Viewer,
        x: popup_area.x,
        y: popup_area.y,
        width: popup_area.width,
        height: popup_area.height,
        list_start_row: popup_area.y,
        row_step: 1,
        item_count: 0,
        scroll_offset: 0,
    });
}

pub(super) fn render_kill_confirmation(
    f: &mut Frame,
    pid: crate::types::Pid,
    dry_run: bool,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let area = f.size();
    let width = 68.min(area.width.saturating_sub(4));
    let popup_area = Rect {
        x: (area.width.saturating_sub(width)) / 2,
        y: area.height / 2 - 4,
        width,
        height: 8,
    };

    f.render_widget(crate::term::widgets::Clear, popup_area);

    let title = if dry_run {
        format!(" [DRY-RUN] {} ", translator.t("modal.kill_title"))
    } else {
        translator.t("modal.kill_title")
    };
    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(crate::term::widgets::BorderType::Rounded)
        .border_style(Style::default().fg(theme.warning));

    let body = translator
        .t("modal.kill_confirm")
        .replace("{}", &pid.to_string())
        .replace("\\n", "\n");
    let impact = crate::admin::signal_impact_summary(9, 1);
    let text = if dry_run {
        format!(
            "{}\n\nImpact: {}\n[DRY-RUN] No signal will be sent.",
            body, impact
        )
    } else {
        format!("{}\n\nImpact: {}", body, impact)
    };
    let paragraph = Paragraph::new(text)
        .block(block)
        .style(Style::default().fg(theme.text))
        .alignment(Alignment::Center)
        .wrap(crate::term::widgets::Wrap { trim: false });

    f.render_widget(paragraph, popup_area);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_signal_modal(
    f: &mut Frame,
    hit_map: &mut crate::types::UiHitMap,
    pid: crate::types::Pid,
    name: &str,
    selected_idx: usize,
    batch_count: usize,
    dry_run: bool,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let area = f.size();
    let width = 72.min(area.width.saturating_sub(4));
    let height = 16.min(area.height.saturating_sub(2));
    let popup_area = Rect {
        x: (area.width.saturating_sub(width)) / 2,
        y: (area.height.saturating_sub(height)) / 2,
        width,
        height,
    };

    f.render_widget(crate::term::widgets::Clear, popup_area);

    let signals = crate::types::POSIX_SIGNALS;
    let mut lines = Vec::new();
    let target_text = translator
        .t("modal.signal_target")
        .replace("{}", name)
        .replacen("{}", &pid.to_string(), 1);
    lines.push(Line::from(vec![Span::styled(
        if dry_run {
            format!("[DRY-RUN] {}", target_text)
        } else {
            target_text
        },
        Style::default()
            .fg(theme.highlight)
            .add_modifier(Modifier::BOLD),
    )]));
    lines.push(Line::from(vec![Span::styled(
        translator.t("modal.signal_help"),
        Style::default().fg(theme.text_secondary),
    )]));
    lines.push(Line::from(""));

    for (i, sig) in signals.iter().enumerate() {
        let is_selected = i == selected_idx;
        let prefix = if is_selected { " >> " } else { "    " };
        let style = if is_selected {
            Style::default()
                .fg(theme.highlight)
                .bg(theme.border)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.text)
        };
        let sig_desc = match sig.name {
            "SIGTERM" => translator.t("sig.term"),
            "SIGKILL" => translator.t("sig.kill"),
            "SIGHUP" => translator.t("sig.hup"),
            "SIGSTOP" => translator.t("sig.stop"),
            "SIGCONT" => translator.t("sig.cont"),
            "SIGINT" => translator.t("sig.int"),
            _ => sig.desc.to_string(),
        };
        lines.push(Line::from(vec![
            Span::styled(format!("{:<17} ", format!("{}{}", prefix, sig.name)), style),
            Span::styled(
                format!("- {}", sig_desc),
                if is_selected {
                    style
                } else {
                    Style::default().fg(theme.text_secondary)
                },
            ),
        ]));
    }

    let sel_sig = signals.get(selected_idx).map(|s| s.num).unwrap_or(15);
    let target_count = if batch_count > 1 { batch_count } else { 1 };
    lines.push(Line::from(""));
    lines.push(Line::from(vec![Span::styled(
        format!(
            "Impact: {}",
            crate::admin::signal_impact_summary(sel_sig, target_count)
        ),
        Style::default().fg(theme.warning),
    )]));

    let block = Block::default()
        .title(format!(
            " {}{}: {} ",
            if dry_run { "[DRY-RUN] " } else { "[*] " },
            translator.t("modal.signal_title"),
            pid
        ))
        .borders(Borders::ALL)
        .border_type(crate::term::widgets::BorderType::Rounded)
        .border_style(
            Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::BOLD),
        );

    let paragraph = Paragraph::new(lines).block(block);
    f.render_widget(paragraph, popup_area);
    hit_map.modal = Some(crate::types::ModalHitArea {
        kind: crate::types::ModalHitKind::Signal,
        x: popup_area.x,
        y: popup_area.y,
        width: popup_area.width,
        height: popup_area.height,
        list_start_row: popup_area.y.saturating_add(4),
        row_step: 1,
        item_count: signals.len(),
        scroll_offset: 0,
    });
}

pub(super) fn render_service_action_confirmation(
    f: &mut Frame,
    action: &str,
    name: &str,
    user_scope: bool,
    dry_run: bool,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let area = f.size();
    let width = 72.min(area.width.saturating_sub(4));
    let popup_area = Rect {
        x: (area.width.saturating_sub(width)) / 2,
        y: area.height / 2 - 4,
        width,
        height: 8,
    };

    f.render_widget(crate::term::widgets::Clear, popup_area);

    let action_key = match action.to_lowercase().as_str() {
        "start" => "action.start",
        "stop" => "action.stop",
        "restart" => "action.restart",
        "reload" => "action.reload",
        "enable" => "action.enable",
        "disable" => "action.disable",
        _ => "",
    };
    let action_display = if !action_key.is_empty() {
        translator.t(action_key)
    } else {
        action.to_string()
    };

    let base_title = translator
        .t("modal.service_title")
        .replace("{}", &action_display.to_uppercase());
    let title = if dry_run {
        format!(" [DRY-RUN] {} ", base_title.trim())
    } else {
        base_title
    };
    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(crate::term::widgets::BorderType::Rounded)
        .border_style(Style::default().fg(theme.warning));

    let body = translator
        .t("modal.service_confirm")
        .replace("{}", &action_display)
        .replacen("{}", name, 1)
        .replace("\\n", "\n");
    let impact = crate::admin::service_impact_summary(action, name, user_scope);
    let text = if dry_run {
        format!(
            "{}\n\nImpact: {}\n[DRY-RUN] No service command will run.",
            body, impact
        )
    } else {
        format!("{}\n\nImpact: {}", body, impact)
    };
    let paragraph = Paragraph::new(text)
        .block(block)
        .style(Style::default().fg(theme.text))
        .alignment(Alignment::Center)
        .wrap(crate::term::widgets::Wrap { trim: false });

    f.render_widget(paragraph, popup_area);
}

pub(super) fn render_container_action_confirmation(
    f: &mut Frame,
    action: &str,
    name: &str,
    id: &str,
    dry_run: bool,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let area = f.size();
    let width = 72.min(area.width.saturating_sub(4));
    let popup_area = Rect {
        x: (area.width.saturating_sub(width)) / 2,
        y: area.height / 2 - 4,
        width,
        height: 9,
    };

    f.render_widget(crate::term::widgets::Clear, popup_area);

    let action_key = match action.to_lowercase().as_str() {
        "start" => "action.start",
        "stop" => "action.stop",
        "restart" => "action.restart",
        _ => "",
    };
    let action_display = if !action_key.is_empty() {
        translator.t(action_key)
    } else {
        action.to_string()
    };

    let base_title = translator
        .t("modal.container_title")
        .replace("{}", &action_display.to_uppercase());
    let title = if dry_run {
        format!(" [DRY-RUN] {} ", base_title.trim())
    } else {
        base_title
    };
    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(crate::term::widgets::BorderType::Rounded)
        .border_style(Style::default().fg(theme.warning));

    let body = translator
        .t("modal.container_confirm")
        .replace("{}", &action_display.to_uppercase())
        .replacen("{}", name, 1)
        .replacen("{}", id, 1)
        .replace("\\n", "\n");
    let impact = crate::admin::container_impact_summary(action, name, id);
    let text = if dry_run {
        format!(
            "{}\n\nImpact: {}\n[DRY-RUN] No container action will run.",
            body, impact
        )
    } else {
        format!("{}\n\nImpact: {}", body, impact)
    };
    let paragraph = Paragraph::new(text)
        .block(block)
        .style(Style::default().fg(theme.text))
        .alignment(Alignment::Center)
        .wrap(crate::term::widgets::Wrap { trim: false });

    f.render_widget(paragraph, popup_area);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_container_logs_modal(
    f: &mut Frame,
    hit_map: &mut crate::types::UiHitMap,
    name: &str,
    id: &str,
    logs: &[String],
    scroll: usize,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let area = f.size();
    let popup_area = Rect {
        x: area.width / 10,
        y: area.height / 10,
        width: area.width * 8 / 10,
        height: area.height * 8 / 10,
    };

    f.render_widget(crate::term::widgets::Clear, popup_area);

    let title_text = format!(
        " {} ",
        translator
            .t("modal.container_logs_title")
            .replace("{}", name)
            .replacen("{}", id, 1)
    );
    let block = Block::default()
        .title(title_text)
        .title(
            crate::term::widgets::block::Title::from(" [↑/↓/PgUp/PgDn] Scroll ")
                .alignment(Alignment::Right),
        )
        .borders(Borders::ALL)
        .border_type(crate::term::widgets::BorderType::Rounded)
        .border_style(Style::default().fg(theme.highlight));

    let inner_area = block.inner(popup_area);
    let visible_height = inner_area.height as usize;
    let total_lines = logs.len();

    let display_text = if logs.is_empty() {
        translator.t("msg.no_logs")
    } else {
        let max_scroll = total_lines.saturating_sub(visible_height);
        let effective_scroll = scroll.min(max_scroll);
        let slice = &logs[effective_scroll..];
        slice.join("\n")
    };

    let paragraph = Paragraph::new(display_text)
        .block(block)
        .style(Style::default().fg(theme.text))
        .wrap(crate::term::widgets::Wrap { trim: false });

    f.render_widget(paragraph, popup_area);
    hit_map.modal = Some(crate::types::ModalHitArea {
        kind: crate::types::ModalHitKind::Viewer,
        x: popup_area.x,
        y: popup_area.y,
        width: popup_area.width,
        height: popup_area.height,
        list_start_row: popup_area.y,
        row_step: 1,
        item_count: total_lines,
        scroll_offset: scroll,
    });
}

pub(super) fn render_settings_modal(
    f: &mut Frame,
    state: &mut AppState,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let area = f.size();
    let width = 70.min(area.width.saturating_sub(4));
    let height = 22.min(area.height.saturating_sub(2));
    let popup_area = Rect {
        x: (area.width.saturating_sub(width)) / 2,
        y: (area.height.saturating_sub(height)) / 2,
        width,
        height,
    };

    f.render_widget(crate::term::widgets::Clear, popup_area);

    let items = [
        translator.t("settings.refresh_interval"),
        translator.t("settings.temp_units"),
        translator.t("settings.active_theme"),
        translator.t("settings.default_tab"),
        translator.t("settings.process_hierarchy"),
        translator.t("settings.interface_language"),
        translator.t("settings.transparent_bg"),
        translator.t("settings.compact_mode"),
        translator.t("settings.dry_run"),
    ];

    let mut lines = Vec::new();
    lines.push(Line::from(vec![Span::styled(
        translator.t("settings.auto_save"),
        Style::default().fg(theme.text_secondary),
    )]));
    lines.push(Line::raw(""));

    let refresh_options = [500, 1000, 2000, 5000];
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
        "tab.cgroups",
    ];
    let tab_num_prefixes = [
        "1:", "2:", "3:", "4:", "5:", "6:", "7:", "8:", "9:", "0:", "-:", "=:", "+:", "\\:",
    ];

    for (idx, item_name) in items.iter().enumerate() {
        let is_selected = idx == state.settings_selected_idx;
        let prefix = if is_selected { " >> " } else { "    " };

        let val_str = match idx {
            0 => {
                let cur = state.refresh_rate_ms;
                let formatted: Vec<String> = refresh_options
                    .iter()
                    .map(|&r| {
                        if r == cur {
                            format!("<{}ms>", r)
                        } else {
                            format!(" {}ms ", r)
                        }
                    })
                    .collect();
                formatted.join(" ")
            }
            1 => {
                if state.temp_unit_fahrenheit {
                    "[ Celsius (°C) ]   < Fahrenheit (°F) >".to_string()
                } else {
                    "< Celsius (°C) >   [ Fahrenheit (°F) ]".to_string()
                }
            }
            2 => {
                let total = (crate::ui::colors::THEME_COUNT + state.custom_themes.len()).max(1);
                let name = crate::ui::colors::ThemeManager::theme_name_with_custom(
                    state.current_theme,
                    &state.custom_themes,
                );
                format!(
                    "< {} > ({}/{})",
                    name,
                    (state.current_theme % total) + 1,
                    total
                )
            }
            3 => {
                let prefix_str = tab_num_prefixes
                    .get(state.default_tab)
                    .copied()
                    .unwrap_or("1:");
                let key_str = tab_keys
                    .get(state.default_tab)
                    .copied()
                    .unwrap_or("tab.dashboard");
                let tab_name = format!("{}{}", prefix_str, translator.t(key_str));
                format!("< {} >", tab_name)
            }
            4 => {
                if state.process_tree_mode {
                    format!(
                        "< {} (t) >   [ {} ]",
                        translator.t("settings.tree_hierarchy"),
                        translator.t("settings.flat_list")
                    )
                } else {
                    format!(
                        "[ {} ]   < {} (t) >",
                        translator.t("settings.tree_hierarchy"),
                        translator.t("settings.flat_list")
                    )
                }
            }
            5 => {
                let cur_name = state.language.name();
                let cur_idx = match state.language {
                    crate::language::Language::English => 1,
                    crate::language::Language::Turkish => 2,
                    crate::language::Language::French => 3,
                    crate::language::Language::German => 4,
                    crate::language::Language::Spanish => 5,
                    crate::language::Language::Italian => 6,
                    crate::language::Language::Russian => 7,
                };
                format!("< {} > ({}/7)", cur_name, cur_idx)
            }
            6 => {
                if state.transparent_background {
                    "< ON >  [ OFF ]".to_string()
                } else {
                    "[ ON ]  < OFF >".to_string()
                }
            }
            7 => {
                if state.compact_mode {
                    "< ON >  [ OFF ]".to_string()
                } else {
                    "[ ON ]  < OFF >".to_string()
                }
            }
            8 => {
                if state.dry_run {
                    "< ON >  [ OFF ]".to_string()
                } else {
                    "[ ON ]  < OFF >".to_string()
                }
            }
            _ => String::new(),
        };

        let label_style = if is_selected {
            Style::default()
                .fg(theme.highlight)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.text)
        };

        let val_style = if is_selected {
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.text_secondary)
        };

        lines.push(Line::from(vec![
            Span::styled(format!("{}{:<22}: ", prefix, item_name), label_style),
            Span::styled(val_str, val_style),
        ]));
        lines.push(Line::raw(""));
    }

    lines.push(Line::from(vec![Span::styled(
        translator.t("settings.help"),
        Style::default()
            .fg(theme.primary)
            .add_modifier(Modifier::BOLD),
    )]));

    let block = Block::default()
        .title(format!(" [*] {} ", translator.t("settings.title")))
        .borders(Borders::ALL)
        .border_type(crate::term::widgets::BorderType::Rounded)
        .border_style(
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        );

    let paragraph = Paragraph::new(lines).block(block);
    f.render_widget(paragraph, popup_area);
    state.ui_hit_map.modal = Some(crate::types::ModalHitArea {
        kind: crate::types::ModalHitKind::Settings,
        x: popup_area.x,
        y: popup_area.y,
        width: popup_area.width,
        height: popup_area.height,
        list_start_row: popup_area.y.saturating_add(3),
        row_step: 2,
        item_count: 8,
        scroll_offset: 0,
    });
}

pub(super) fn render_command_palette_modal(
    f: &mut Frame,
    state: &mut AppState,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let area = f.size();
    let width = 72u16.min(area.width.saturating_sub(4));
    let height = 20u16.min(area.height.saturating_sub(2));
    let popup_area = Rect {
        x: (area.width.saturating_sub(width)) / 2,
        y: (area.height.saturating_sub(height)) / 2,
        width,
        height,
    };

    f.render_widget(crate::term::widgets::Clear, popup_area);

    let items = crate::palette::filter_palette_items(
        crate::palette::build_palette_items(state, translator),
        &state.palette_query,
    );
    let visible = height.saturating_sub(5).max(1) as usize;
    let total = items.len();
    let sel = if total == 0 {
        0
    } else {
        state.palette_selected_idx.min(total - 1)
    };
    state.palette_selected_idx = sel;
    let scroll_offset = if sel >= visible { sel + 1 - visible } else { 0 };

    let mut lines = Vec::new();
    lines.push(Line::from(vec![
        Span::styled(
            " > ",
            Style::default()
                .fg(theme.highlight)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("{}█", state.palette_query),
            Style::default().fg(theme.text).add_modifier(Modifier::BOLD),
        ),
    ]));
    lines.push(Line::from(Span::styled(
        "─".repeat(width.saturating_sub(2) as usize),
        Style::default().fg(theme.border),
    )));

    if items.is_empty() {
        lines.push(Line::from(Span::styled(
            format!("  {}", translator.t("palette.empty")),
            Style::default().fg(theme.text_secondary),
        )));
    } else {
        for (rel, item) in items.iter().skip(scroll_offset).take(visible).enumerate() {
            let idx = scroll_offset + rel;
            let is_sel = idx == sel;
            let style = if is_sel {
                Style::default()
                    .fg(theme.highlight)
                    .bg(theme.border)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.text)
            };
            let cat_style = if is_sel {
                style
            } else {
                Style::default().fg(theme.primary)
            };
            let hint_style = if is_sel {
                style
            } else {
                Style::default().fg(theme.text_secondary)
            };
            let max_label = width.saturating_sub(24) as usize;
            lines.push(Line::from(vec![
                Span::styled(if is_sel { " >> " } else { "    " }, style),
                Span::styled(format!("[{:<7}] ", item.category), cat_style),
                Span::styled(
                    format!(
                        "{:<w$} ",
                        truncate_string(&item.label, max_label),
                        w = max_label
                    ),
                    style,
                ),
                Span::styled(item.hint.clone(), hint_style),
            ]));
        }
    }

    lines.push(Line::from(Span::styled(
        format!(" {}", translator.t("palette.hint")),
        Style::default().fg(theme.text_secondary),
    )));

    let block = Block::default()
        .title(format!(" {} ", translator.t("palette.title")))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(
            Style::default()
                .fg(theme.highlight)
                .add_modifier(Modifier::BOLD),
        );
    f.render_widget(Paragraph::new(lines).block(block), popup_area);

    state.ui_hit_map.modal = Some(crate::types::ModalHitArea {
        kind: crate::types::ModalHitKind::Palette,
        x: popup_area.x,
        y: popup_area.y,
        width: popup_area.width,
        height: popup_area.height,
        list_start_row: popup_area.y.saturating_add(3),
        row_step: 1,
        item_count: total,
        scroll_offset,
    });
}

pub(super) fn render_help_overlay_modal(
    f: &mut Frame,
    state: &mut AppState,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let area = f.size();
    let width = 78u16.min(area.width.saturating_sub(4));
    let height = 28u16.min(area.height.saturating_sub(2));
    let popup_area = Rect {
        x: (area.width.saturating_sub(width)) / 2,
        y: (area.height.saturating_sub(height)) / 2,
        width,
        height,
    };

    f.render_widget(crate::term::widgets::Clear, popup_area);

    let mut all_lines = Vec::new();
    for (section, entries) in state.keymap.help_sections() {
        all_lines.push(Line::from(Span::styled(
            format!(" ══ {} ══", section),
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        )));
        for (key_label, desc) in entries {
            all_lines.push(Line::from(vec![
                Span::styled(
                    format!("   {:<22}", key_label),
                    Style::default()
                        .fg(theme.highlight)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(desc, Style::default().fg(theme.text)),
            ]));
        }
        all_lines.push(Line::raw(""));
    }

    let visible = height.saturating_sub(3).max(1) as usize;
    let max_scroll = all_lines.len().saturating_sub(visible);
    let scroll = state.help_scroll.min(max_scroll);
    state.help_scroll = scroll;
    let shown: Vec<Line<'_>> = all_lines.into_iter().skip(scroll).take(visible).collect();

    let block = Block::default()
        .title(format!(" {} ", translator.t("help_overlay.title")))
        .title(
            crate::term::widgets::block::Title::from(format!(
                " {} ",
                translator.t("help_overlay.hint")
            ))
            .alignment(Alignment::Right),
        )
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        );
    f.render_widget(Paragraph::new(shown).block(block), popup_area);

    state.ui_hit_map.modal = Some(crate::types::ModalHitArea {
        kind: crate::types::ModalHitKind::Help,
        x: popup_area.x,
        y: popup_area.y,
        width: popup_area.width,
        height: popup_area.height,
        list_start_row: popup_area.y.saturating_add(1),
        row_step: 1,
        item_count: 0,
        scroll_offset: scroll,
    });
}

pub(super) fn render_alerts_modal(
    f: &mut Frame,
    state: &mut AppState,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let area = f.size();
    let width = 88u16.min(area.width.saturating_sub(4)).max(36);
    let height = 26u16.min(area.height.saturating_sub(2)).max(10);
    let popup = Rect {
        x: (area.width.saturating_sub(width)) / 2,
        y: (area.height.saturating_sub(height)) / 2,
        width,
        height,
    };

    f.render_widget(crate::term::widgets::Clear, popup);

    let mut all_lines = Vec::new();
    let alerts = &state.alerts;

    if !alerts.active.is_empty() {
        all_lines.push(Line::from(Span::styled(
            format!(
                " ══ {} ({}) ══",
                translator.t("alerts.section_active"),
                alerts.active.len()
            ),
            Style::default()
                .fg(theme.error)
                .add_modifier(Modifier::BOLD),
        )));
        for ev in &alerts.active {
            let color = match ev.severity {
                crate::alerts::AlertSeverity::Critical => theme.error,
                crate::alerts::AlertSeverity::Warning => theme.warning,
                crate::alerts::AlertSeverity::Info => theme.info,
            };
            all_lines.push(Line::from(vec![
                Span::styled(
                    format!("  [{}] [{}] ", ev.time_str, ev.severity.as_str()),
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                ),
                Span::styled(ev.message.clone(), Style::default().fg(theme.text)),
            ]));
        }
        all_lines.push(Line::from(""));
    }

    if !alerts.oom_kills.is_empty() {
        all_lines.push(Line::from(Span::styled(
            format!(
                " ══ {} ({}) ══",
                translator.t("alerts.section_oom"),
                alerts.oom_kills.len()
            ),
            Style::default()
                .fg(theme.error)
                .add_modifier(Modifier::BOLD),
        )));
        for oom in alerts.oom_kills.iter().take(10) {
            let pid_str = oom
                .pid
                .map(|p| format!("PID {}", p))
                .unwrap_or_else(|| "PID ?".to_string());
            all_lines.push(Line::from(Span::styled(
                format!("  [{}] {} ({})", oom.timestamp, oom.process, pid_str),
                Style::default().fg(theme.error),
            )));
        }
        all_lines.push(Line::from(""));
    }

    if !alerts.anomalies.is_empty() {
        all_lines.push(Line::from(Span::styled(
            format!(
                " ══ {} ({}) ══",
                translator.t("alerts.section_anomalies"),
                alerts.anomalies.len()
            ),
            Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::BOLD),
        )));
        for a in alerts.anomalies.iter().take(10) {
            all_lines.push(Line::from(Span::styled(
                format!("  ! {} (PID {}): {}", a.name, a.pid, a.reason),
                Style::default().fg(theme.warning),
            )));
        }
        all_lines.push(Line::from(""));
    }

    if !alerts.leak_suspects.is_empty() {
        all_lines.push(Line::from(Span::styled(
            format!(
                " ══ {} ({}) ══",
                translator.t("alerts.section_leaks"),
                alerts.leak_suspects.len()
            ),
            Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::BOLD),
        )));
        for l in alerts.leak_suspects.iter().take(10) {
            all_lines.push(Line::from(Span::styled(
                format!(
                    "  ↗ {} (PID {}): {} -> {} (+{}/m, streak {})",
                    l.name,
                    l.pid,
                    format_size(l.initial_rss),
                    format_size(l.current_rss),
                    format_size(l.growth_bytes_per_min),
                    l.streak
                ),
                Style::default().fg(theme.warning),
            )));
        }
        all_lines.push(Line::from(""));
    }

    if !alerts.disk_predictions.is_empty() {
        all_lines.push(Line::from(Span::styled(
            format!(
                " ══ {} ({}) ══",
                translator.t("alerts.section_disk_eta"),
                alerts.disk_predictions.len()
            ),
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        )));
        for d in alerts.disk_predictions.iter().take(10) {
            all_lines.push(Line::from(Span::styled(
                format!(
                    "  {} ({:.1}%): +{}/s | ETA {}",
                    d.mount,
                    d.used_pct,
                    format_size(d.bytes_per_sec as u64),
                    crate::alerts::format_eta_hours(d.hours_to_full)
                ),
                Style::default().fg(if d.hours_to_full <= 24.0 {
                    theme.error
                } else {
                    theme.warning
                }),
            )));
        }
        all_lines.push(Line::from(""));
    }

    all_lines.push(Line::from(Span::styled(
        format!(
            " ══ {} ({}) ══",
            translator.t("alerts.section_history"),
            alerts.history.len()
        ),
        Style::default()
            .fg(theme.primary)
            .add_modifier(Modifier::BOLD),
    )));
    if alerts.history.is_empty() {
        all_lines.push(Line::from(Span::styled(
            format!("  {}", translator.t("alerts.empty")),
            Style::default().fg(theme.text_secondary),
        )));
    } else {
        for ev in alerts.history.iter().take(60) {
            let color = match ev.severity {
                crate::alerts::AlertSeverity::Critical => theme.error,
                crate::alerts::AlertSeverity::Warning => theme.warning,
                crate::alerts::AlertSeverity::Info => theme.info,
            };
            all_lines.push(Line::from(vec![
                Span::styled(
                    format!("  [{}] [{}] ", ev.time_str, ev.severity.as_str()),
                    Style::default().fg(color),
                ),
                Span::styled(
                    format!("[{}] {}", ev.kind, ev.message),
                    Style::default().fg(theme.text),
                ),
            ]));
        }
    }

    let visible = popup.height.saturating_sub(4) as usize;
    let max_scroll = all_lines.len().saturating_sub(visible);
    let scroll = state.alerts_scroll.min(max_scroll);
    let mut display: Vec<Line> = all_lines
        .into_iter()
        .skip(scroll)
        .take(visible.max(1))
        .collect();
    display.push(Line::from(Span::styled(
        format!(" {}", translator.t("alerts.modal_hint")),
        Style::default().fg(theme.text_secondary),
    )));

    let border_color = if alerts.active.is_empty() {
        theme.primary
    } else {
        theme.error
    };
    let p = Paragraph::new(display).block(
        Block::default()
            .title(format!(
                " {} ({}) ",
                translator.t("alerts.modal_title"),
                alerts.total_fired
            ))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(
                Style::default()
                    .fg(border_color)
                    .add_modifier(Modifier::BOLD),
            ),
    );
    f.render_widget(p, popup);
    state.ui_hit_map.modal = Some(crate::types::ModalHitArea {
        kind: crate::types::ModalHitKind::Alerts,
        x: popup.x,
        y: popup.y,
        width: popup.width,
        height: popup.height,
        list_start_row: popup.y + 1,
        row_step: 1,
        item_count: 0,
        scroll_offset: scroll,
    });
}

pub(super) fn render_config_confirmation_modal(
    f: &mut Frame,
    key: &str,
    old_value: &str,
    new_value: &str,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let area = f.size();

    let popup_width = 80;
    let popup_height = 14;
    let popup_x = (area.width.saturating_sub(popup_width)) / 2;
    let popup_y = (area.height.saturating_sub(popup_height)) / 2;

    let popup_area = Rect {
        x: popup_x,
        y: popup_y,
        width: popup_width,
        height: popup_height,
    };

    f.render_widget(crate::term::widgets::Clear, popup_area);

    let block = Block::default()
        .title(translator.t("title.confirm_config_change"))
        .borders(Borders::ALL)
        .border_type(crate::term::widgets::BorderType::Rounded)
        .border_style(
            Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::BOLD),
        );

    let inner_area = block.inner(popup_area);
    f.render_widget(block, popup_area);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Length(4),
            Constraint::Min(2),
        ])
        .margin(1)
        .split(inner_area);

    let key_text = Paragraph::new(vec![Line::from(vec![
        Span::styled(
            format!("{}: ", translator.t("config.header_key")),
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(key, Style::default().fg(theme.text)),
    ])]);
    f.render_widget(key_text, layout[0]);

    let change_text = Paragraph::new(vec![
        Line::from(Span::styled(
            translator.t("modal.config_current"),
            Style::default().fg(theme.text_secondary),
        )),
        Line::from(Span::styled(
            format!("  {}", old_value),
            Style::default().fg(theme.text),
        )),
        Line::from(""),
        Line::from(Span::styled(
            translator.t("modal.config_new"),
            Style::default()
                .fg(theme.success)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!("  {}", new_value),
            Style::default().fg(theme.highlight),
        )),
    ]);
    f.render_widget(change_text, layout[1]);

    let prompt = Paragraph::new(vec![
        Line::from(""),
        Line::from(vec![
            Span::styled(
                translator.t("modal.config_confirm"),
                Style::default()
                    .fg(theme.success)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("   "),
            Span::styled(
                translator.t("modal.config_cancel"),
                Style::default()
                    .fg(theme.error)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
    ])
    .alignment(Alignment::Center);
    f.render_widget(prompt, layout[2]);
}

pub(super) fn render_log_details_modal(
    f: &mut Frame,
    hit_map: &mut crate::types::UiHitMap,
    log: &crate::types::LogEntry,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let area = f.size();

    let popup_area = Rect {
        x: area.width / 10,
        y: area.height / 10,
        width: area.width * 8 / 10,
        height: area.height * 8 / 10,
    };

    f.render_widget(crate::term::widgets::Clear, popup_area);

    let level_color = match log.level.as_str() {
        "ERROR" => theme.error,
        "WARNING" => theme.warning,
        "INFO" => theme.success,
        "DEBUG" => theme.text_secondary,
        _ => theme.text,
    };

    let level_str = format!("[{}]", log.level);

    let mut lines = vec![
        Line::from(vec![
            Span::styled(
                format!("{}: ", translator.t("header.timestamp")),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(&log.timestamp, Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled(
                format!("{}: ", translator.t("header.level")),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                &level_str,
                Style::default()
                    .fg(level_color)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                format!("{}: ", translator.t("header.service")),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(&log.service, Style::default().fg(theme.text)),
        ]),
        Line::from(""),
        Line::from(vec![Span::styled(
            format!("{}:", translator.t("header.message")),
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
    ];

    for msg_line in log.message.lines() {
        lines.push(Line::from(Span::styled(
            msg_line,
            Style::default().fg(theme.text),
        )));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![Span::styled(
        translator.t("modal.close_hint"),
        Style::default().fg(theme.text_secondary),
    )]));

    let block = Block::default()
        .title(format!(
            " {}: {} ({}) ",
            translator.t("modal.log_details_title"),
            log.service,
            translator.t("modal.close_hint")
        ))
        .borders(Borders::ALL)
        .border_type(crate::term::widgets::BorderType::Rounded)
        .border_style(Style::default().fg(theme.highlight));

    let paragraph = Paragraph::new(lines)
        .block(block)
        .style(Style::default().fg(theme.text))
        .wrap(crate::term::widgets::Wrap { trim: false });

    f.render_widget(paragraph, popup_area);
    hit_map.modal = Some(crate::types::ModalHitArea {
        kind: crate::types::ModalHitKind::Viewer,
        x: popup_area.x,
        y: popup_area.y,
        width: popup_area.width,
        height: popup_area.height,
        list_start_row: popup_area.y,
        row_step: 1,
        item_count: 0,
        scroll_offset: 0,
    });
}

pub(super) fn render_grub_update_modal(
    f: &mut Frame,
    state: &AppState,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let area = f.size();

    let popup_area = Rect {
        x: area.width / 10,
        y: area.height / 10,
        width: area.width * 8 / 10,
        height: area.height * 8 / 10,
    };

    f.render_widget(crate::term::widgets::Clear, popup_area);

    let mut lines = vec![
        Line::from(vec![Span::styled(
            translator.t("modal.grub_warning"),
            Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from(vec![Span::raw(translator.t("modal.grub_desc1"))]),
        Line::from(vec![Span::raw(translator.t("modal.grub_desc2"))]),
        Line::from(""),
        Line::from(vec![Span::styled(
            translator.t("modal.grub_pending"),
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
    ];

    let mut has_changes = false;
    for item in state.config_items.iter().chain(state.sysctl_items.iter()) {
        if item.value != item.original_value {
            has_changes = true;
            lines.push(Line::from(vec![
                Span::styled(
                    format!("  - {}: ", item.key),
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("\"{}\"", item.original_value),
                    Style::default().fg(theme.text_secondary),
                ),
                Span::styled(" -> ", Style::default().fg(theme.warning)),
                Span::styled(
                    format!("\"{}\"", item.value),
                    Style::default()
                        .fg(theme.success)
                        .add_modifier(Modifier::BOLD),
                ),
            ]));
        }
    }

    if !has_changes {
        lines.push(Line::from(vec![Span::styled(
            translator.t("modal.grub_no_changes"),
            Style::default().fg(theme.text_secondary),
        )]));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![Span::raw(
        "--------------------------------------------------------------------------------",
    )]));
    lines.push(Line::from(""));

    let boot_count = state
        .config_items
        .iter()
        .filter(|i| i.value != i.original_value)
        .count();
    let sysctl_count = state
        .sysctl_items
        .iter()
        .filter(|i| i.value != i.original_value)
        .count();
    lines.push(Line::from(vec![Span::styled(
        format!(
            "Impact: {}",
            crate::admin::config_commit_impact_summary(boot_count, sysctl_count)
        ),
        Style::default().fg(theme.warning),
    )]));
    lines.push(Line::from(""));

    if state.has_sudo || state.dry_run {
        if state.dry_run {
            lines.push(Line::from(vec![Span::styled(
                "[DRY-RUN] Simulation only: no files or sysctl values will be modified.",
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            )]));
            lines.push(Line::from(""));
        }
        lines.push(Line::from(vec![Span::styled(
            translator.t("modal.grub_confirm_q"),
            Style::default().fg(theme.text),
        )]));
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled(
                translator.t("modal.grub_yes"),
                Style::default()
                    .fg(theme.success)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("   |   "),
            Span::styled(
                translator.t("modal.grub_cancel"),
                Style::default()
                    .fg(theme.error)
                    .add_modifier(Modifier::BOLD),
            ),
        ]));
    } else {
        lines.push(Line::from(vec![Span::styled(
            translator.t("modal.grub_root_required"),
            Style::default()
                .fg(theme.error)
                .add_modifier(Modifier::BOLD),
        )]));
        lines.push(Line::from(""));
        lines.push(Line::from(vec![Span::styled(
            translator.t("modal.grub_close"),
            Style::default().fg(theme.text_secondary),
        )]));
    }

    let block = Block::default()
        .title(format!(
            " {}{} ",
            if state.dry_run { "[DRY-RUN] " } else { "" },
            translator.t("modal.grub_title")
        ))
        .borders(Borders::ALL)
        .border_type(crate::term::widgets::BorderType::Rounded)
        .border_style(
            Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::BOLD),
        );

    let paragraph = Paragraph::new(lines)
        .block(block)
        .style(Style::default().fg(theme.text))
        .wrap(crate::term::widgets::Wrap { trim: false });

    f.render_widget(paragraph, popup_area);
}

pub(super) fn render_bootloader_rollback_modal(
    f: &mut Frame,
    backup: &crate::admin::BootloaderBackup,
    dry_run: bool,
    theme: &crate::ui::colors::ColorScheme,
) {
    let area = f.size();
    let width = 76.min(area.width.saturating_sub(4));
    let height = 11.min(area.height.saturating_sub(2));
    let popup_area = Rect {
        x: (area.width.saturating_sub(width)) / 2,
        y: (area.height.saturating_sub(height)) / 2,
        width,
        height,
    };
    f.render_widget(crate::term::widgets::Clear, popup_area);

    let lines = vec![
        Line::from(vec![Span::styled(
            format!("Target File: {}", backup.original_path),
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(vec![Span::styled(
            format!("Backup File: {}", backup.backup_path),
            Style::default().fg(theme.accent),
        )]),
        Line::from(""),
        Line::from(vec![Span::styled(
            format!(
                "Impact: {}",
                crate::admin::bootloader_rollback_impact_summary(backup)
            ),
            Style::default().fg(theme.warning),
        )]),
        Line::from(""),
        Line::from(vec![Span::styled(
            if dry_run {
                "[DRY-RUN] Preview only — press [Y/Enter] to simulate or [N/Esc] to cancel."
            } else {
                "Press [Y/Enter] to roll back bootloader file or [N/Esc] to cancel."
            },
            Style::default().fg(theme.text),
        )]),
    ];
    let block = Block::default()
        .title(if dry_run {
            " [DRY-RUN] Bootloader Rollback "
        } else {
            " Bootloader Rollback "
        })
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(
            Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::BOLD),
        );
    f.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(crate::term::widgets::Wrap { trim: false }),
        popup_area,
    );
}

pub(super) fn render_sudo_reexec_modal(
    f: &mut Frame,
    reason: &str,
    theme: &crate::ui::colors::ColorScheme,
) {
    let area = f.size();
    let width = 72.min(area.width.saturating_sub(4));
    let height = 9.min(area.height.saturating_sub(2));
    let popup_area = Rect {
        x: (area.width.saturating_sub(width)) / 2,
        y: (area.height.saturating_sub(height)) / 2,
        width,
        height,
    };
    f.render_widget(crate::term::widgets::Clear, popup_area);

    let lines = vec![
        Line::from(vec![Span::styled(
            "This action requires root privileges.",
            Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(vec![Span::styled(
            format!("Action: {}", reason),
            Style::default().fg(theme.text),
        )]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "PULS can re-exec itself in place using `sudo` with your current flags.",
            Style::default().fg(theme.text_secondary),
        )]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "[Y/Enter] Re-launch with sudo",
                Style::default()
                    .fg(theme.success)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("   |   "),
            Span::styled(
                "[N/Esc] Cancel",
                Style::default()
                    .fg(theme.error)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
    ];
    let block = Block::default()
        .title(" Privilege Elevation Required ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(
            Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::BOLD),
        );
    f.render_widget(
        Paragraph::new(lines)
            .block(block)
            .alignment(Alignment::Center)
            .wrap(crate::term::widgets::Wrap { trim: false }),
        popup_area,
    );
}
