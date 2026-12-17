use super::*;

pub(super) fn render_system_info_tab(
    f: &mut Frame,
    state: &AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let v_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(10), Constraint::Length(4)])
        .split(area);

    let top_chunks = if area.width >= 96 {
        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
            .split(v_chunks[0])
    } else {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
            .split(v_chunks[0])
    };

    let rows = state.system_info.iter().map(|(key, value)| {
        let val_style = if key == "Hostname" || key == "OS" || key == "Kernel" {
            Style::default()
                .fg(theme.highlight)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.text)
        };
        Row::new(vec![
            Cell::from(key.clone()).style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Cell::from(value.clone()).style(val_style),
        ])
    });

    let table = Table::new(rows, [Constraint::Length(20), Constraint::Min(28)])
        .header(
            Row::new(vec!["Property", "System Value"]).style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
        )
        .block(
            Block::default()
                .title(format!(" {} ", translator.t("title.system_info")))
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        )
        .column_spacing(2);

    f.render_widget(table, top_chunks[0]);

    let user_rows: Vec<Row> = if state.user_sessions.is_empty() {
        vec![Row::new(vec![
            if state.user_sessions_loaded {
                translator.t("system.no_sessions")
            } else {
                translator.t("system.loading_sessions")
            },
            "—".to_string(),
            "—".to_string(),
            "—".to_string(),
        ])
        .style(Style::default().fg(theme.text_secondary))]
    } else {
        state
            .user_sessions
            .iter()
            .map(|s| {
                Row::new(vec![
                    Cell::from(s.user.clone()).style(
                        Style::default()
                            .fg(theme.highlight)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Cell::from(s.line.clone()).style(Style::default().fg(theme.accent)),
                    Cell::from(s.login_time.clone()).style(Style::default().fg(theme.text)),
                    Cell::from(s.host.clone()).style(Style::default().fg(theme.text_secondary)),
                ])
            })
            .collect()
    };

    let user_headers: Vec<Cell> = vec![
        Cell::from(translator.t("system.user")),
        Cell::from(translator.t("system.line")),
        Cell::from(translator.t("system.login_time")),
        Cell::from(translator.t("system.host")),
    ];
    let user_table = Table::new(
        user_rows,
        [
            Constraint::Length(14),
            Constraint::Length(12),
            Constraint::Length(18),
            Constraint::Min(12),
        ],
    )
    .header(
        Row::new(user_headers).style(
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(
        Block::default()
            .title(format!(" {} ", {
                let title_fmt = translator.t("system.sessions_title");
                if title_fmt.contains("{}") {
                    title_fmt.replacen("{}", &state.user_sessions.len().to_string(), 1)
                } else {
                    format!("{} ({})", title_fmt, state.user_sessions.len())
                }
            }))
            .borders(Borders::ALL)
            .border_type(crate::term::widgets::BorderType::Rounded)
            .border_style(Style::default().fg(theme.border)),
    )
    .column_spacing(2);

    f.render_widget(user_table, top_chunks[1]);

    use crate::utils::count_process_states;
    let (running, sleeping, zombie, other) = count_process_states(&state.dynamic_data.processes);

    let reboot_badge = if state.dynamic_data.reboot_required {
        translator.t("system.reboot_yes")
    } else {
        translator.t("system.reboot_no")
    };

    let summary_fmt = translator.t("system.procs_summary");
    let stats_text = summary_fmt
        .replacen("{}", &running.to_string(), 1)
        .replacen("{}", &sleeping.to_string(), 1)
        .replacen("{}", &zombie.to_string(), 1)
        .replacen("{}", &other.to_string(), 1)
        .replacen("{}", &state.dynamic_data.processes.len().to_string(), 1)
        .replacen("{}", &reboot_badge, 1);

    let stats_style = if state.dynamic_data.reboot_required {
        Style::default()
            .fg(theme.warning)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
            .fg(theme.success)
            .add_modifier(Modifier::BOLD)
    };

    let stats = Paragraph::new(stats_text)
        .alignment(Alignment::Center)
        .style(stats_style)
        .block(
            Block::default()
                .title(format!(" {} ", translator.t("title.process_stats")))
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(if state.dynamic_data.reboot_required {
                    Style::default().fg(theme.warning)
                } else {
                    Style::default().fg(theme.border)
                }),
        );

    f.render_widget(stats, v_chunks[1]);
}
