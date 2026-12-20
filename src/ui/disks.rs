use super::*;

pub(super) fn render_disks_tab(
    f: &mut Frame,
    state: &mut AppState,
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
        if let Some(pred) = state.alerts.disk_predictions.first() {
            io_lines.push(Line::from(vec![
                Span::styled(
                    " Full ETA:   ",
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!(
                        "{} in {} (+{}/s)",
                        pred.mount,
                        crate::alerts::format_eta_hours(pred.hours_to_full),
                        format_size(pred.bytes_per_sec as u64)
                    ),
                    Style::default().fg(if pred.hours_to_full <= 24.0 {
                        theme.error
                    } else {
                        theme.warning
                    }),
                ),
            ]));
        }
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

    let d_sort = state.disk_sort;
    let headers: Vec<Cell> = [
        translator.t("disks.mount"),
        translator.t("disks.device"),
        translator.t("disks.fs"),
        translator.t("disks.total"),
        translator.t("disks.used"),
        translator.t("disks.free"),
        translator.t("disks.use_pct"),
        translator.t("disks.inodes"),
        translator.t("disks.ino_pct"),
        translator.t("disks.read_rate"),
        translator.t("disks.write_rate"),
        "Await".to_string(),
        "Busy%".to_string(),
        "Sched".to_string(),
        translator.t("disks.temp"),
        translator.t("disks.health"),
        translator.t("disks.cycles"),
        translator.t("disks.type"),
        translator.t("disks.mount_options"),
    ]
    .iter()
    .enumerate()
    .map(|(i, label)| {
        Cell::from(sort_header(
            label,
            d_sort.column as usize == i,
            d_sort.ascending,
        ))
    })
    .collect();

    let mut sorted_disks: Vec<&crate::types::DetailedDiskInfo> = disks.iter().collect();
    sorted_disks.sort_by(|a, b| {
        let cmp = match d_sort.column {
            1 => a.device.cmp(&b.device),
            2 => a.fs.cmp(&b.fs),
            3 => a.total.cmp(&b.total),
            4 => a.used.cmp(&b.used),
            5 => a.free.cmp(&b.free),
            6 => {
                let ap = if a.total > 0 {
                    a.used as f64 / a.total as f64
                } else {
                    0.0
                };
                let bp = if b.total > 0 {
                    b.used as f64 / b.total as f64
                } else {
                    0.0
                };
                ap.partial_cmp(&bp).unwrap_or(std::cmp::Ordering::Equal)
            }
            7 => a.inodes_used.unwrap_or(0).cmp(&b.inodes_used.unwrap_or(0)),
            8 => a
                .inodes_total
                .unwrap_or(0)
                .cmp(&b.inodes_total.unwrap_or(0)),
            9 => a.read_rate.cmp(&b.read_rate),
            10 => a.write_rate.cmp(&b.write_rate),
            11 => a
                .await_ms
                .partial_cmp(&b.await_ms)
                .unwrap_or(std::cmp::Ordering::Equal),
            12 => a
                .busy_pct
                .partial_cmp(&b.busy_pct)
                .unwrap_or(std::cmp::Ordering::Equal),
            13 => a.io_scheduler.cmp(&b.io_scheduler),
            14 => a
                .temp
                .unwrap_or(0.0)
                .partial_cmp(&b.temp.unwrap_or(0.0))
                .unwrap_or(std::cmp::Ordering::Equal),
            15 => a.health_pct.unwrap_or(0).cmp(&b.health_pct.unwrap_or(0)),
            16 => a
                .power_cycles
                .unwrap_or(0)
                .cmp(&b.power_cycles.unwrap_or(0)),
            17 => a.is_ssd.cmp(&b.is_ssd),
            18 => a.mount_options.cmp(&b.mount_options),
            _ => a.name.cmp(&b.name),
        };
        if d_sort.ascending {
            cmp
        } else {
            cmp.reverse()
        }
    });

    let rows = sorted_disks.iter().map(|disk| {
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

    let disk_widths = [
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
    ];
    let table = Table::new(rows, disk_widths)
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

    let disk_len = sorted_disks.len();
    f.render_widget(table, main_area);
    record_table_hit(
        &mut state.ui_hit_map,
        4,
        0,
        main_area,
        &disk_widths,
        0,
        0,
        0,
        disk_len,
    );
}
