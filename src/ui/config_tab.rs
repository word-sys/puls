use super::*;

pub(super) fn render_config_tab(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(area);

    let boot_pending = state
        .config_items
        .iter()
        .filter(|i| i.value != i.original_value)
        .count();
    let sysctl_pending = state
        .sysctl_items
        .iter()
        .filter(|i| i.value != i.original_value)
        .count();
    let tab0 = if boot_pending > 0 {
        format!(
            " Bootloader & System ({} | *{} staged) ",
            state.config_items.len(),
            boot_pending
        )
    } else {
        format!(" Bootloader & System ({}) ", state.config_items.len())
    };
    let tab1 = if sysctl_pending > 0 {
        format!(
            " Kernel sysctl ({} | *{} staged) ",
            state.sysctl_items.len(),
            sysctl_pending
        )
    } else {
        format!(" Kernel sysctl ({}) ", state.sysctl_items.len())
    };

    let tabs = Tabs::new(vec![tab0, tab1])
        .select(state.config_subtab.min(1))
        .style(Style::default().fg(theme.text_secondary))
        .highlight_style(
            Style::default()
                .fg(theme.highlight)
                .bg(theme.border)
                .add_modifier(Modifier::BOLD),
        )
        .divider("│")
        .block(
            Block::default()
                .title(format!(" {} ", translator.t("title.config")))
                .title(
                    crate::term::widgets::block::Title::from(
                        " [Left/Right: Switch | Enter: Edit | u: Commit | R: Rollback | Z: Undo] ",
                    )
                    .alignment(Alignment::Right),
                )
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.primary)),
        );
    f.render_widget(tabs, chunks[0]);

    let section_title = if state.config_subtab == 1 {
        "Kernel sysctl (/proc/sys -> /etc/sysctl.d/99-puls.conf)".to_string()
    } else {
        translator.t("title.config")
    };
    let configs = if state.config_subtab == 1 {
        &state.sysctl_items
    } else {
        &state.config_items
    };

    if configs.is_empty() {
        let paragraph = Paragraph::new(translator.t("msg.no_config"))
            .alignment(Alignment::Center)
            .style(Style::default().fg(theme.text_secondary))
            .block(
                Block::default()
                    .title(section_title)
                    .borders(Borders::ALL)
                    .border_type(crate::term::widgets::BorderType::Rounded)
                    .border_style(Style::default().fg(theme.accent)),
            );
        f.render_widget(paragraph, chunks[1]);
        return;
    }

    let header_key = translator.t("config.header_key");
    let header_value = translator.t("config.header_value");
    let header_desc = translator.t("config.header_desc");

    let c_sort = state.config_sort;
    let headers = vec![
        sort_header(&header_key, c_sort.column == 0, c_sort.ascending),
        sort_header(&header_value, c_sort.column == 1, c_sort.ascending),
        sort_header(&header_desc, c_sort.column == 2, c_sort.ascending),
    ];

    let rows: Vec<Row> = configs
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let is_modified = c.value != c.original_value;
            let is_editing = state.editing_config == Some(i) && (state.has_sudo || state.dry_run);
            let val_style = if is_editing {
                Style::default()
                    .bg(theme.secondary)
                    .fg(theme.text)
                    .add_modifier(Modifier::BOLD)
            } else if is_modified {
                Style::default()
                    .fg(theme.warning)
                    .add_modifier(Modifier::BOLD)
            } else if !state.has_sudo && !state.dry_run {
                Style::default().fg(theme.text_secondary)
            } else {
                Style::default()
                    .fg(theme.success)
                    .add_modifier(Modifier::BOLD)
            };

            let display_val = if is_editing {
                format!("{}█", state.edit_buffer)
            } else if is_modified {
                format!("* {} (was: {})", c.value, c.original_value)
            } else {
                c.value.clone()
            };

            Row::new(vec![
                Cell::from(c.key.clone()).style(
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                ),
                Cell::from(display_val).style(val_style),
                Cell::from(c.description.clone()).style(Style::default().fg(theme.text_secondary)),
            ])
        })
        .collect();

    let cfg_widths = [
        Constraint::Percentage(32),
        Constraint::Percentage(34),
        Constraint::Percentage(34),
    ];
    let table = Table::new(rows, cfg_widths)
        .header(
            Row::new(headers).style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
        )
        .highlight_style(
            Style::default()
                .bg(theme.border)
                .fg(theme.highlight)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ")
        .block(
            Block::default()
                .title(if state.has_sudo {
                    format!(" {} ", section_title)
                } else {
                    format!(" {} {} ", section_title, translator.t("modal.read_only"))
                })
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(if state.has_sudo {
                    Style::default().fg(theme.border)
                } else {
                    Style::default().fg(theme.text_secondary)
                }),
        );

    let cfg_len = configs.len();
    let cfg_offset = if state.config_subtab == 1 {
        f.render_stateful_widget(table, chunks[1], &mut state.sysctl_table_state);
        state.sysctl_table_state.offset()
    } else {
        f.render_stateful_widget(table, chunks[1], &mut state.config_table_state);
        state.config_table_state.offset()
    };
    record_table_hit(
        &mut state.ui_hit_map,
        10,
        0,
        chunks[1],
        &cfg_widths,
        3,
        0,
        cfg_offset,
        cfg_len,
    );
}
