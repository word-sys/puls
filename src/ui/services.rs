use super::*;

pub(super) fn render_services_tab(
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

    let services_count = state.services.len();
    let timers_count = state.timers.len();
    let blame_count = state.boot_blame.len();

    let scope_badge = if state.user_services_mode {
        "USER"
    } else {
        "SYSTEM"
    };
    let can_manage = state.has_sudo || state.user_services_mode;

    let subtab_1 =
        translator
            .t("services.subtab_services")
            .replacen("{}", &services_count.to_string(), 1);
    let subtab_2 =
        translator
            .t("services.subtab_timers")
            .replacen("{}", &timers_count.to_string(), 1);
    let subtab_3 = format!("Boot Blame ({})", blame_count);
    let subtab_4 = format!(
        "Calendar & Cron ({})",
        timers_count + state.cron_entries.len()
    );
    let subtab_titles = vec![
        format!(" {} ", subtab_1),
        format!(" {} ", subtab_2),
        format!(" {} ", subtab_3),
        format!(" {} ", subtab_4),
    ];
    let tabs = Tabs::new(subtab_titles)
        .select(state.services_subtab.min(3))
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
                .title(format!(
                    " {} [{}] ",
                    translator.t("services.subtab_title"),
                    scope_badge
                ))
                .title(
                    crate::term::widgets::block::Title::from(
                        " [u: System/User | v: Unit File | Left/Right: Subtab] ",
                    )
                    .alignment(Alignment::Right),
                )
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme.primary)),
        );
    f.render_widget(tabs, chunks[0]);

    if state.services_subtab == 0 {
        let services = &state.services;
        if services.is_empty() {
            let paragraph = Paragraph::new(translator.t("msg.no_services"))
                .alignment(Alignment::Center)
                .style(Style::default().fg(theme.text_secondary))
                .block(
                    Block::default()
                        .title(translator.t("title.services"))
                        .borders(Borders::ALL)
                        .border_type(crate::term::widgets::BorderType::Rounded)
                        .border_style(Style::default().fg(theme.success)),
                );
            f.render_widget(paragraph, chunks[1]);
            return;
        }

        let header_name = translator.t("header.name");
        let header_status = translator.t("header.status");
        let header_enabled = translator.t("header.enabled");

        let svc_sort = state.service_sort;
        let headers = vec![
            sort_header(&header_name, svc_sort.column == 0, svc_sort.ascending),
            sort_header(&header_status, svc_sort.column == 1, svc_sort.ascending),
            sort_header(&header_enabled, svc_sort.column == 2, svc_sort.ascending),
        ];

        let running_cnt = services
            .iter()
            .filter(|s| {
                s.status.to_lowercase().contains("running")
                    || s.status.eq_ignore_ascii_case("active")
            })
            .count();
        let failed_cnt = services
            .iter()
            .filter(|s| s.status.to_lowercase().contains("fail"))
            .count();
        let rows = services.iter().enumerate().map(|(i, s)| {
            let is_editing = state.editing_service == Some(i) && can_manage;
            let st_lower = s.status.to_lowercase();
            let (status_str, status_style) = if st_lower.contains("running") || st_lower == "active"
            {
                (
                    format!("● {}", s.status),
                    Style::default()
                        .fg(theme.success)
                        .add_modifier(Modifier::BOLD),
                )
            } else if st_lower.contains("fail") {
                (
                    format!("✖ {}", s.status),
                    Style::default()
                        .fg(theme.error)
                        .add_modifier(Modifier::BOLD),
                )
            } else if st_lower.contains("activating") || st_lower.contains("reload") {
                (
                    format!("↻ {}", s.status),
                    Style::default()
                        .fg(theme.warning)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                (
                    format!("○ {}", s.status),
                    Style::default().fg(theme.text_secondary),
                )
            };
            let (en_str, en_style) = if s.enabled {
                ("✓ enabled", Style::default().fg(theme.primary))
            } else {
                ("─ disabled", Style::default().fg(theme.text_secondary))
            };
            let is_pinned = state.pinned_services.iter().any(|n| n == &s.name);
            let name_display = {
                let base = if can_manage {
                    s.name.clone()
                } else {
                    format!("{} [RO]", s.name)
                };
                if is_pinned {
                    format!("◆ {}", base)
                } else {
                    base
                }
            };
            let name_style = if is_editing {
                Style::default()
                    .bg(theme.secondary)
                    .fg(theme.text)
                    .add_modifier(Modifier::BOLD)
            } else if st_lower.contains("fail") {
                Style::default()
                    .fg(theme.error)
                    .add_modifier(Modifier::BOLD)
            } else if !can_manage {
                Style::default().fg(theme.text_secondary)
            } else {
                Style::default().fg(theme.text).add_modifier(Modifier::BOLD)
            };

            Row::new(vec![
                Cell::from(name_display).style(name_style),
                Cell::from(status_str).style(status_style),
                Cell::from(en_str).style(en_style),
            ])
        });

        let svc_widths = [
            Constraint::Min(38),
            Constraint::Length(22),
            Constraint::Length(14),
        ];
        let table = Table::new(rows, svc_widths)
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
                    .title(if can_manage {
                        format!(
                            " {} [{}] — Active: {} | Failed: {} ",
                            translator.t("title.services"),
                            scope_badge,
                            running_cnt,
                            failed_cnt
                        )
                    } else {
                        format!(
                            " {} [{}] {} — Active: {} | Failed: {} ",
                            translator.t("title.services"),
                            scope_badge,
                            translator.t("modal.read_only"),
                            running_cnt,
                            failed_cnt
                        )
                    })
                    .borders(Borders::ALL)
                    .border_type(crate::term::widgets::BorderType::Rounded)
                    .border_style(if can_manage {
                        Style::default().fg(theme.border)
                    } else {
                        Style::default().fg(theme.text_secondary)
                    }),
            );

        let svc_len = services.len();
        f.render_stateful_widget(table, chunks[1], &mut state.services_table_state);
        record_table_hit(
            &mut state.ui_hit_map,
            8,
            0,
            chunks[1],
            &svc_widths,
            3,
            0,
            state.services_table_state.offset(),
            svc_len,
        );
    } else if state.services_subtab == 1 {
        let timers = &state.timers;
        if timers.is_empty() {
            let msg = if state.timers_loaded {
                translator.t("timers.none")
            } else {
                translator.t("timers.loading")
            };
            let paragraph = Paragraph::new(msg)
                .alignment(Alignment::Center)
                .style(Style::default().fg(theme.text_secondary))
                .block(
                    Block::default()
                        .title(format!(" {} ", translator.t("timers.title")))
                        .borders(Borders::ALL)
                        .border_type(crate::term::widgets::BorderType::Rounded)
                        .border_style(Style::default().fg(theme.border)),
                );
            f.render_widget(paragraph, chunks[1]);
            return;
        }

        let headers: Vec<Cell> = vec![
            Cell::from(translator.t("timers.unit")),
            Cell::from(translator.t("timers.next")),
            Cell::from(translator.t("timers.left")),
            Cell::from(translator.t("timers.last")),
            Cell::from(translator.t("timers.passed")),
            Cell::from(translator.t("timers.activates")),
        ];
        let rows = timers.iter().map(|t| {
            let style = if t.left.contains("min") || t.left.contains("s") {
                Style::default().fg(theme.highlight)
            } else {
                Style::default().fg(theme.text)
            };
            Row::new(vec![
                t.unit.clone(),
                t.next.clone(),
                t.left.clone(),
                t.last.clone(),
                t.passed.clone(),
                t.activates.clone(),
            ])
            .style(style)
        });

        let table = Table::new(
            rows,
            [
                Constraint::Length(32),
                Constraint::Length(22),
                Constraint::Length(15),
                Constraint::Length(22),
                Constraint::Length(15),
                Constraint::Min(25),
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
        .block(
            Block::default()
                .title(format!(
                    " {} ({}) ",
                    translator.t("timers.title"),
                    timers.len()
                ))
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );

        f.render_stateful_widget(table, chunks[1], &mut state.timers_table_state);
    } else if state.services_subtab == 2 {
        let blame = &state.boot_blame;
        if blame.is_empty() {
            let paragraph =
                Paragraph::new("No boot blame timing available (systemd-analyze blame).")
                    .alignment(Alignment::Center)
                    .style(Style::default().fg(theme.text_secondary))
                    .block(
                        Block::default()
                            .title(format!(" Boot Blame [{}] ", scope_badge))
                            .borders(Borders::ALL)
                            .border_type(crate::term::widgets::BorderType::Rounded)
                            .border_style(Style::default().fg(theme.border)),
                    );
            f.render_widget(paragraph, chunks[1]);
            return;
        }

        let headers = vec![
            Cell::from("Startup Time"),
            Cell::from("Impact"),
            Cell::from("Systemd Unit"),
        ];
        let total_items = blame.len().max(1);
        let rows = blame.iter().enumerate().map(|(idx, b)| {
            let is_slow = b.duration.contains("min")
                || (b.duration.ends_with('s') && !b.duration.ends_with("ms"));
            let color = if is_slow {
                theme.warning
            } else {
                theme.success
            };
            let rank_ratio = 1.0 - (idx as f64 / total_items as f64).min(0.95);
            let filled = ((rank_ratio * 12.0).round() as usize).clamp(1, 12);
            let bar_line = Line::from(inline_bar_spans(filled, 12, color));
            Row::new(vec![
                Cell::from(b.duration.clone())
                    .style(Style::default().fg(color).add_modifier(Modifier::BOLD)),
                Cell::from(bar_line),
                Cell::from(b.unit.clone()).style(Style::default().fg(theme.text)),
            ])
        });

        let table = Table::new(
            rows,
            [
                Constraint::Length(16),
                Constraint::Length(16),
                Constraint::Min(30),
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
                .title(format!(" Boot Blame [{}] ({}) ", scope_badge, blame.len()))
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );

        f.render_stateful_widget(table, chunks[1], &mut state.boot_blame_table_state);
    } else {
        let mut rows = Vec::new();
        for t in &state.timers {
            rows.push(Row::new(vec![
                Cell::from("timer").style(Style::default().fg(theme.accent)),
                Cell::from(t.next.clone()).style(Style::default().fg(theme.success)),
                Cell::from(t.left.clone()).style(Style::default().fg(theme.highlight)),
                Cell::from(t.unit.clone()).style(Style::default().fg(theme.primary)),
            ]));
        }
        for c in &state.cron_entries {
            rows.push(Row::new(vec![
                Cell::from(truncate_string(&c.source, 14))
                    .style(Style::default().fg(theme.warning)),
                Cell::from(c.schedule.clone()).style(Style::default().fg(theme.text)),
                Cell::from(c.user.clone()).style(Style::default().fg(theme.text_secondary)),
                Cell::from(c.command.clone()).style(Style::default().fg(theme.text)),
            ]));
        }
        if rows.is_empty() {
            let p = Paragraph::new("No systemd timers or cron entries detected.")
                .alignment(Alignment::Center)
                .style(Style::default().fg(theme.text_secondary))
                .block(
                    Block::default()
                        .title(" Calendar & Cron ")
                        .borders(Borders::ALL)
                        .border_type(BorderType::Rounded)
                        .border_style(Style::default().fg(theme.border)),
                );
            f.render_widget(p, chunks[1]);
            return;
        }
        let total = rows.len();
        let table = Table::new(
            rows,
            [
                Constraint::Length(15),
                Constraint::Length(24),
                Constraint::Length(14),
                Constraint::Min(30),
            ],
        )
        .header(
            Row::new(["Source", "Schedule / Next", "User / Left", "Unit / Command"]).style(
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
        .block(
            Block::default()
                .title(format!(" Calendar & Cron ({}) ", total))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );
        f.render_stateful_widget(table, chunks[1], &mut state.cron_table_state);
    }
}
