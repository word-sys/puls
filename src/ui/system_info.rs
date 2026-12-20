use super::*;

pub(super) fn render_system_info_tab(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(6)])
        .split(area);
    let subtabs = Tabs::new(vec![
        " Overview & Sessions ".to_string(),
        " Kernel & dmesg ".to_string(),
        " Security & Firewall ".to_string(),
    ])
    .select(state.system_subtab.min(2))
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
            .title(" System ")
            .title(
                crate::term::widgets::block::Title::from(" [Left/Right: Subtab | f: dmesg Level] ")
                    .alignment(Alignment::Right),
            )
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.primary)),
    );
    f.render_widget(subtabs, outer[0]);

    if state.system_subtab == 1 {
        render_system_kernel_subtab(f, state, outer[1], theme);
        return;
    } else if state.system_subtab == 2 {
        render_system_security_firewall_subtab(f, state, outer[1], theme);
        return;
    }
    let area = outer[1];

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

fn render_system_kernel_subtab(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    theme: &crate::ui::colors::ColorScheme,
) {
    let deep = &state.dynamic_data.deep;
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Percentage(40),
            Constraint::Min(6),
        ])
        .split(area);

    let taint_text = if deep.kernel_taint_mask == 0 {
        " Kernel Taint: 0 (Clean / untainted) ".to_string()
    } else {
        format!(
            " Kernel Taint: {} ({}) ",
            deep.kernel_taint_mask,
            deep.kernel_taint_flags.join(", ")
        )
    };
    let taint_box = Paragraph::new(taint_text)
        .style(Style::default().fg(if deep.kernel_taint_mask == 0 {
            theme.success
        } else {
            theme.warning
        }))
        .block(
            Block::default()
                .title(" Kernel Status ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );
    f.render_widget(taint_box, chunks[0]);

    let mod_rows = deep.kernel_modules.iter().take(100).map(|m| {
        Row::new(vec![
            Cell::from(m.name.clone()).style(Style::default().fg(theme.primary)),
            Cell::from(format_size(m.size_bytes)).style(Style::default().fg(theme.text)),
            Cell::from(m.instances.to_string()).style(Style::default().fg(theme.accent)),
            Cell::from(m.state.clone()).style(Style::default().fg(theme.success)),
            Cell::from(truncate_string(&m.used_by, 34))
                .style(Style::default().fg(theme.text_secondary)),
        ])
    });
    let mod_table = Table::new(
        mod_rows,
        [
            Constraint::Length(24),
            Constraint::Length(12),
            Constraint::Length(7),
            Constraint::Length(10),
            Constraint::Min(20),
        ],
    )
    .header(
        Row::new(["Module", "Size", "Ref", "State", "Used By"]).style(
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(
        Block::default()
            .title(format!(" Loaded Modules ({}) ", deep.kernel_modules.len()))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border)),
    );
    f.render_widget(mod_table, chunks[1]);

    let filter = state.dmesg_level_filter;
    let filter_name = match filter {
        1 => "ERR+",
        2 => "WARN+",
        3 => "INFO+",
        _ => "ALL",
    };
    let filtered: Vec<&crate::types::DmesgEntry> = deep
        .dmesg
        .iter()
        .filter(|e| crate::monitors::deep_system::dmesg_level_matches(&e.level, filter))
        .collect();
    let total = filtered.len();
    let offset = state.system_detail_scroll.min(total.saturating_sub(1));
    state.system_detail_scroll = offset;
    let visible = chunks[2].height.saturating_sub(3) as usize;
    let d_rows = filtered.iter().skip(offset).take(visible.max(1)).map(|e| {
        let col = match e.level.as_str() {
            "EMERG" | "ALERT" | "CRIT" | "ERR" => theme.error,
            "WARN" => theme.warning,
            "NOTICE" => theme.accent,
            "DEBUG" => theme.text_secondary,
            _ => theme.text,
        };
        Row::new(vec![
            Cell::from(format!("[{}]", e.level))
                .style(Style::default().fg(col).add_modifier(Modifier::BOLD)),
            Cell::from(truncate_string(&e.timestamp, 24))
                .style(Style::default().fg(theme.text_secondary)),
            Cell::from(e.message.clone()).style(Style::default().fg(col)),
        ])
    });
    let d_table = Table::new(
        d_rows,
        [
            Constraint::Length(9),
            Constraint::Length(24),
            Constraint::Min(30),
        ],
    )
    .header(
        Row::new(["Level", "Timestamp", "Message"]).style(
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(
        Block::default()
            .title(format!(
                " dmesg ({}) [Filter: {} | f: Cycle | Up/Down: Scroll] ",
                total, filter_name
            ))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border)),
    );
    f.render_widget(d_table, chunks[2]);
}

fn render_system_security_firewall_subtab(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    theme: &crate::ui::colors::ColorScheme,
) {
    let sec = &state.dynamic_data.deep.security;
    let fw = &state.dynamic_data.deep.firewall;
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),
            Constraint::Percentage(34),
            Constraint::Percentage(30),
            Constraint::Min(5),
        ])
        .split(area);

    let lsm_lines = vec![
        Line::from(vec![
            Span::styled(
                " SELinux:  ",
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                sec.selinux_status.clone(),
                Style::default().fg(theme.highlight),
            ),
            Span::raw("     "),
            Span::styled(
                "AppArmor: ",
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                sec.apparmor_status.clone(),
                Style::default().fg(theme.highlight),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                " Failed Logins: ",
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                sec.failed_logins.len().to_string(),
                Style::default().fg(if sec.failed_logins.is_empty() {
                    theme.success
                } else {
                    theme.warning
                }),
            ),
            Span::raw("   "),
            Span::styled(
                "Sudo Events: ",
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                sec.sudo_events.len().to_string(),
                Style::default().fg(theme.accent),
            ),
            Span::raw("   "),
            Span::styled(
                "Firewall: ",
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{} ({})", fw.backend, fw.note),
                Style::default().fg(theme.text_secondary),
            ),
        ]),
    ];
    f.render_widget(
        Paragraph::new(lsm_lines).block(
            Block::default()
                .title(" Security Posture ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        ),
        chunks[0],
    );

    let p_rows = sec.port_audit.iter().take(40).map(|p| {
        let (lbl, col) = if p.expected {
            ("OK", theme.success)
        } else {
            ("UNEXPECTED", theme.warning)
        };
        Row::new(vec![
            Cell::from(p.proto.clone()).style(Style::default().fg(theme.accent)),
            Cell::from(format!("{}:{}", p.addr, p.port)).style(Style::default().fg(theme.text)),
            Cell::from(p.process.clone()).style(Style::default().fg(theme.primary)),
            Cell::from(lbl).style(Style::default().fg(col).add_modifier(Modifier::BOLD)),
        ])
    });
    let p_table = Table::new(
        p_rows,
        [
            Constraint::Length(8),
            Constraint::Length(26),
            Constraint::Min(18),
            Constraint::Length(12),
        ],
    )
    .header(
        Row::new(["Proto", "Address:Port", "Process", "Audit"]).style(
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(
        Block::default()
            .title(format!(
                " Listening Ports vs Expected ({}) ",
                sec.port_audit.len()
            ))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border)),
    );
    f.render_widget(p_table, chunks[1]);

    let mut ev_lines = Vec::new();
    for l in sec.failed_logins.iter().take(8) {
        ev_lines.push(Line::from(Span::styled(
            format!(
                "[FAIL] {}",
                truncate_string(l, area.width.saturating_sub(12) as usize)
            ),
            Style::default().fg(theme.error),
        )));
    }
    for s in sec.sudo_events.iter().take(8) {
        ev_lines.push(Line::from(Span::styled(
            format!(
                "[SUDO] {}",
                truncate_string(s, area.width.saturating_sub(12) as usize)
            ),
            Style::default().fg(theme.accent),
        )));
    }
    if ev_lines.is_empty() {
        ev_lines.push(Line::from(Span::styled(
            "No failed logins or sudo events found in recent journal/auth.log.",
            Style::default().fg(theme.text_secondary),
        )));
    }
    f.render_widget(
        Paragraph::new(ev_lines).block(
            Block::default()
                .title(" Auth & Sudo Events ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        ),
        chunks[2],
    );

    if fw.rules.is_empty() {
        f.render_widget(
            Paragraph::new(fw.note.clone())
                .alignment(Alignment::Center)
                .style(Style::default().fg(theme.text_secondary))
                .block(
                    Block::default()
                        .title(format!(" Firewall Counters ({}) ", fw.backend))
                        .borders(Borders::ALL)
                        .border_type(BorderType::Rounded)
                        .border_style(Style::default().fg(theme.border)),
                ),
            chunks[3],
        );
    } else {
        let total = fw.rules.len();
        let offset = state.system_detail_scroll.min(total.saturating_sub(1));
        state.system_detail_scroll = offset;
        let visible = chunks[3].height.saturating_sub(3) as usize;
        let f_rows = fw.rules.iter().skip(offset).take(visible.max(1)).map(|r| {
            Row::new(vec![
                Cell::from(format!("{}/{}", r.table, r.chain))
                    .style(Style::default().fg(theme.primary)),
                Cell::from(r.packets.to_string()).style(Style::default().fg(theme.success)),
                Cell::from(format_size(r.bytes)).style(Style::default().fg(theme.accent)),
                Cell::from(truncate_string(&r.summary, 60)).style(Style::default().fg(theme.text)),
            ])
        });
        let f_table = Table::new(
            f_rows,
            [
                Constraint::Length(22),
                Constraint::Length(12),
                Constraint::Length(12),
                Constraint::Min(28),
            ],
        )
        .header(
            Row::new(["Table/Chain", "Packets", "Bytes", "Rule"]).style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
        )
        .block(
            Block::default()
                .title(format!(
                    " Firewall Counters ({}: {}) [Up/Down: Scroll] ",
                    fw.backend, total
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );
        f.render_widget(f_table, chunks[3]);
    }
}
