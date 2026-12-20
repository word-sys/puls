use super::*;

pub(super) fn render_dashboard_cpu_chart(
    f: &mut Frame,
    state: &AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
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
        .marker(Marker::Braille)
        .graph_type(GraphType::Line)
        .style(Style::default().fg(theme.primary))
        .data(&history_data)];

    let chart = Chart::new(datasets)
        .block(
            Block::default()
                .title(format!(" {} ", translator.t("dashboard.cpu_history")))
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
    f.render_widget(chart, area);
}

pub(super) fn render_dashboard_mem_chart(
    f: &mut Frame,
    state: &AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let history_data: Vec<(f64, f64)> = state
        .dynamic_data
        .global_usage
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
    f.render_widget(chart, area);
}

pub(super) fn render_top_processes(
    f: &mut Frame,
    state: &AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let mut processes = state.dynamic_data.processes.clone();
    processes.truncate(5);

    let header_name = translator.t("header.name");
    let header_cpu = translator.t("header.cpu");
    let header_memory = translator.t("header.memory");

    let rows = processes.iter().map(|p| {
        Row::new(vec![
            truncate_string(&p.name, 25),
            format!("{:.2}%", p.cpu),
            crate::utils::format_size(p.mem),
        ])
        .style(Style::default().fg(theme.text))
    });

    let table = Table::new(
        rows,
        [
            Constraint::Min(20),
            Constraint::Length(8),
            Constraint::Length(10),
        ],
    )
    .header(
        Row::new(vec![header_name, header_cpu, header_memory])
            .style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            )
            .bottom_margin(1),
    )
    .block(
        Block::default()
            .title(format!(" {} ", translator.t("dashboard.top_processes")))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border)),
    );

    f.render_widget(table, area);
}

pub(super) fn render_dashboard_storage(
    f: &mut Frame,
    state: &AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let disks = &state.dynamic_data.disks;
    let block = Block::default()
        .title(format!(" {} ", translator.t("dashboard.storage")))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.border));

    let inner_area = block.inner(area);
    f.render_widget(block, area);

    let disk_count = disks.len().min(3);
    if disk_count == 0 {
        return;
    }

    let constraints: Vec<Constraint> = (0..disk_count).map(|_| Constraint::Length(3)).collect();
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(inner_area);

    for (i, disk) in disks.iter().take(disk_count).enumerate() {
        let usage_percent = if disk.total > 0 {
            (disk.used as f64 / disk.total as f64 * 100.0) as f32
        } else {
            0.0
        };
        let label = format!(
            "{} — {:.1}% ({} / {})",
            disk.name,
            usage_percent,
            format_size(disk.used),
            format_size(disk.total)
        );
        let gauge = Gauge::default()
            .gauge_style(Style::default().fg(get_usage_color(usage_percent)))
            .percent(usage_percent as u16)
            .label(label);
        f.render_widget(gauge, layout[i]);
    }
}

pub(super) fn render_pinned_strip(
    f: &mut Frame,
    state: &AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let mut spans = Vec::new();
    for (idx, name) in state.pinned_processes.iter().enumerate() {
        if idx > 0 {
            spans.push(Span::styled(
                " | ",
                Style::default().fg(theme.text_secondary),
            ));
        }
        if let Some(p) = state
            .dynamic_data
            .processes
            .iter()
            .find(|proc_info| &proc_info.name == name)
        {
            spans.push(Span::styled(
                format!("★ {} ", p.name),
                Style::default()
                    .fg(theme.highlight)
                    .add_modifier(Modifier::BOLD),
            ));
            spans.push(Span::styled(
                format!("{:.1}% {}", p.cpu, format_size(p.mem)),
                Style::default().fg(get_usage_color(p.cpu)),
            ));
        } else {
            spans.push(Span::styled(
                format!("★ {} (off)", name),
                Style::default().fg(theme.text_secondary),
            ));
        }
    }
    for name in &state.pinned_services {
        if !spans.is_empty() {
            spans.push(Span::styled(
                " | ",
                Style::default().fg(theme.text_secondary),
            ));
        }
        if let Some(s) = state.services.iter().find(|svc| &svc.name == name) {
            let col = if s.status.eq_ignore_ascii_case("running")
                || s.status.eq_ignore_ascii_case("active")
            {
                theme.success
            } else if s.status.to_ascii_lowercase().contains("fail") {
                theme.error
            } else {
                theme.warning
            };
            spans.push(Span::styled(
                format!("◆ {} ", s.name),
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ));
            spans.push(Span::styled(s.status.clone(), Style::default().fg(col)));
        } else {
            spans.push(Span::styled(
                format!("◆ {} (?)", name),
                Style::default().fg(theme.text_secondary),
            ));
        }
    }

    let p = Paragraph::new(Line::from(spans)).block(
        Block::default()
            .title(format!(" {} ", translator.t("dashboard.pinned")))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border)),
    );
    f.render_widget(p, area);
}

pub(super) fn render_dashboard_tab(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let has_pins = !state.pinned_processes.is_empty() || !state.pinned_services.is_empty();

    if area.width < 76 || area.height < 18 {
        let mut constraints = vec![Constraint::Length(3)];
        if has_pins {
            constraints.push(Constraint::Length(3));
        }
        constraints.push(Constraint::Min(4));
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints(constraints)
            .split(area);
        let mut idx = 0;
        render_system_status(f, state, chunks[idx], translator, theme);
        idx += 1;
        if has_pins {
            render_pinned_strip(f, state, chunks[idx], translator, theme);
            idx += 1;
        }
        render_top_processes(f, state, chunks[idx], translator, theme);
        return;
    }

    let mut constraints = vec![Constraint::Length(3)];
    if has_pins {
        constraints.push(Constraint::Length(3));
    }
    constraints.push(Constraint::Length(5));
    constraints.push(Constraint::Percentage(40));
    constraints.push(Constraint::Min(10));

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(area);

    let mut idx = 0;
    render_system_status(f, state, chunks[idx], translator, theme);
    idx += 1;
    if has_pins {
        render_pinned_strip(f, state, chunks[idx], translator, theme);
        idx += 1;
    }
    render_dashboard_diagnostics(f, state, chunks[idx], translator, theme);
    idx += 1;

    let chart_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[idx]);
    idx += 1;

    render_dashboard_cpu_chart(f, state, chart_chunks[0], translator, theme);
    render_dashboard_mem_chart(f, state, chart_chunks[1], translator, theme);

    let bottom_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(35),
            Constraint::Percentage(35),
            Constraint::Percentage(30),
        ])
        .split(chunks[idx]);

    render_top_processes(f, state, bottom_chunks[0], translator, theme);
    render_dashboard_storage(f, state, bottom_chunks[1], translator, theme);
    render_container_table(f, state, bottom_chunks[2], translator, theme);
}

pub(super) fn render_dashboard_diagnostics(
    f: &mut Frame,
    state: &AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let mut alerts = Vec::new();

    let failed_services: Vec<String> = state
        .services
        .iter()
        .filter(|s| s.status == "Failed")
        .map(|s| s.name.clone())
        .collect();
    if !failed_services.is_empty() {
        alerts.push(format!(
            "{}: {}",
            translator.t("msg.failed_service"),
            failed_services.join(", ")
        ));
    }

    let critical_disks: Vec<String> = state
        .dynamic_data
        .disks
        .iter()
        .filter(|d| d.total > 0 && (d.used as f64 / d.total as f64) > 0.90)
        .map(|d| {
            format!(
                "{} ({:.0}%)",
                d.name,
                (d.used as f64 / d.total as f64) * 100.0
            )
        })
        .collect();
    if !critical_disks.is_empty() {
        alerts.push(format!(
            "{}: {}",
            translator.t("msg.critical_storage"),
            critical_disks.join(", ")
        ));
    }

    if let Some(temp) = state.dynamic_data.temperatures.cpu_temp {
        if temp > 80.0 {
            alerts.push(format!(
                "{}: {:.0}°C",
                translator.t("msg.high_cpu_temp"),
                temp
            ));
        }
    }

    let usage = &state.dynamic_data.global_usage;
    let mem_percent = if usage.mem_total > 0 {
        (usage.mem_used as f64 / usage.mem_total as f64) * 100.0
    } else {
        0.0
    };
    if mem_percent > 90.0 {
        alerts.push(format!(
            "{}: {:.0}%",
            translator.t("msg.high_mem_pressure"),
            mem_percent
        ));
    }

    let psi = &state.dynamic_data.pressure;
    if psi.available {
        if psi.cpu.some_avg10 >= 25.0 {
            alerts.push(format!("CPU Stall (PSI): {:.1}%", psi.cpu.some_avg10));
        }
        if psi.memory.full_avg10 >= 5.0 || psi.memory.some_avg10 >= 20.0 {
            alerts.push(format!(
                "Mem Stall (PSI): {:.1}%/{:.1}%",
                psi.memory.some_avg10, psi.memory.full_avg10
            ));
        }
        if psi.io.full_avg10 >= 10.0 || psi.io.some_avg10 >= 25.0 {
            alerts.push(format!(
                "I/O Stall (PSI): {:.1}%/{:.1}%",
                psi.io.some_avg10, psi.io.full_avg10
            ));
        }
    }

    if !state.alerts.oom_kills.is_empty() {
        let latest = &state.alerts.oom_kills[0];
        alerts.push(format!("OOM Kill: {}", latest.process));
    }
    if let Some(d) = state
        .alerts
        .disk_predictions
        .iter()
        .find(|p| p.hours_to_full <= state.alert_rules.disk_eta_warn_hours)
    {
        alerts.push(format!(
            "Disk {} full ETA {}",
            d.mount,
            crate::alerts::format_eta_hours(d.hours_to_full)
        ));
    }
    if !state.alerts.anomalies.is_empty() {
        alerts.push(format!("Anomalies: {}", state.alerts.anomalies.len()));
    }
    if !state.alerts.leak_suspects.is_empty() {
        alerts.push(format!(
            "Leak suspects: {}",
            state.alerts.leak_suspects.len()
        ));
    }

    let (widget_text, block_style, text_color) = if alerts.is_empty() {
        let psi_inline = if psi.available {
            format!(
                "  |  PSI(10s) CPU: {:.1}%  MEM: {:.1}%  IO: {:.1}%",
                psi.cpu.some_avg10, psi.memory.some_avg10, psi.io.some_avg10
            )
        } else {
            String::new()
        };
        (
            format!(
                " * {}: {}{}",
                translator.t("title.diagnostics"),
                translator.t("msg.diagnostics_nominal"),
                psi_inline
            ),
            Style::default().fg(theme.success),
            theme.success,
        )
    } else {
        (
            format!(
                " [*] {}: {} alerts active\n {}",
                translator.t("title.diagnostics"),
                alerts.len(),
                alerts
                    .iter()
                    .map(|a| format!("- {}", a))
                    .collect::<Vec<_>>()
                    .join(" | ")
            ),
            Style::default().fg(theme.error),
            theme.error,
        )
    };

    let diagnostics_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(block_style);

    let paragraph = Paragraph::new(widget_text)
        .block(diagnostics_block)
        .style(Style::default().fg(text_color))
        .alignment(Alignment::Left)
        .wrap(crate::term::widgets::Wrap { trim: true });

    f.render_widget(paragraph, area);
}
