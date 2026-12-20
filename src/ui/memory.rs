use super::*;

pub(super) fn render_memory_tab(
    f: &mut Frame,
    state: &AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let usage = &state.dynamic_data.global_usage;
    let mem_percent = if usage.mem_total > 0 {
        (usage.mem_used as f64 / usage.mem_total as f64) * 100.0
    } else {
        0.0
    };
    let swap_percent = if usage.swap_total > 0 {
        (usage.swap_used as f64 / usage.swap_total as f64) * 100.0
    } else {
        0.0
    };

    let show_mid_panel = area.height >= 20;
    let chunks = if show_mid_panel {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(4),
                Constraint::Length(10),
                Constraint::Min(6),
            ])
            .split(area)
    } else {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(4), Constraint::Min(6)])
            .split(area)
    };

    let gauge_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[0]);

    let mem_gauge = Gauge::default()
        .block(
            Block::default()
                .title(format!(" {} ", translator.t("title.ram_usage")))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        )
        .gauge_style(Style::default().fg(get_usage_color(mem_percent as f32)))
        .percent(mem_percent as u16)
        .label(format!(
            "{:.1}% ({} / {})",
            mem_percent,
            format_size(usage.mem_used),
            format_size(usage.mem_total)
        ));
    f.render_widget(mem_gauge, gauge_chunks[0]);

    let swap_gauge = Gauge::default()
        .block(
            Block::default()
                .title(format!(" {} ", translator.t("title.swap_usage")))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        )
        .gauge_style(Style::default().fg(theme.primary))
        .percent(swap_percent as u16)
        .label(format!(
            "{:.1}% ({} / {})",
            swap_percent,
            format_size(usage.swap_used),
            format_size(usage.swap_total)
        ));
    f.render_widget(swap_gauge, gauge_chunks[1]);

    let table_area = if show_mid_panel {
        let mid_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(54), Constraint::Percentage(46)])
            .split(chunks[1]);

        let history_data: Vec<(f64, f64)> = usage
            .mem_history
            .iter()
            .enumerate()
            .map(|(i, &v)| (i as f64, v as f64))
            .collect();
        let datasets = vec![Dataset::default()
            .name(translator.t("title.memory"))
            .marker(Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::default().fg(theme.accent))
            .data(&history_data)];
        let chart = Chart::new(datasets)
            .block(
                Block::default()
                    .title(format!(" {} ", translator.t("dashboard.mem_history")))
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(theme.border)),
            )
            .x_axis(
                Axis::default()
                    .bounds([0.0, 60.0])
                    .style(Style::default().fg(theme.text_secondary)),
            )
            .y_axis(
                Axis::default()
                    .bounds([0.0, 100.0])
                    .labels(vec![
                        Span::styled("0%", Style::default().fg(theme.text_secondary)),
                        Span::styled("100%", Style::default().fg(theme.text_secondary)),
                    ])
                    .style(Style::default().fg(theme.text_secondary)),
            );
        f.render_widget(chart, mid_chunks[0]);

        let free_bytes = usage.mem_total.saturating_sub(usage.mem_used);
        let cached_pct = if usage.mem_total > 0 {
            (usage.mem_cached as f64 / usage.mem_total as f64) * 100.0
        } else {
            0.0
        };
        let free_pct = (100.0 - mem_percent).max(0.0);
        let build_comp_line =
            |label: &'static str, pct: f64, color: Color, detail: String| -> Line<'static> {
                let filled = ((pct.clamp(0.0, 100.0) / 100.0) * 16.0).round() as usize;
                let mut spans = vec![Span::styled(
                    label,
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                )];
                spans.extend(inline_bar_spans(filled, 16, color));
                spans.push(Span::styled(
                    format!(" {:>5.1}%", pct),
                    Style::default()
                        .fg(if filled > 0 {
                            color
                        } else {
                            theme.text_secondary
                        })
                        .add_modifier(Modifier::BOLD),
                ));
                spans.push(Span::styled(
                    format!("  {}", detail),
                    Style::default().fg(theme.text),
                ));
                Line::from(spans)
            };

        let swap_detail = if usage.swap_total > 0 {
            format!(
                "{} / {}",
                format_size(usage.swap_used),
                format_size(usage.swap_total)
            )
        } else {
            "Disabled".to_string()
        };

        let mut comp_lines = vec![
            build_comp_line(
                " Active Used:  ",
                mem_percent,
                get_usage_color(mem_percent as f32),
                format_size(usage.mem_used),
            ),
            build_comp_line(
                " Page Cache:   ",
                cached_pct,
                theme.accent,
                format_size(usage.mem_cached),
            ),
            build_comp_line(
                " Available:    ",
                free_pct,
                theme.success,
                format_size(free_bytes),
            ),
            build_comp_line(" Swap Space:   ", swap_percent, theme.warning, swap_detail),
        ];
        if state.dynamic_data.pressure.available {
            let m = &state.dynamic_data.pressure.memory;
            let status_tag = if m.full_avg10 >= 5.0 || m.some_avg10 >= 20.0 {
                "STALLED"
            } else if m.some_avg10 > 0.0 {
                "ACTIVE"
            } else {
                "OK"
            };
            comp_lines.push(Line::from(""));
            comp_lines.push(Line::from(vec![
                Span::styled(
                    " Memory PSI:   ",
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!(
                        "[{}] some {:.2}%/{:.2}%/{:.2}% | full {:.2}% (total: {})",
                        status_tag,
                        m.some_avg10,
                        m.some_avg60,
                        m.some_avg300,
                        m.full_avg10,
                        format_psi_total(m.some_total_us),
                    ),
                    Style::default().fg(if m.some_avg10 >= 10.0 {
                        theme.warning
                    } else {
                        theme.success
                    }),
                ),
            ]));
        }
        if let Some(leak) = state.alerts.leak_suspects.first() {
            comp_lines.push(Line::from(vec![
                Span::styled(
                    " Leak Suspect: ",
                    Style::default()
                        .fg(theme.warning)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!(
                        "{} (PID {}) +{}/m (count {})",
                        leak.name,
                        leak.pid,
                        format_size(leak.growth_bytes_per_min),
                        state.alerts.leak_suspects.len()
                    ),
                    Style::default().fg(theme.warning),
                ),
            ]));
        }
        if let Some(z) = state.dynamic_data.zram_devices.first() {
            comp_lines.push(Line::from(vec![
                Span::styled(
                    " ZRAM Ratio:   ",
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!(
                        "{} ({}) {} -> {} ({:.2}x)",
                        z.device,
                        z.algorithm,
                        format_size(z.orig_bytes),
                        format_size(z.compr_bytes),
                        z.ratio()
                    ),
                    Style::default().fg(theme.highlight),
                ),
            ]));
        }

        let comp_p = Paragraph::new(comp_lines).block(
            Block::default()
                .title(" Memory Composition & Pressure ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );
        f.render_widget(comp_p, mid_chunks[1]);
        chunks[2]
    } else {
        chunks[1]
    };

    let total_mem_str = format_size(usage.mem_total);
    let used_mem_str = format_size(usage.mem_used);
    let cached_mem_str = format_size(usage.mem_cached);
    let free_mem_str = format_size(usage.mem_total.saturating_sub(usage.mem_used));

    let headers = vec![translator.t("memory.metric"), translator.t("memory.value")];

    let unknown_str = translator.t("memory.unknown");
    let (mem_type, mut mem_gen, mut mem_speed, mem_temp) = state
        .dynamic_data
        .global_usage
        .mem_details
        .clone()
        .unwrap_or_else(|| (unknown_str.clone(), unknown_str, "N/A".into(), "N/A".into()));
    if !state.has_sudo {
        if mem_gen == "N/A" {
            mem_gen = "N/A (sudo required for SMBIOS)".to_string();
        }
        if mem_speed == "N/A" {
            mem_speed = "N/A (sudo required for SMBIOS)".to_string();
        }
    }

    let mut kv_pairs = vec![
        (translator.t("memory.total_mem"), total_mem_str, theme.text),
        (
            translator.t("memory.used_mem"),
            used_mem_str,
            get_usage_color(mem_percent as f32),
        ),
        (
            translator.t("memory.cached_buffers"),
            cached_mem_str,
            theme.accent,
        ),
        (
            translator.t("memory.free_available"),
            free_mem_str,
            theme.success,
        ),
        (translator.t("memory.type"), mem_type, theme.highlight),
        (translator.t("memory.generation"), mem_gen, theme.highlight),
        (translator.t("memory.speed"), mem_speed, theme.text),
        (translator.t("memory.temperature"), mem_temp, theme.text),
    ];

    if state.dynamic_data.pressure.available {
        let m = &state.dynamic_data.pressure.memory;
        kv_pairs.push((
            "PSI Memory Stall".to_string(),
            format!(
                "some {:.2}%/{:.2}%/{:.2}% | full {:.2}%/{:.2}% | cumulative stall: {} (10s/60s/300s)",
                m.some_avg10,
                m.some_avg60,
                m.some_avg300,
                m.full_avg10,
                m.full_avg60,
                format_psi_total(m.some_total_us),
            ),
            if m.some_avg10 >= 10.0 { theme.warning } else { theme.success },
        ));
    }

    for z in &state.dynamic_data.zram_devices {
        kv_pairs.push((
            format!("ZRAM ({} / {})", z.device, z.algorithm),
            format!(
                "{} -> {} (RAM: {}, {:.2}x ratio)",
                format_size(z.orig_bytes),
                format_size(z.compr_bytes),
                format_size(z.mem_used_bytes),
                z.ratio()
            ),
            theme.primary,
        ));
    }

    let rows: Vec<Row> = kv_pairs
        .into_iter()
        .map(|(k, v, c)| {
            Row::new(vec![
                Cell::from(k).style(
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                ),
                Cell::from(v).style(Style::default().fg(c)),
            ])
        })
        .collect();

    let table = Table::new(
        rows,
        [Constraint::Percentage(42), Constraint::Percentage(58)],
    )
    .header(
        Row::new(headers).style(
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(
        Block::default()
            .title(format!(" {} ", translator.t("title.details")))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border)),
    );

    f.render_widget(table, table_area);
}
