use super::*;

pub(super) fn render_disks_tab(
    f: &mut Frame,
    state: &AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let disks = &state.dynamic_data.disks;
    let card_disks = disks.len().min(3);
    let top_h = if card_disks > 0 && area.height >= 16 {
        (card_disks as u16 * 3 + 2).max(7)
    } else {
        0
    };

    let main_area = if top_h > 0 {
        let v_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(top_h), Constraint::Min(6)])
            .split(area);
        let h_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(62), Constraint::Percentage(38)])
            .split(v_chunks[0]);

        let vol_block = Block::default()
            .title(format!(
                " {} ({}) ",
                translator.t("dashboard.storage"),
                disks.len()
            ))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border));
        let vol_inner = vol_block.inner(h_chunks[0]);
        f.render_widget(vol_block, h_chunks[0]);

        let g_constraints: Vec<Constraint> =
            (0..card_disks).map(|_| Constraint::Length(3)).collect();
        let g_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints(g_constraints)
            .split(vol_inner);

        for (i, d) in disks.iter().take(card_disks).enumerate() {
            let pct = if d.total > 0 {
                (d.used as f64 / d.total as f64 * 100.0) as f32
            } else {
                0.0
            };
            let media = match d.is_ssd {
                Some(true) => {
                    if d.device.to_lowercase().contains("nvme") {
                        "NVMe"
                    } else {
                        "SSD"
                    }
                }
                Some(false) => "HDD",
                None => "BLK",
            };
            let lbl = format!(
                "{} [{} / {}] — {:.1}% ({} / {} | Free: {})",
                d.name,
                d.fs,
                media,
                pct,
                format_size(d.used),
                format_size(d.total),
                format_size(d.free)
            );
            let g = Gauge::default()
                .gauge_style(Style::default().fg(get_usage_color(pct)))
                .percent(pct as u16)
                .label(lbl);
            f.render_widget(g, g_layout[i]);
        }

        let usage = &state.dynamic_data.global_usage;
        let max_await = disks.iter().map(|d| d.await_ms).fold(0.0f32, f32::max);
        let max_busy = disks.iter().map(|d| d.busy_pct).fold(0.0f32, f32::max);
        let mut io_lines = vec![
            Line::from(vec![
                Span::styled(
                    " Read Rate:  ",
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("{:<12}", format_rate(usage.disk_read)),
                    Style::default()
                        .fg(theme.success)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "Write Rate: ",
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format_rate(usage.disk_write),
                    Style::default()
                        .fg(theme.warning)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled(
                    " Peak Await: ",
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("{:<12}", format!("{:.2} ms", max_await)),
                    Style::default().fg(theme.text),
                ),
                Span::styled(
                    "Peak Busy:  ",
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("{:.1}%", max_busy),
                    Style::default().fg(get_usage_color(max_busy)),
                ),
            ]),
        ];
        if state.dynamic_data.pressure.available {
            let io = &state.dynamic_data.pressure.io;
            io_lines.push(Line::from(vec![
                Span::styled(
                    " I/O PSI:    ",
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!(
                        "some {:.1}%/{:.1}%/{:.1}% | full {:.1}%",
                        io.some_avg10, io.some_avg60, io.some_avg300, io.full_avg10
                    ),
                    Style::default().fg(if io.some_avg10 >= 10.0 {
                        theme.warning
                    } else {
                        theme.text_secondary
                    }),
                ),
            ]));
        }
        if let Some(z) = state.dynamic_data.zram_devices.first() {
            io_lines.push(Line::from(vec![
                Span::styled(
                    " ZRAM Swap:  ",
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
                    Style::default().fg(theme.accent),
                ),
            ]));
        } else {
            let total_cap: u64 = disks.iter().map(|d| d.total).sum();
            let total_used: u64 = disks.iter().map(|d| d.used).sum();
            io_lines.push(Line::from(vec![
                Span::styled(
                    " Aggregate:  ",
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!(
                        "{} used of {} across {} mounts",
                        format_size(total_used),
                        format_size(total_cap),
                        disks.len()
                    ),
                    Style::default().fg(theme.text_secondary),
                ),
            ]));
        }

        let io_card = Paragraph::new(io_lines).block(
            Block::default()
                .title(" Block I/O & Telemetry ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );
        f.render_widget(io_card, h_chunks[1]);
        v_chunks[1]
    } else {
        area
    };

    let headers: Vec<Cell> = vec![
        Cell::from(translator.t("disks.mount")),
        Cell::from(translator.t("disks.device")),
        Cell::from(translator.t("disks.fs")),
        Cell::from(translator.t("disks.total")),
        Cell::from(translator.t("disks.used")),
        Cell::from(translator.t("disks.free")),
        Cell::from(translator.t("disks.use_pct")),
        Cell::from(translator.t("disks.inodes")),
        Cell::from(translator.t("disks.ino_pct")),
        Cell::from(translator.t("disks.read_rate")),
        Cell::from(translator.t("disks.write_rate")),
        Cell::from("Await"),
        Cell::from("Busy%"),
        Cell::from("Sched"),
        Cell::from(translator.t("disks.temp")),
        Cell::from(translator.t("disks.health")),
        Cell::from(translator.t("disks.cycles")),
        Cell::from(translator.t("disks.type")),
        Cell::from(translator.t("disks.mount_options")),
    ];

    let rows = disks.iter().map(|disk| {
        let usage_percent = if disk.total > 0 {
            (disk.used as f64 / disk.total as f64 * 100.0) as f32
        } else {
            0.0
        };
        let use_color = get_usage_color(usage_percent);
        let filled = ((usage_percent.clamp(0.0, 100.0) / 100.0) * 5.0).round() as usize;
        let mut use_bar_spans = Vec::with_capacity(3);
        if filled > 0 {
            use_bar_spans.push(Span::styled(
                "█".repeat(filled),
                Style::default().fg(use_color),
            ));
        }
        let empty = 5usize.saturating_sub(filled);
        if empty > 0 {
            use_bar_spans.push(Span::styled(
                "░".repeat(empty),
                Style::default().fg(Color::DarkGray),
            ));
        }
        use_bar_spans.push(Span::styled(
            format!(" {:>5}", format_percentage(usage_percent)),
            Style::default().fg(use_color).add_modifier(Modifier::BOLD),
        ));
        let use_bar_line = Line::from(use_bar_spans);

        let inodes_display = match (disk.inodes_used, disk.inodes_total) {
            (Some(used), Some(total)) => format!("{}/{}", format_count(used), format_count(total)),
            _ => "-".to_string(),
        };
        let inodes_pct_display = match (disk.inodes_used, disk.inodes_total) {
            (Some(used), Some(total)) if total > 0 => {
                format!("{:.1}%", used as f64 / total as f64 * 100.0)
            }
            _ => "-".to_string(),
        };
        let await_display = if disk.await_ms > 0.0 {
            format!("{:.1}ms", disk.await_ms)
        } else {
            "-".to_string()
        };
        let busy_display = if disk.busy_pct > 0.0 {
            format!("{:.0}%", disk.busy_pct)
        } else {
            "0%".to_string()
        };
        let sched_display = disk.io_scheduler.as_deref().unwrap_or("-");
        let temp_display = disk
            .temp
            .map(|t| crate::utils::format_temp_int(t, state.temp_unit_fahrenheit))
            .unwrap_or_else(|| "-".to_string());
        let temp_color = disk
            .temp
            .map(get_usage_color)
            .unwrap_or(theme.text_secondary);
        let health_display = disk
            .health_pct
            .map(|h| format!("{}%", h))
            .unwrap_or_else(|| "-".to_string());
        let cycles_display = disk
            .power_cycles
            .map(|c| c.to_string())
            .unwrap_or_else(|| "-".to_string());
        let type_display = match disk.is_ssd {
            Some(true) => {
                if disk.device.to_lowercase().contains("nvme") {
                    "NVMe"
                } else {
                    "SSD"
                }
            }
            Some(false) => "HDD",
            None => "-",
        };
        let mount_options_display = disk.mount_options.as_deref().unwrap_or("-");
        let read_style = if disk.read_rate > 0 {
            Style::default()
                .fg(theme.success)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.text_secondary)
        };
        let write_style = if disk.write_rate > 0 {
            Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.text_secondary)
        };

        Row::new(vec![
            Cell::from(truncate_string(&disk.name, 15)).style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Cell::from(truncate_string(&disk.device, 18)).style(Style::default().fg(theme.text)),
            Cell::from(disk.fs.clone()).style(Style::default().fg(theme.accent)),
            Cell::from(format_size(disk.total)).style(Style::default().fg(theme.text)),
            Cell::from(format_size(disk.used)).style(Style::default().fg(use_color)),
            Cell::from(format_size(disk.free)).style(Style::default().fg(theme.success)),
            Cell::from(use_bar_line),
            Cell::from(inodes_display).style(Style::default().fg(theme.text_secondary)),
            Cell::from(inodes_pct_display).style(Style::default().fg(theme.text_secondary)),
            Cell::from(format_rate(disk.read_rate)).style(read_style),
            Cell::from(format_rate(disk.write_rate)).style(write_style),
            Cell::from(await_display).style(Style::default().fg(if disk.await_ms >= 10.0 {
                theme.warning
            } else {
                theme.text_secondary
            })),
            Cell::from(busy_display).style(Style::default().fg(get_usage_color(disk.busy_pct))),
            Cell::from(sched_display.to_string()).style(Style::default().fg(theme.text_secondary)),
            Cell::from(temp_display).style(Style::default().fg(temp_color)),
            Cell::from(health_display).style(Style::default().fg(theme.success)),
            Cell::from(cycles_display).style(Style::default().fg(theme.text_secondary)),
            Cell::from(type_display.to_string()).style(
                Style::default()
                    .fg(theme.highlight)
                    .add_modifier(Modifier::BOLD),
            ),
            Cell::from(mount_options_display.to_string())
                .style(Style::default().fg(theme.text_secondary)),
        ])
    });

    let mut disks_title = if state.dynamic_data.pressure.available {
        let io = &state.dynamic_data.pressure.io;
        format!(
            " {} | I/O PSI (10s/60s/300s): some {:.1}%/{:.1}%/{:.1}% | full {:.1}%/{:.1}% ",
            translator.t("disks.title"),
            io.some_avg10,
            io.some_avg60,
            io.some_avg300,
            io.full_avg10,
            io.full_avg60
        )
    } else {
        format!(" {} ", translator.t("disks.title"))
    };
    if let Some(z) = state.dynamic_data.zram_devices.first() {
        disks_title.push_str(&format!(
            "| ZRAM({}): {} -> {} ({:.2}x) ",
            z.algorithm,
            format_size(z.orig_bytes),
            format_size(z.compr_bytes),
            z.ratio()
        ));
    }

    let table = Table::new(
        rows,
        [
            Constraint::Min(8),
            Constraint::Length(14),
            Constraint::Length(6),
            Constraint::Length(9),
            Constraint::Length(9),
            Constraint::Length(9),
            Constraint::Length(12),
            Constraint::Length(12),
            Constraint::Length(6),
            Constraint::Length(10),
            Constraint::Length(10),
            Constraint::Length(7),
            Constraint::Length(6),
            Constraint::Length(10),
            Constraint::Length(6),
            Constraint::Length(6),
            Constraint::Length(7),
            Constraint::Length(5),
            Constraint::Min(12),
        ],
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
            .title(disks_title)
            .borders(Borders::ALL)
            .border_type(crate::term::widgets::BorderType::Rounded)
            .border_style(Style::default().fg(theme.border)),
    );

    f.render_widget(table, main_area);
}
