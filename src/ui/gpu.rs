use super::*;

pub(super) fn render_gpu_tab(
    f: &mut Frame,
    state: &AppState,
    area: Rect,
    is_safe_mode: bool,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    if is_safe_mode {
        let message = Paragraph::new(translator.t("msg.gpu_disabled_safe"))
            .style(Style::default().fg(theme.text_secondary))
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .title(translator.t("title.gpu"))
                    .borders(Borders::ALL)
                    .border_type(crate::term::widgets::BorderType::Rounded)
                    .border_style(Style::default().fg(theme.text_secondary)),
            );
        f.render_widget(message, area);
        return;
    }

    let block = Block::default()
        .title(translator.t("title.gpu"))
        .borders(Borders::ALL)
        .border_type(crate::term::widgets::BorderType::Rounded)
        .border_style(Style::default().fg(theme.border));

    let inner_area = block.inner(area);
    f.render_widget(block, area);

    match &state.dynamic_data.gpus {
        Ok(gpus) if gpus.is_empty() => {
            let message = Paragraph::new(translator.t("msg.no_gpus_found"))
                .alignment(Alignment::Center)
                .style(Style::default().fg(theme.warning));
            f.render_widget(message, inner_area);
        }
        Ok(gpus) => {
            render_gpu_details(
                f,
                gpus,
                inner_area,
                state.selected_gpu_idx,
                theme,
                state.temp_unit_fahrenheit,
                translator,
            );
        }
        Err(e) => {
            let message = Paragraph::new(format!("GPU Error: {}", e))
                .alignment(Alignment::Center)
                .style(Style::default().fg(theme.error));
            f.render_widget(message, inner_area);
        }
    }
}

fn strip_brand_prefix<'a>(brand: &str, name: &'a str) -> &'a str {
    if name.len() > brand.len()
        && name.is_char_boundary(brand.len())
        && name[..brand.len()].eq_ignore_ascii_case(brand)
        && name[brand.len()..].starts_with(char::is_whitespace)
    {
        name[brand.len()..].trim_start()
    } else {
        name
    }
}

pub(super) fn render_gpu_details(
    f: &mut Frame,
    gpus: &[crate::types::GpuInfo],
    area: Rect,
    selected_idx: usize,
    theme: &crate::ui::colors::ColorScheme,
    fahrenheit: bool,
    translator: &Translator,
) {
    let num_gpus = gpus.len();
    if num_gpus == 0 {
        return;
    }

    let active_idx = selected_idx % num_gpus;
    if num_gpus == 1 {
        render_single_gpu(f, &gpus[0], area, 0, theme, fahrenheit, translator);
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(6)])
        .split(area);

    let mut spans = Vec::with_capacity(num_gpus * 2);
    for (i, gpu) in gpus.iter().enumerate() {
        let display_name = strip_brand_prefix(&gpu.brand, &gpu.name);
        let short_name = truncate_string(display_name, 26);
        let label = format!(" [{}] {} {} ", i, gpu.brand, short_name);
        let style = if i == active_idx {
            Style::default()
                .fg(Color::Black)
                .bg(theme.highlight)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.text_secondary)
        };
        spans.push(Span::styled(label, style));
        if i + 1 < num_gpus {
            spans.push(Span::styled(" | ", Style::default().fg(theme.border)));
        }
    }
    f.render_widget(Paragraph::new(Line::from(spans)), chunks[0]);

    render_single_gpu(
        f,
        &gpus[active_idx],
        chunks[1],
        active_idx,
        theme,
        fahrenheit,
        translator,
    );
}

pub(super) fn render_single_gpu(
    f: &mut Frame,
    gpu: &crate::types::GpuInfo,
    area: Rect,
    index: usize,
    theme: &crate::ui::colors::ColorScheme,
    fahrenheit: bool,
    translator: &Translator,
) {
    let temp_str = gpu
        .temperature
        .map(|t| crate::utils::format_temp_int(t as f32, fahrenheit))
        .unwrap_or_else(|| "N/A".to_string());
    let active_str = translator.t("status.active");
    let title = if gpu.runtime_suspended {
        format!(
            " GPU {} - {} [{}] ",
            index,
            temp_str,
            translator.t("gpu.suspended")
        )
    } else if gpu.is_throttling {
        format!(
            " GPU {} - {} [{}: {}] ",
            index,
            temp_str,
            translator.t("overview.throttled"),
            gpu.throttle_reasons.as_deref().unwrap_or(&active_str)
        )
    } else {
        format!(" GPU {} - {} ", index, temp_str)
    };

    let border_color = if gpu.runtime_suspended {
        theme.text_secondary
    } else if gpu.is_throttling {
        theme.warning
    } else {
        theme.border
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(crate::term::widgets::BorderType::Rounded)
        .border_style(Style::default().fg(border_color));

    let inner_area = block.inner(area);
    f.render_widget(block, area);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Percentage(22),
            Constraint::Percentage(22),
            Constraint::Min(8),
        ])
        .split(inner_area);

    let display_name = strip_brand_prefix(&gpu.brand, &gpu.name);
    let mut header_spans = vec![
        Span::styled(
            format!("{} ", gpu.brand),
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(display_name, Style::default().fg(theme.text)),
    ];
    if let Some(ref bus_id) = gpu.pci_bus_id {
        header_spans.push(Span::styled(
            format!(" [{}]", bus_id),
            Style::default().fg(theme.text_secondary),
        ));
    }
    if let Some(ref pstate) = gpu.pstate {
        header_spans.push(Span::styled(
            format!(" ({})", pstate),
            Style::default().fg(theme.info),
        ));
    }
    f.render_widget(Paragraph::new(Line::from(header_spans)), layout[0]);

    let util_color = get_usage_color(gpu.utilization as f32);
    let util_gauge = Gauge::default()
        .label(format!(
            "{}: {}%",
            translator.t("gpu.utilization"),
            gpu.utilization
        ))
        .gauge_style(Style::default().fg(util_color))
        .ratio(gpu.utilization as f64 / 100.0);
    f.render_widget(util_gauge, layout[1]);

    let data: Vec<(f64, f64)> = gpu
        .utilization_history
        .iter()
        .enumerate()
        .map(|(i, &u)| (i as f64, u as f64))
        .collect();

    let dataset = Dataset::default()
        .name(translator.t("gpu.utilization"))
        .marker(Marker::Braille)
        .graph_type(GraphType::Line)
        .style(Style::default().fg(util_color))
        .data(&data);

    let chart = Chart::new(vec![dataset])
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
        )
        .block(
            Block::default()
                .title(format!(" {} ", translator.t("gpu.util_history")))
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );
    f.render_widget(chart, layout[2]);

    let mem_data: Vec<(f64, f64)> = gpu
        .memory_history
        .iter()
        .enumerate()
        .map(|(i, &u)| (i as f64, u as f64))
        .collect();

    let mem_dataset = Dataset::default()
        .name(translator.t("title.memory"))
        .marker(Marker::Braille)
        .graph_type(GraphType::Line)
        .style(Style::default().fg(theme.accent))
        .data(&mem_data);

    let mem_chart = Chart::new(vec![mem_dataset])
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
        )
        .block(
            Block::default()
                .title(format!(" {} ", translator.t("gpu.mem_history")))
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );
    f.render_widget(mem_chart, layout[3]);

    let mem_percent = if gpu.memory_total > 0 {
        (gpu.memory_used as f64 / gpu.memory_total as f64 * 100.0) as f32
    } else {
        0.0
    };

    let cur_pcie = match (gpu.pci_link_gen, gpu.pci_link_width) {
        (Some(gen), Some(width)) => Some(format!("Gen {} x{}", gen, width)),
        (Some(gen), None) => Some(format!("Gen {}", gen)),
        _ => None,
    };
    let max_pcie = match (gpu.pci_link_gen_max, gpu.pci_link_width_max) {
        (Some(gen), Some(width)) => Some(format!("Gen {} x{}", gen, width)),
        (Some(gen), None) => Some(format!("Gen {}", gen)),
        _ => None,
    };
    let mut pcie_str = match (cur_pcie, max_pcie) {
        (Some(cur), Some(max)) if cur != max => format!("{} (Max {})", cur, max),
        (Some(cur), Some(_)) => format!("{} (Max)", cur),
        (Some(cur), None) => cur,
        (None, Some(max)) => format!("Max {}", max),
        (None, None) => "N/A".to_string(),
    };
    match (gpu.pcie_tx_kbps, gpu.pcie_rx_kbps) {
        (Some(tx), Some(rx)) if tx > 0 || rx > 0 => {
            pcie_str.push_str(&format!(
                " (TX {:.1} / RX {:.1} MB/s)",
                tx as f64 / 1024.0,
                rx as f64 / 1024.0
            ));
        }
        _ => {}
    }

    let mem_util_str = gpu
        .memory_utilization
        .map(|u| format!("{}% (eng)", u))
        .unwrap_or_else(|| "N/A".to_string());

    let mem_usage_str = if gpu.memory_total == 0 && gpu.memory_used == 0 {
        "N/A".to_string()
    } else {
        format!(
            "{} / {} ({:.1}%)",
            format_size(gpu.memory_used),
            format_size(gpu.memory_total),
            mem_percent
        )
    };

    let core_clock_str = if gpu.graphics_clock == 0 && gpu.max_graphics_clock.is_none() {
        "N/A".to_string()
    } else {
        match gpu.max_graphics_clock {
            Some(max_mhz) if max_mhz > 0 => format!("{} / {} MHz", gpu.graphics_clock, max_mhz),
            _ => format!("{} MHz", gpu.graphics_clock),
        }
    };
    let mem_clock_str = if gpu.memory_clock == 0 && gpu.max_memory_clock.is_none() {
        "N/A".to_string()
    } else {
        match gpu.max_memory_clock {
            Some(max_mhz) if max_mhz > 0 => format!("{} / {} MHz", gpu.memory_clock, max_mhz),
            _ => format!("{} MHz", gpu.memory_clock),
        }
    };

    let power_str = if gpu.power_usage == 0 && gpu.power_limit.is_none() {
        "N/A".to_string()
    } else if let Some(limit) = gpu.power_limit {
        format!(
            "{:.1} W / {:.1} W",
            gpu.power_usage as f64 / 1000.0,
            limit as f64 / 1000.0
        )
    } else {
        format!("{:.2} W", gpu.power_usage as f64 / 1000.0)
    };

    let throttle_cell = if gpu.is_throttling {
        Cell::from(Span::styled(
            gpu.throttle_reasons.as_deref().unwrap_or(&active_str),
            Style::default()
                .fg(theme.error)
                .add_modifier(Modifier::BOLD),
        ))
    } else {
        Cell::from(Span::styled(
            gpu.throttle_reasons.as_deref().unwrap_or("None"),
            Style::default().fg(theme.success),
        ))
    };

    let fan_str = if let Some(fan) = gpu.fan_speed {
        if let Some(rpm) = gpu.fan_rpm {
            format!("{}% ({} RPM)", fan, rpm)
        } else {
            format!("{}%", fan)
        }
    } else if let Some(rpm) = gpu.fan_rpm {
        format!("{} RPM", rpm)
    } else {
        "N/A".to_string()
    };

    let pstate_str = gpu.pstate.clone().unwrap_or_else(|| "N/A".to_string());
    let enc_dec_str = match (gpu.encoder_utilization, gpu.decoder_utilization) {
        (Some(e), Some(d)) => format!("{}% / {}%", e, d),
        (Some(e), None) => format!("{}% / N/A", e),
        (None, Some(d)) => format!("N/A / {}%", d),
        (None, None) => "N/A".to_string(),
    };
    let volt_str = gpu
        .voltage_mv
        .map(|mv| format!("{} mV", mv))
        .unwrap_or_else(|| "N/A".to_string());
    let gtt_str = match (gpu.gtt_used, gpu.gtt_total) {
        (Some(u), Some(t)) => format!("{} / {}", format_size(u), format_size(t)),
        (Some(u), None) => format_size(u),
        (None, Some(t)) => format!("N/A / {}", format_size(t)),
        (None, None) => "N/A".to_string(),
    };

    let mut table_rows = vec![
        Row::new(vec![
            Cell::from(Span::styled(
                translator.t("gpu.mem_usage"),
                Style::default().fg(theme.accent),
            )),
            Cell::from(mem_usage_str),
            Cell::from(Span::styled(
                translator.t("gpu.core_clock"),
                Style::default().fg(theme.accent),
            )),
            Cell::from(core_clock_str),
        ]),
        Row::new(vec![
            Cell::from(Span::styled(
                translator.t("gpu.mem_engine"),
                Style::default().fg(theme.accent),
            )),
            Cell::from(mem_util_str),
            Cell::from(Span::styled(
                translator.t("gpu.mem_clock"),
                Style::default().fg(theme.accent),
            )),
            Cell::from(mem_clock_str),
        ]),
        Row::new(vec![
            Cell::from(Span::styled(
                translator.t("gpu.power_draw_lim"),
                Style::default().fg(theme.accent),
            )),
            Cell::from(power_str),
            Cell::from(Span::styled(
                translator.t("gpu.pcie_link"),
                Style::default().fg(theme.accent),
            )),
            Cell::from(pcie_str),
        ]),
        Row::new(vec![
            Cell::from(Span::styled(
                translator.t("gpu.throttling"),
                Style::default().fg(theme.accent),
            )),
            throttle_cell,
            Cell::from(Span::styled(
                translator.t("gpu.fan_speed"),
                Style::default().fg(theme.accent),
            )),
            Cell::from(fan_str),
        ]),
        Row::new(vec![
            Cell::from(Span::styled(
                translator.t("gpu.driver"),
                Style::default().fg(theme.accent),
            )),
            Cell::from(gpu.driver_version.clone()),
            Cell::from(Span::styled(
                translator.t("gpu.brand"),
                Style::default().fg(theme.accent),
            )),
            Cell::from(gpu.brand.clone()),
        ]),
        Row::new(vec![
            Cell::from(Span::styled(
                translator.t("gpu.pstate"),
                Style::default().fg(theme.accent),
            )),
            Cell::from(pstate_str),
            Cell::from(Span::styled(
                translator.t("gpu.enc_dec"),
                Style::default().fg(theme.accent),
            )),
            Cell::from(enc_dec_str),
        ]),
        Row::new(vec![
            Cell::from(Span::styled(
                translator.t("gpu.voltage"),
                Style::default().fg(theme.accent),
            )),
            Cell::from(volt_str),
            Cell::from(Span::styled(
                translator.t("gpu.shared_mem"),
                Style::default().fg(theme.accent),
            )),
            Cell::from(gtt_str),
        ]),
    ];

    if gpu.memory_temperature.is_some() || gpu.junction_temp.is_some() {
        table_rows.push(Row::new(vec![
            Cell::from(Span::styled(
                translator.t("gpu.vram_temp"),
                Style::default().fg(theme.accent),
            )),
            Cell::from(
                gpu.memory_temperature
                    .map(|t| crate::utils::format_temp_int(t as f32, fahrenheit))
                    .unwrap_or_else(|| "N/A".to_string()),
            ),
            Cell::from(Span::styled(
                translator.t("gpu.junction_temp"),
                Style::default().fg(theme.accent),
            )),
            Cell::from(
                gpu.junction_temp
                    .map(|t| crate::utils::format_temp_int(t as f32, fahrenheit))
                    .unwrap_or_else(|| "N/A".to_string()),
            ),
        ]));
    }

    let metrics_height = table_rows.len() as u16;
    let show_proc_table = !gpu.gpu_processes.is_empty() && layout[4].height >= metrics_height + 4;
    let (metrics_area, proc_area) = if show_proc_table {
        let bottom = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(metrics_height), Constraint::Min(4)])
            .split(layout[4]);
        (bottom[0], Some(bottom[1]))
    } else {
        (layout[4], None)
    };

    let table = Table::new(
        table_rows,
        [
            Constraint::Percentage(20),
            Constraint::Percentage(30),
            Constraint::Percentage(20),
            Constraint::Percentage(30),
        ],
    )
    .block(Block::default().borders(Borders::NONE));

    f.render_widget(table, metrics_area);

    if let Some(p_area) = proc_area {
        let header = Row::new(vec![
            Cell::from(Span::styled(
                "PID",
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            )),
            Cell::from(Span::styled(
                translator.t("header.name"),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            )),
            Cell::from(Span::styled(
                translator.t("gpu.proc_type"),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            )),
            Cell::from(Span::styled(
                "VRAM",
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            )),
            Cell::from(Span::styled(
                "GTT",
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            )),
        ]);

        let proc_rows: Vec<Row> = gpu
            .gpu_processes
            .iter()
            .take(p_area.height.saturating_sub(3) as usize)
            .map(|p| {
                Row::new(vec![
                    Cell::from(p.pid.to_string()),
                    Cell::from(truncate_string(&p.name, 24)),
                    Cell::from(p.kind.clone()),
                    Cell::from(if p.vram_bytes > 0 {
                        format_size(p.vram_bytes)
                    } else {
                        "-".to_string()
                    }),
                    Cell::from(if p.gtt_bytes > 0 {
                        format_size(p.gtt_bytes)
                    } else {
                        "-".to_string()
                    }),
                ])
            })
            .collect();

        let proc_table = Table::new(
            proc_rows,
            [
                Constraint::Length(8),
                Constraint::Min(14),
                Constraint::Length(6),
                Constraint::Length(11),
                Constraint::Length(11),
            ],
        )
        .header(header)
        .block(
            Block::default()
                .title(format!(
                    " {} ({}) ",
                    translator.t("gpu.processes"),
                    gpu.gpu_processes.len()
                ))
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );
        f.render_widget(proc_table, p_area);
    }
}
