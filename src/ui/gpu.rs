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

pub(super) fn render_gpu_details(
    f: &mut Frame,
    gpus: &[crate::types::GpuInfo],
    area: Rect,
    theme: &crate::ui::colors::ColorScheme,
    fahrenheit: bool,
    translator: &Translator,
) {
    let num_gpus = gpus.len();
    if num_gpus == 0 {
        return;
    }

    let constraints: Vec<Constraint> = (0..num_gpus)
        .map(|_| Constraint::Ratio(1, num_gpus as u32))
        .collect();

    let gpu_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(area);

    for (i, gpu) in gpus.iter().enumerate() {
        if i >= gpu_layout.len() {
            continue;
        }

        render_single_gpu(f, gpu, gpu_layout[i], i, theme, fahrenheit, translator);
    }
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
    let temp_str = crate::utils::format_temp_int(gpu.temperature as f32, fahrenheit);
    let active_str = translator.t("status.active");
    let title = if gpu.is_throttling {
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

    let border_color = if gpu.is_throttling {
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
            Constraint::Percentage(30),
            Constraint::Percentage(30),
            Constraint::Min(5),
        ])
        .split(inner_area);

    let name_line = Line::from(vec![
        Span::styled(
            format!("{} ", gpu.brand),
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(&gpu.name, Style::default().fg(theme.text)),
    ]);
    f.render_widget(Paragraph::new(name_line), layout[0]);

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
    let pcie_str = match (cur_pcie, max_pcie) {
        (Some(cur), Some(max)) if cur != max => format!("{} (Max {})", cur, max),
        (Some(cur), Some(_)) => format!("{} (Max)", cur),
        (Some(cur), None) => cur,
        (None, Some(max)) => format!("Max {}", max),
        (None, None) => "N/A".to_string(),
    };

    let mem_util_str = gpu
        .memory_utilization
        .map(|u| format!("{}% (eng)", u))
        .unwrap_or_else(|| "N/A".to_string());

    let power_str = if let Some(limit) = gpu.power_limit {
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

    let mut table_rows = vec![
        Row::new(vec![
            Cell::from(Span::styled(
                translator.t("gpu.mem_usage"),
                Style::default().fg(theme.accent),
            )),
            Cell::from(format!(
                "{} / {} ({:.1}%)",
                format_size(gpu.memory_used),
                format_size(gpu.memory_total),
                mem_percent
            )),
            Cell::from(Span::styled(
                translator.t("gpu.core_clock"),
                Style::default().fg(theme.accent),
            )),
            Cell::from(format!("{} MHz", gpu.graphics_clock)),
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
            Cell::from(format!("{} MHz", gpu.memory_clock)),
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
    ];

    if let Some(temp) = gpu.memory_temperature {
        table_rows.push(Row::new(vec![
            Cell::from(Span::styled(
                translator.t("gpu.vram_temp"),
                Style::default().fg(theme.accent),
            )),
            Cell::from(crate::utils::format_temp_int(temp as f32, fahrenheit)),
            Cell::from(Span::styled(
                translator.t("gpu.junction_temp"),
                Style::default().fg(theme.accent),
            )),
            Cell::from(
                gpu.vram_temp
                    .map(|t| crate::utils::format_temp_int(t as f32, fahrenheit))
                    .unwrap_or_else(|| "N/A".to_string()),
            ),
        ]));
    } else if let Some(junc) = gpu.vram_temp {
        table_rows.push(Row::new(vec![
            Cell::from(Span::styled(
                translator.t("gpu.junction_temp"),
                Style::default().fg(theme.accent),
            )),
            Cell::from(crate::utils::format_temp_int(junc as f32, fahrenheit)),
            Cell::from(""),
            Cell::from(""),
        ]));
    }

    if !gpu.gpu_processes.is_empty() {
        let top_procs: Vec<String> = gpu
            .gpu_processes
            .iter()
            .take(3)
            .map(|(pid, vram)| {
                if *vram > 0 {
                    format!("PID {} ({})", pid, format_size(*vram))
                } else {
                    format!("PID {}", pid)
                }
            })
            .collect();
        table_rows.push(Row::new(vec![
            Cell::from(Span::styled("GPU Procs", Style::default().fg(theme.accent))),
            Cell::from(format!("{} active", gpu.gpu_processes.len())),
            Cell::from(Span::styled("Top VRAM", Style::default().fg(theme.accent))),
            Cell::from(top_procs.join(", ")),
        ]));
    }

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

    f.render_widget(table, layout[4]);
}
