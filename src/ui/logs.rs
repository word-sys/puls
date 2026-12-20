use super::*;

pub(super) fn render_logs_tab(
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

    let top_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[0]);

    let filter_text = if state.log_filter.is_empty() {
        translator.t("logs.press_to_filter")
    } else {
        translator
            .t("logs.filter_label")
            .replacen("{}", &state.log_filter, 1)
    };

    let filter_style = if state.editing_filter {
        Style::default()
            .fg(theme.primary)
            .add_modifier(Modifier::BOLD)
    } else if !state.log_filter.is_empty() {
        Style::default().fg(theme.success)
    } else {
        Style::default().fg(theme.text_secondary)
    };

    let filter_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(format!(" {} ", translator.t("logs.filter_title")))
        .style(Style::default().fg(if state.editing_filter {
            theme.primary
        } else {
            theme.border
        }));

    let filter_widget = Paragraph::new(if state.editing_filter {
        format!("{}█", state.edit_buffer)
    } else {
        filter_text
    })
    .style(filter_style)
    .block(filter_block);

    f.render_widget(filter_widget, top_chunks[0]);

    let boot_text = if !state.boots.is_empty() {
        let current = state
            .boots
            .get(state.current_boot_idx)
            .map(|b| format!("{} ({})", b.id.get(..8).unwrap_or("?"), b.timestamp))
            .unwrap_or_else(|| "Unknown".to_string());
        format!(
            " < Boot {}/{} > : {} ",
            state.current_boot_idx + 1,
            state.boots.len(),
            current
        )
    } else {
        format!(" {} ", translator.t("logs.no_boot"))
    };

    let boot_widget = Paragraph::new(boot_text)
        .style(Style::default().fg(theme.text))
        .alignment(Alignment::Right)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(format!(" {} ", translator.t("logs.boot_title")))
                .style(Style::default().fg(theme.border)),
        );

    f.render_widget(boot_widget, top_chunks[1]);

    let logs = &state.logs;

    if logs.is_empty() {
        let paragraph = Paragraph::new(translator.t("msg.no_logs"))
            .alignment(Alignment::Center)
            .style(Style::default().fg(theme.text_secondary))
            .block(
                Block::default()
                    .title(translator.t("title.logs"))
                    .borders(Borders::ALL)
                    .border_type(crate::term::widgets::BorderType::Rounded)
                    .border_style(Style::default().fg(theme.info)),
            );
        f.render_widget(paragraph, chunks[1]);
        return;
    }

    let header_timestamp = translator.t("header.timestamp");
    let header_level = translator.t("header.level");
    let header_message = translator.t("header.message");

    let l_sort = state.log_sort;
    let headers = vec![
        sort_header(&header_timestamp, l_sort.column == 0, l_sort.ascending),
        sort_header(&header_level, l_sort.column == 1, l_sort.ascending),
        sort_header("Service / Unit", l_sort.column == 2, l_sort.ascending),
        sort_header(&header_message, l_sort.column == 3, l_sort.ascending),
    ];

    let rows = logs.iter().map(|l| {
        let (level_color, msg_color) = match l.level.as_str() {
            "EMERG" | "ALERT" | "CRIT" | "ERROR" => (theme.error, theme.error),
            "WARNING" => (theme.warning, theme.warning),
            "NOTICE" => (theme.accent, theme.text),
            "INFO" => (theme.success, theme.text),
            "DEBUG" => (theme.text_secondary, theme.text_secondary),
            _ => (theme.text, theme.text),
        };
        let svc = if l.service.is_empty() {
            "-"
        } else {
            l.service.as_str()
        };

        Row::new(vec![
            Cell::from(l.timestamp.clone()).style(Style::default().fg(theme.text_secondary)),
            Cell::from(format!("[{}]", l.level)).style(
                Style::default()
                    .fg(level_color)
                    .add_modifier(Modifier::BOLD),
            ),
            Cell::from(truncate_string(svc, 22)).style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Cell::from(l.message.clone()).style(Style::default().fg(msg_color)),
        ])
    });

    let log_widths = [
        Constraint::Length(19),
        Constraint::Length(10),
        Constraint::Length(22),
        Constraint::Min(36),
    ];
    let table = Table::new(rows, log_widths)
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
                .title(format!(" {} ({}) ", translator.t("title.logs"), logs.len()))
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );

    let log_len = logs.len();
    f.render_stateful_widget(table, chunks[1], &mut state.logs_table_state);
    record_table_hit(
        &mut state.ui_hit_map,
        9,
        0,
        chunks[1],
        &log_widths,
        3,
        0,
        state.logs_table_state.offset(),
        log_len,
    );
}
