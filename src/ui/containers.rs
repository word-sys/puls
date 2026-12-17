use super::*;

pub(super) fn render_containers_tab(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    use crate::term::widgets::BorderType;
    if let Some(err) = &state.dynamic_data.docker_error {
        let text = Paragraph::new(format!("Docker Error: {}", err))
            .style(Style::default().fg(theme.error))
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .style(Style::default().fg(theme.border))
                    .title(translator.t("msg.docker_unavailable")),
            );
        f.render_widget(text, area);
        return;
    }

    if state.dynamic_data.containers.is_empty() {
        let text = Paragraph::new(translator.t("msg.docker_disabled_or_none"))
            .style(Style::default().fg(theme.text_secondary))
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .style(Style::default().fg(theme.border))
                    .title(translator.t("title.containers")),
            );
        f.render_widget(text, area);
        return;
    }

    let containers = &state.dynamic_data.containers;

    let headers: Vec<Cell> = vec![
        Cell::from(translator.t("containers.id")),
        Cell::from(translator.t("header.name")),
        Cell::from(translator.t("containers.image")),
        Cell::from(translator.t("header.status")),
        Cell::from(translator.t("header.cpu")),
        Cell::from(translator.t("header.memory")),
        Cell::from(translator.t("containers.net_down")),
        Cell::from(translator.t("containers.net_up")),
        Cell::from(translator.t("containers.disk_r")),
        Cell::from(translator.t("containers.disk_w")),
        Cell::from(translator.t("containers.ports")),
    ];

    let rows = containers.iter().map(|c| {
        let status_color = if c.status.to_lowercase().contains("up") {
            theme.success
        } else if c.status.to_lowercase().contains("exit") {
            theme.error
        } else {
            theme.warning
        };

        Row::new(vec![
            Cell::from(c.id.clone()).style(Style::default().fg(theme.text_secondary)),
            Cell::from(truncate_string(&c.name, 20)).style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Cell::from(truncate_string(&c.image, 25)).style(Style::default().fg(theme.accent)),
            Cell::from(c.status.clone()).style(
                Style::default()
                    .fg(status_color)
                    .add_modifier(Modifier::BOLD),
            ),
            Cell::from(c.cpu.clone()).style(Style::default().fg(theme.text)),
            Cell::from(c.mem.clone()).style(Style::default().fg(theme.text)),
            Cell::from(c.net_down.clone()).style(Style::default().fg(theme.success)),
            Cell::from(c.net_up.clone()).style(Style::default().fg(theme.warning)),
            Cell::from(c.disk_r.clone()).style(Style::default().fg(theme.text_secondary)),
            Cell::from(c.disk_w.clone()).style(Style::default().fg(theme.text_secondary)),
            Cell::from(truncate_string(&c.ports, 20)).style(Style::default().fg(theme.highlight)),
        ])
    });

    let table = Table::new(
        rows,
        [
            Constraint::Length(12),
            Constraint::Min(15),
            Constraint::Length(25),
            Constraint::Length(12),
            Constraint::Length(8),
            Constraint::Length(10),
            Constraint::Length(10),
            Constraint::Length(10),
            Constraint::Length(10),
            Constraint::Length(10),
            Constraint::Min(15),
        ],
    )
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
            .title(format!(" {} ", {
                let title_fmt = translator.t("containers.title_with_controls");
                if title_fmt.contains("{}") {
                    title_fmt.replacen("{}", &containers.len().to_string(), 1)
                } else {
                    format!("{} ({})", title_fmt, containers.len())
                }
            }))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border)),
    );

    f.render_stateful_widget(table, area, &mut state.container_table_state);
}
