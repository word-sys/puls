use super::*;

pub(super) fn render_cpu_cores_tab(
    f: &mut Frame,
    state: &AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    use crate::term::layout::{Constraint, Direction, Layout};
    use crate::term::style::{Modifier, Style};
    use crate::term::text::{Line, Span};
    use crate::term::widgets::{Axis, Chart, Dataset, Paragraph};
    use crate::term::widgets::{Block, BorderType, Borders};

    let cores = &state.dynamic_data.cores;

    if cores.is_empty() {
        let message = Paragraph::new(translator.t("msg.no_cpu_info"))
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .title(translator.t("title.cpu_cores"))
                    .borders(Borders::ALL)
                    .border_type(crate::term::widgets::BorderType::Rounded)
                    .border_style(Style::default().fg(theme.border)),
            );
        f.render_widget(message, area);
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(45), Constraint::Percentage(55)])
        .split(area);

    let cpu_model = state
        .system_info
        .iter()
        .find(|(k, _)| k == "CPU")
        .map(|(_, v)| v.as_str())
        .unwrap_or("Unknown CPU");
    let core_details = state
        .system_info
        .iter()
        .find(|(k, _)| k == "Cores")
        .map(|(_, v)| v.as_str())
        .unwrap_or("Unknown");
    let vendor = state
        .system_info
        .iter()
        .find(|(k, _)| k == "Vendor")
        .map(|(_, v)| v.as_str())
        .unwrap_or("N/A");
    let family = state
        .system_info
        .iter()
        .find(|(k, _)| k == "Family")
        .map(|(_, v)| v.as_str())
        .unwrap_or("N/A");
    let l1_cache = state
        .system_info
        .iter()
        .find(|(k, _)| k == "L1 Cache")
        .map(|(_, v)| v.as_str())
        .unwrap_or("N/A");
    let l2_cache = state
        .system_info
        .iter()
        .find(|(k, _)| k == "L2 Cache")
        .map(|(_, v)| v.as_str())
        .unwrap_or("N/A");
    let l3_cache = state
        .system_info
        .iter()
        .find(|(k, _)| k == "L3 Cache")
        .map(|(_, v)| v.as_str())
        .unwrap_or("N/A");
    let bogomips = state
        .system_info
        .iter()
        .find(|(k, _)| k == "BogoMIPS")
        .map(|(_, v)| v.as_str())
        .unwrap_or("N/A");
    let virt = state
        .system_info
        .iter()
        .find(|(k, _)| k == "Virtualization")
        .map(|(_, v)| v.as_str())
        .unwrap_or("N/A");

    let usage = &state.dynamic_data.global_usage;
    let numa_nodes = &state.dynamic_data.numa_nodes;
    let is_multi_numa = numa_nodes.len() > 1;
    let show_numa_panel = !numa_nodes.is_empty() && chunks[0].width >= 90;

    let top_chunks = if show_numa_panel {
        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(35),
                Constraint::Percentage(37),
                Constraint::Percentage(28),
            ])
            .split(chunks[0])
    } else {
        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(chunks[0])
    };

    let avg_freq = if !cores.is_empty() {
        cores.iter().map(|c| c.freq).sum::<u64>() as f64 / cores.len() as f64
    } else {
        0.0
    };

    let package_temp = state.dynamic_data.temperatures.cpu_temp;
    let max_core_temp = cores
        .iter()
        .filter_map(|c| c.temp)
        .fold(0.0f32, |a, b| a.max(b));
    let avg_core_temp = if !cores.is_empty() {
        let temps: Vec<f32> = cores.iter().filter_map(|c| c.temp).collect();
        if !temps.is_empty() {
            Some(temps.iter().sum::<f32>() / temps.len() as f32)
        } else {
            None
        }
    } else {
        None
    };

    let mut info_text = vec![
        Line::from(vec![
            Span::styled(
                "Model: ",
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(cpu_model, Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled(
                "Vendor: ",
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(vendor, Style::default().fg(theme.text)),
            Span::raw(" | "),
            Span::styled(
                "Family: ",
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(family, Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled(
                format!("{}: ", translator.t("info.cores")),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(core_details, Style::default().fg(theme.text)),
            Span::raw(" | "),
            Span::styled(
                format!("{}: ", translator.t("overview.load")),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{:.1}%", usage.cpu),
                Style::default().fg(get_usage_color(usage.cpu)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                format!("{} ", translator.t("cpu.frequency")),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{:.2} GHz (Avg)", avg_freq / 1000.0),
                Style::default().fg(theme.text),
            ),
            Span::raw(" | "),
            Span::styled(
                format!("{} ", translator.t("cpu.bogomips")),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(bogomips, Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled(
                format!("{} ", translator.t("cpu.l1_cache")),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(l1_cache, Style::default().fg(theme.text)),
            Span::raw(" | "),
            Span::styled(
                format!("{} ", translator.t("cpu.l2_cache")),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(l2_cache, Style::default().fg(theme.text)),
            Span::raw(" | "),
            Span::styled(
                format!("{} ", translator.t("cpu.l3_cache")),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(l3_cache, Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled(
                format!("{} ", translator.t("cpu.virtualization")),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(virt, Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled(
                format!("{} ", translator.t("cpu.package")),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                package_temp
                    .map(|t| crate::utils::format_temp(t, state.temp_unit_fahrenheit))
                    .unwrap_or_else(|| "N/A".to_string()),
                Style::default().fg(package_temp
                    .map(get_usage_color)
                    .unwrap_or(theme.text_secondary)),
            ),
            Span::raw(" | "),
            Span::styled(
                format!("{} ", translator.t("cpu.avg_core")),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                avg_core_temp
                    .map(|t| crate::utils::format_temp(t, state.temp_unit_fahrenheit))
                    .unwrap_or_else(|| "N/A".to_string()),
                Style::default().fg(avg_core_temp
                    .map(get_usage_color)
                    .unwrap_or(theme.text_secondary)),
            ),
            Span::raw(" | "),
            Span::styled(
                format!("{} ", translator.t("cpu.max_core")),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                crate::utils::format_temp(max_core_temp, state.temp_unit_fahrenheit),
                Style::default().fg(get_usage_color(max_core_temp)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                format!("{} ", translator.t("cpu.load_avg")),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(
                    "{:.2} {:.2} {:.2}",
                    usage.load_average.0, usage.load_average.1, usage.load_average.2
                ),
                Style::default().fg(theme.text),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                format!("{} ", translator.t("cpu.uptime")),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                crate::utils::format_duration(usage.uptime),
                Style::default().fg(theme.text),
            ),
        ]),
    ];

    if state.dynamic_data.pressure.available {
        let c = &state.dynamic_data.pressure.cpu;
        info_text.push(Line::from(vec![
            Span::styled(
                "PSI CPU (10s/60s/300s): ",
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(
                    "{:.1}% / {:.1}% / {:.1}%",
                    c.some_avg10, c.some_avg60, c.some_avg300
                ),
                Style::default().fg(get_usage_color(c.some_avg10)),
            ),
        ]));
    }

    if !numa_nodes.is_empty() && !show_numa_panel {
        let numa_summary = if numa_nodes.len() == 1 {
            let n = &numa_nodes[0];
            format!(
                "1 Node ({} cores | RAM: {})",
                n.cpus.len(),
                crate::utils::format_size(n.mem_total_bytes)
            )
        } else {
            format!("{} Nodes detected", numa_nodes.len())
        };

        info_text.push(Line::from(vec![
            Span::styled(
                "NUMA: ",
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(numa_summary, Style::default().fg(theme.text)),
        ]));
    }

    let info_paragraph = Paragraph::new(info_text).block(
        Block::default()
            .title(format!(" {} ", translator.t("cpu.overview")))
            .borders(Borders::ALL)
            .border_type(crate::term::widgets::BorderType::Rounded)
            .border_style(Style::default().fg(theme.border)),
    );
    f.render_widget(info_paragraph, top_chunks[1]);

    let history_data: Vec<(f64, f64)> = state
        .dynamic_data
        .global_usage
        .cpu_history
        .iter()
        .enumerate()
        .map(|(i, &v)| (i as f64, v as f64))
        .collect();

    let datasets = vec![Dataset::default()
        .name(translator.t("cpu.total_usage"))
        .marker(crate::term::symbols::Marker::Braille)
        .graph_type(GraphType::Line)
        .style(Style::default().fg(theme.primary))
        .data(&history_data)];

    let chart = Chart::new(datasets)
        .block(
            Block::default()
                .title(format!(" {} ", translator.t("cpu.usage_history")))
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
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
    f.render_widget(chart, top_chunks[0]);

    if show_numa_panel {
        let mut numa_lines = Vec::new();
        for node in numa_nodes {
            let mem_pct = if node.mem_total_bytes > 0 {
                (node.mem_used_bytes as f64 / node.mem_total_bytes as f64) * 100.0
            } else {
                0.0
            };
            let bar_len: usize = 10;
            let filled = ((mem_pct.clamp(0.0, 100.0) / 100.0) * bar_len as f64).round() as usize;
            let bar_color = get_usage_color(mem_pct as f32);

            numa_lines.push(Line::from(vec![
                Span::styled(
                    format!("Node {}: ", node.id),
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("{} Cores", node.cpus.len()),
                    Style::default().fg(theme.text).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!(
                        " ({})",
                        if node.cpu_list_str.is_empty() {
                            format!("0-{}", node.cpus.len().saturating_sub(1))
                        } else {
                            node.cpu_list_str.clone()
                        }
                    ),
                    Style::default().fg(theme.text_secondary),
                ),
            ]));
            let mut ram_spans = vec![Span::styled(
                "  RAM:  ",
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            )];
            ram_spans.extend(inline_bar_spans(filled, bar_len, bar_color));
            ram_spans.push(Span::styled(
                format!(" {:.1}%", mem_pct),
                Style::default().fg(bar_color).add_modifier(Modifier::BOLD),
            ));
            numa_lines.push(Line::from(ram_spans));
            numa_lines.push(Line::from(vec![
                Span::styled("        ", Style::default()),
                Span::styled(
                    format!(
                        "{} / {}",
                        crate::utils::format_size(node.mem_used_bytes),
                        crate::utils::format_size(node.mem_total_bytes)
                    ),
                    Style::default().fg(theme.text),
                ),
            ]));
            if node.mem_cached_bytes > 0 || node.mem_free_bytes > 0 {
                numa_lines.push(Line::from(vec![
                    Span::styled(
                        format!("  {} ", translator.t("cpu.cache")),
                        Style::default().fg(theme.text_secondary),
                    ),
                    Span::styled(
                        format!("{} ", crate::utils::format_size(node.mem_cached_bytes)),
                        Style::default().fg(theme.text),
                    ),
                    Span::styled(
                        format!("| {} ", translator.t("cpu.free")),
                        Style::default().fg(theme.text_secondary),
                    ),
                    Span::styled(
                        crate::utils::format_size(node.mem_free_bytes),
                        Style::default().fg(theme.text),
                    ),
                ]));
            }
            if let (Some(h), Some(m)) = (node.numa_hit, node.numa_miss) {
                let total = h + m;
                let hit_ratio = if total > 0 {
                    (h as f64 / total as f64) * 100.0
                } else {
                    100.0
                };
                numa_lines.push(Line::from(vec![
                    Span::styled(
                        format!("  {} ", translator.t("cpu.hits")),
                        Style::default()
                            .fg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        format!("{:.1}%", hit_ratio),
                        Style::default()
                            .fg(if hit_ratio > 95.0 {
                                theme.success
                            } else {
                                theme.warning
                            })
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        format!(" {}", translator.t("cpu.locality")),
                        Style::default().fg(theme.text),
                    ),
                    Span::styled(
                        if m == 0 {
                            " (Local)".to_string()
                        } else {
                            format!(" ({}/{} hit/miss)", h, m)
                        },
                        Style::default().fg(theme.text_secondary),
                    ),
                ]));
            }
            if numa_nodes.len() == 1 {
                numa_lines.push(Line::from(vec![
                    Span::styled(
                        "  Mode: ",
                        Style::default()
                            .fg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        translator.t("cpu.smp_mode"),
                        Style::default().fg(theme.text_secondary),
                    ),
                ]));
            }
            if numa_nodes.len() > 1 {
                numa_lines.push(Line::raw(""));
            }
        }

        let numa_title = if numa_nodes.len() == 1 {
            format!(" {} ", translator.t("cpu.numa_locality"))
        } else {
            format!(" {} ", translator.t("cpu.numa_arch"))
        };

        let numa_block = Block::default()
            .title(numa_title)
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border));

        f.render_widget(Paragraph::new(numa_lines).block(numa_block), top_chunks[2]);
    }

    let inner_area = chunks[1];
    let num_cores = cores.len();
    let available_width = inner_area.width.saturating_sub(2);
    let available_height = inner_area.height.saturating_sub(2);

    let mut use_compact = num_cores > 24;
    let mut cores_per_row = 1u16;
    let mut rows_needed = 1u16;
    let mut row_height = 3u16;

    if !use_compact {
        let max_rows_by_height = (available_height / 3).max(1);
        let min_card_w: u16 = 20;

        let mut best_score = i64::MIN;
        let mut best_cfg = None;

        for r in 1..=max_rows_by_height.min(num_cores as u16) {
            let cols = (num_cores as u16).div_ceil(r);
            let col_w = available_width / cols.max(1);
            if col_w >= min_card_w {
                let row_h = (available_height / r).clamp(3, 5);
                let empty_slots = (r * cols).saturating_sub(num_cores as u16);
                let h_score = match row_h {
                    4 => 50,
                    5 => 45,
                    3 => 20,
                    _ => 0,
                };
                let w_score = if (24..=45).contains(&col_w) { 40 } else { 15 };
                let balance_score = 100 - (empty_slots as i64 * 35);
                let total_score = h_score + w_score + balance_score;
                if total_score > best_score {
                    best_score = total_score;
                    best_cfg = Some((r, cols, row_h));
                }
            }
        }

        if let Some((r, cols, rh)) = best_cfg {
            rows_needed = r;
            cores_per_row = cols;
            row_height = rh;
        } else {
            use_compact = true;
        }
    }

    if use_compact {
        let compact_col_width = 22;
        let cols = (available_width / compact_col_width).clamp(2, 8);
        rows_needed = (num_cores as u16).div_ceil(cols);
        cores_per_row = cols;
        row_height = 1;
    }

    let visible_rows = (available_height / row_height) as usize;
    let max_scroll = (rows_needed as usize).saturating_sub(visible_rows);
    let current_scroll = state.cpu_cores_scroll.min(max_scroll);

    let title = if rows_needed as usize > visible_rows {
        let start_row = current_scroll + 1;
        let end_row = (current_scroll + visible_rows).min(rows_needed as usize);
        format!(
            " {} ({} {}) [Rows {}-{} of {} | {}] ",
            translator.t("cpu.detailed_cores"),
            num_cores,
            translator.t("info.cores"),
            start_row,
            end_row,
            rows_needed,
            translator.t("cpu.scroll_hint")
        )
    } else {
        format!(
            " {} ({} {}) ",
            translator.t("cpu.detailed_cores"),
            num_cores,
            translator.t("info.cores")
        )
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(crate::term::widgets::BorderType::Rounded)
        .border_style(Style::default().fg(theme.border));

    let grid_area = block.inner(inner_area);
    f.render_widget(block, inner_area);

    if rows_needed == 0 || grid_area.height == 0 {
        return;
    }

    let rows_to_render = visible_rows.min((rows_needed as usize).saturating_sub(current_scroll));
    let row_constraints: Vec<Constraint> = (0..rows_to_render)
        .map(|_| Constraint::Length(row_height))
        .collect();

    let rows_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(row_constraints)
        .split(grid_area);

    for (display_idx, row_area) in rows_layout.iter().enumerate() {
        let row_idx = current_scroll + display_idx;
        let start_core = row_idx * cores_per_row as usize;
        if start_core >= num_cores {
            break;
        }

        let cores_in_this_row = (num_cores - start_core).min(cores_per_row as usize);
        let core_constraints =
            vec![Constraint::Ratio(1, cores_per_row as u32); cores_per_row as usize];

        let cores_layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(core_constraints)
            .split(*row_area);

        for (i, core_area) in cores_layout.iter().take(cores_in_this_row).enumerate() {
            let core_idx = start_core + i;
            let core = &cores[core_idx];
            let core_color = get_usage_color(core.usage);

            let core_label = if is_multi_numa {
                let numa_id = numa_nodes
                    .iter()
                    .find(|n| n.cpus.contains(&core_idx))
                    .map(|n| n.id)
                    .unwrap_or(0);
                format!("N{}:C{:02}", numa_id, core_idx)
            } else {
                format!("C{:02}", core_idx)
            };

            if use_compact {
                let bar_len: usize = 6;
                let filled =
                    ((core.usage.clamp(0.0, 100.0) / 100.0) * bar_len as f32).round() as usize;

                let temp_str = core
                    .temp
                    .map(|t| {
                        format!(
                            " {}",
                            crate::utils::format_temp_int(t, state.temp_unit_fahrenheit)
                        )
                    })
                    .unwrap_or_default();

                let mut spans = vec![Span::styled(
                    format!(" {} ", core_label),
                    Style::default()
                        .bg(core_color)
                        .fg(Color::Black)
                        .add_modifier(Modifier::BOLD),
                )];
                if core_area.width >= 24 {
                    spans.push(Span::raw(" "));
                    spans.extend(inline_bar_spans(filled, bar_len, core_color));
                    spans.push(Span::styled(
                        format!(" {:>4.1}%", core.usage),
                        Style::default().fg(core_color).add_modifier(Modifier::BOLD),
                    ));
                    spans.push(Span::styled(
                        format!(" {:.1}G", core.freq as f64 / 1000.0),
                        Style::default().fg(theme.text_secondary),
                    ));
                    spans.push(Span::styled(
                        temp_str,
                        Style::default().fg(theme.text_secondary),
                    ));
                } else if core_area.width >= 18 {
                    spans.push(Span::raw(" "));
                    spans.extend(inline_bar_spans(filled, bar_len, core_color));
                    spans.push(Span::styled(
                        format!(" {:>4.1}%", core.usage),
                        Style::default().fg(core_color).add_modifier(Modifier::BOLD),
                    ));
                } else {
                    spans.push(Span::styled(
                        format!(" {:>4.0}%", core.usage),
                        Style::default().fg(core_color).add_modifier(Modifier::BOLD),
                    ));
                }

                f.render_widget(Paragraph::new(Line::from(spans)), *core_area);
            } else {
                let border_style = if core.usage > 80.0 {
                    Style::default().fg(theme.error)
                } else if core.usage > 50.0 {
                    Style::default().fg(theme.warning)
                } else {
                    Style::default().fg(theme.border)
                };

                let core_block = Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(border_style);

                let inner_core_area = core_block.inner(*core_area);
                f.render_widget(core_block, *core_area);

                let temp_str = core
                    .temp
                    .map(|t| {
                        format!(
                            " {}",
                            crate::utils::format_temp_int(t, state.temp_unit_fahrenheit)
                        )
                    })
                    .unwrap_or_default();

                if inner_core_area.height >= 2 {
                    let header_spans = vec![
                        Span::styled(
                            format!(" {} ", core_label),
                            Style::default()
                                .bg(core_color)
                                .fg(Color::Black)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(
                            format!(" {:.2} GHz", core.freq as f64 / 1000.0),
                            Style::default().fg(theme.text),
                        ),
                        Span::styled(
                            temp_str,
                            Style::default().fg(core
                                .temp
                                .map(get_usage_color)
                                .unwrap_or(theme.text_secondary)),
                        ),
                    ];

                    let bar_width = (inner_core_area.width as usize).saturating_sub(9);
                    let filled = if bar_width > 0 {
                        ((core.usage.clamp(0.0, 100.0) / 100.0) * bar_width as f32).round() as usize
                    } else {
                        0
                    };
                    let mut bar_spans = inline_bar_spans(filled, bar_width, core_color);
                    bar_spans.push(Span::styled(
                        format!(" {:>4.1}%", core.usage),
                        Style::default().fg(core_color).add_modifier(Modifier::BOLD),
                    ));

                    let mut lines = vec![Line::from(header_spans), Line::from(bar_spans)];

                    if inner_core_area.height >= 3 {
                        let load_tag = if core.usage < 15.0 {
                            translator.t("cpu.idle")
                        } else if core.usage < 65.0 {
                            translator.t("cpu.normal")
                        } else {
                            translator.t("cpu.heavy_load")
                        };
                        let sub_spans = vec![Span::styled(
                            format!("{}: {}", translator.t("label.load"), load_tag),
                            Style::default().fg(theme.text_secondary),
                        )];
                        lines.push(Line::from(sub_spans));
                    }

                    f.render_widget(Paragraph::new(lines), inner_core_area);
                } else {
                    let bar_len: usize = 6;
                    let filled =
                        ((core.usage.clamp(0.0, 100.0) / 100.0) * bar_len as f32).round() as usize;

                    let mut spans = vec![
                        Span::styled(
                            format!(" {} ", core_label),
                            Style::default()
                                .bg(core_color)
                                .fg(Color::Black)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::raw(" "),
                    ];
                    spans.extend(inline_bar_spans(filled, bar_len, core_color));
                    spans.push(Span::styled(
                        format!(" {:>4.1}%", core.usage),
                        Style::default().fg(core_color).add_modifier(Modifier::BOLD),
                    ));
                    spans.push(Span::styled(
                        format!(" {:.1}G", core.freq as f64 / 1000.0),
                        Style::default().fg(theme.text),
                    ));
                    spans.push(Span::styled(
                        temp_str,
                        Style::default().fg(theme.text_secondary),
                    ));

                    f.render_widget(Paragraph::new(Line::from(spans)), inner_core_area);
                }
            }
        }
    }
}
