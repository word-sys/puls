use super::*;

pub(super) fn render_compact_tab_bar(
    f: &mut Frame,
    state: &AppState,
    area: Rect,
    is_safe_mode: bool,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let tab_titles: Vec<Line> = [
        "tab.dashboard",
        "tab.process",
        "tab.cpu",
        "tab.memory",
        "tab.disks",
        "tab.network",
        "tab.gpu",
        "tab.system",
        "tab.services",
        "tab.logs",
        "tab.config",
        "tab.containers",
        "tab.sensors",
        "tab.cgroups",
    ]
    .iter()
    .enumerate()
    .map(|(i, &key)| {
        let title = translator.t(key);
        let style = if is_safe_mode && (i == 5 || i == 6 || i == 8 || i == 9 || i == 10) {
            Style::default().fg(theme.text_secondary)
        } else if i == state.active_tab {
            Style::default()
                .fg(theme.highlight)
                .add_modifier(Modifier::BOLD | Modifier::REVERSED)
        } else {
            Style::default().fg(theme.text)
        };
        Line::from(Span::styled(title, style))
    })
    .collect();
    let tabs = Tabs::new(tab_titles)
        .select(state.active_tab)
        .divider(" ")
        .highlight_style(
            Style::default()
                .fg(theme.highlight)
                .add_modifier(Modifier::BOLD | Modifier::REVERSED),
        );
    f.render_widget(tabs, area);
}

pub(super) fn render_compact_summary_bar(
    f: &mut Frame,
    state: &AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let usage = &state.dynamic_data.global_usage;
    let mem_pct = if usage.mem_total > 0 {
        (usage.mem_used as f64 / usage.mem_total as f64) * 100.0
    } else {
        0.0
    };
    let gpu_str = usage
        .gpu_util
        .map(|g| format!("{}%", g))
        .unwrap_or_else(|| "N/A".to_string());
    let temp_str = state
        .dynamic_data
        .temperatures
        .cpu_temp
        .map(|t| {
            format!(
                " {}",
                crate::utils::format_temp_int(t, state.temp_unit_fahrenheit)
            )
        })
        .unwrap_or_default();
    let line = Line::from(vec![
        Span::styled(
            format!(
                "{}: {:.0}%{} ",
                translator.t("title.cpu"),
                usage.cpu,
                temp_str
            ),
            Style::default()
                .fg(get_usage_color(usage.cpu))
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw("| "),
        Span::styled(
            format!(
                "{}: {} ({:.0}%) ",
                translator.t("title.memory"),
                format_size(usage.mem_used),
                mem_pct
            ),
            Style::default().fg(get_usage_color(mem_pct as f32)),
        ),
        Span::raw("| "),
        Span::styled(
            format!("{}: {} ", translator.t("title.gpu"), gpu_str),
            Style::default().fg(theme.primary),
        ),
        Span::raw("| "),
        Span::styled(
            format!(
                "v{} ^{} ",
                format_rate(usage.net_down),
                format_rate(usage.net_up)
            ),
            Style::default().fg(theme.accent),
        ),
        Span::raw("| "),
        Span::styled(
            format!(
                "R:{} W:{}",
                format_rate(usage.disk_read),
                format_rate(usage.disk_write)
            ),
            Style::default().fg(theme.warning),
        ),
    ]);
    f.render_widget(Paragraph::new(line), area);
}

pub(super) fn render_alert_banner(
    f: &mut Frame,
    state: &AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let Some(top) = state
        .alerts
        .active
        .iter()
        .max_by_key(|ev| ev.severity)
        .or_else(|| state.alerts.active.first())
    else {
        return;
    };
    let color = match top.severity {
        crate::alerts::AlertSeverity::Critical => theme.error,
        crate::alerts::AlertSeverity::Warning => theme.warning,
        crate::alerts::AlertSeverity::Info => theme.info,
    };
    let extra = state.alerts.active.len().saturating_sub(1);
    let extra_str = if extra > 0 {
        format!(" (+{})", extra)
    } else {
        String::new()
    };
    let prefix = translator.t("alerts.banner_prefix").replacen(
        "{}",
        &state.alerts.active.len().to_string(),
        1,
    );
    let text = format!(
        " ! {} [{}] {}{} | {} ",
        prefix,
        top.severity.as_str(),
        top.message,
        extra_str,
        translator.t("alerts.banner_hint")
    );
    let p = Paragraph::new(truncate_string(&text, area.width as usize))
        .style(Style::default().fg(color).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Left);
    f.render_widget(p, area);
}

pub(super) fn render_tab_bar(
    f: &mut Frame,
    state: &AppState,
    area: Rect,
    is_safe_mode: bool,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let tab_titles: Vec<Line> = [
        "tab.dashboard",
        "tab.process",
        "tab.cpu",
        "tab.memory",
        "tab.disks",
        "tab.network",
        "tab.gpu",
        "tab.system",
        "tab.services",
        "tab.logs",
        "tab.config",
        "tab.containers",
        "tab.sensors",
        "tab.cgroups",
    ]
    .iter()
    .enumerate()
    .map(|(i, &key)| {
        let title = translator.t(key);
        let style = if is_safe_mode && (i == 5 || i == 6 || i == 8 || i == 9 || i == 10) {
            Style::default().fg(theme.text_secondary)
        } else if i == state.active_tab {
            Style::default()
                .fg(theme.highlight)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.text)
        };
        Line::from(Span::styled(title, style))
    })
    .collect();

    let dry_badge = if state.dry_run { " [DRY-RUN]" } else { "" };
    let right_title = format!(
        "{} [{}] [L: {}] v{} ",
        dry_badge,
        translator.t("help.settings_badge"),
        state.language.code().to_uppercase(),
        env!("CARGO_PKG_VERSION")
    );

    let tabs = Tabs::new(tab_titles)
        .block(
            Block::default()
                .title(translator.t("title.puls"))
                .title_style(
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                )
                .title(
                    crate::term::widgets::block::Title::from(right_title)
                        .alignment(Alignment::Right),
                )
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        )
        .select(state.active_tab)
        .highlight_style(
            Style::default()
                .fg(Color::Black)
                .bg(theme.highlight)
                .add_modifier(Modifier::BOLD),
        );

    f.render_widget(tabs, area);
}

pub(super) fn render_summary_bar(
    f: &mut Frame,
    state: &AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let usage = &state.dynamic_data.global_usage;
    let layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(20),
            Constraint::Percentage(25),
            Constraint::Percentage(15),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
        ])
        .split(area);

    let cpu_temp = state.dynamic_data.temperatures.cpu_temp;

    let mem_temp = state
        .dynamic_data
        .sensors
        .iter()
        .find(|s| {
            let label = s.label.to_lowercase();
            label.contains("dimm") || label.contains("dram") || label.contains("memory")
        })
        .map(|s| s.temp);

    render_cpu_gauge(
        f,
        usage.cpu,
        usage.load_average,
        cpu_temp,
        layout[0],
        translator,
        theme,
        state.temp_unit_fahrenheit,
    );

    render_memory_gauge(
        f,
        usage.mem_used,
        usage.mem_total,
        mem_temp,
        layout[1],
        translator,
        theme,
        state.temp_unit_fahrenheit,
    );

    render_gpu_gauge(f, usage.gpu_util, layout[2], translator, theme);

    render_network_summary(f, usage, layout[3], translator, theme);

    render_disk_summary(f, usage, layout[4], translator, theme);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_cpu_gauge(
    f: &mut Frame,
    cpu_percent: f32,
    load_avg: (f64, f64, f64),
    temp: Option<f32>,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
    fahrenheit: bool,
) {
    let color = get_usage_color(cpu_percent);
    let temp_str = temp
        .map(|t| format!(" | {}", crate::utils::format_temp_int(t, fahrenheit)))
        .unwrap_or_default();
    let label = format!(
        "{:.1}%{} | {}: {:.1}",
        cpu_percent,
        temp_str,
        translator.t("label.load"),
        load_avg.0
    );
    let gauge = Gauge::default()
        .block(
            Block::default()
                .title(translator.t("title.cpu"))
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        )
        .gauge_style(Style::default().fg(color))
        .percent(cpu_percent.clamp(0.0, 100.0) as u16)
        .label(label);
    f.render_widget(gauge, area);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_memory_gauge(
    f: &mut Frame,
    mem_used: u64,
    mem_total: u64,
    temp: Option<f32>,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
    fahrenheit: bool,
) {
    let mem_percent = if mem_total > 0 {
        (mem_used as f64 / mem_total as f64) * 100.0
    } else {
        0.0
    };

    let color = get_usage_color(mem_percent as f32);

    let pressure = match mem_percent {
        x if x >= 90.0 => "health.critical",
        x if x >= 80.0 => "health.high",
        x if x >= 60.0 => "health.moderate",
        _ => "health.healthy",
    };

    let temp_str = temp
        .map(|t| format!(" | {}", crate::utils::format_temp_int(t, fahrenheit)))
        .unwrap_or_default();
    let label = format!(
        "{} ({}: {}%){}",
        format_size(mem_used),
        translator.t(pressure),
        mem_percent as u16,
        temp_str
    );

    let gauge = Gauge::default()
        .block(
            Block::default()
                .title(translator.t("title.memory"))
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        )
        .gauge_style(Style::default().fg(color))
        .percent(mem_percent.clamp(0.0, 100.0) as u16)
        .label(label);
    f.render_widget(gauge, area);
}

pub(super) fn render_gpu_gauge(
    f: &mut Frame,
    gpu_util: Option<u32>,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let block = Block::default()
        .title(translator.t("title.gpu"))
        .borders(Borders::ALL)
        .border_type(crate::term::widgets::BorderType::Rounded)
        .border_style(Style::default().fg(theme.border));

    if let Some(gpu_percent) = gpu_util {
        let color = get_usage_color(gpu_percent as f32);
        let gauge = Gauge::default()
            .block(block)
            .gauge_style(Style::default().fg(color))
            .percent(gpu_percent.clamp(0, 100) as u16)
            .label(format!("{}%", gpu_percent));
        f.render_widget(gauge, area);
    } else {
        let paragraph = Paragraph::new("N/A")
            .alignment(Alignment::Center)
            .style(Style::default().fg(theme.text_secondary))
            .block(block);
        f.render_widget(paragraph, area);
    }
}

pub(super) fn render_network_summary(
    f: &mut Frame,
    usage: &crate::types::GlobalUsage,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let block = Block::default()
        .title(translator.t("title.network"))
        .borders(Borders::ALL)
        .border_type(crate::term::widgets::BorderType::Rounded)
        .border_style(Style::default().fg(theme.border));

    let inner_area = block.inner(area);
    f.render_widget(block, area);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(0)])
        .split(inner_area);

    let net_text = format!(
        "v{} ^{}",
        format_rate(usage.net_down),
        format_rate(usage.net_up)
    );
    let net_paragraph = Paragraph::new(net_text)
        .alignment(Alignment::Left)
        .style(Style::default().fg(theme.accent));
    f.render_widget(net_paragraph, layout[0]);

    if !usage.net_down_history.is_empty() {
        let data: Vec<u64> = usage.net_down_history.iter().cloned().collect();
        let sparkline = Sparkline::default()
            .data(&data)
            .style(Style::default().fg(theme.accent));
        f.render_widget(sparkline, layout[1]);
    }
}

pub(super) fn render_disk_summary(
    f: &mut Frame,
    usage: &crate::types::GlobalUsage,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let block = Block::default()
        .title(translator.t("title.disk"))
        .borders(Borders::ALL)
        .border_type(crate::term::widgets::BorderType::Rounded)
        .border_style(Style::default().fg(theme.border));

    let inner_area = block.inner(area);
    f.render_widget(block, area);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(0)])
        .split(inner_area);

    let disk_text = format!(
        "R:{} W:{}",
        format_rate(usage.disk_read),
        format_rate(usage.disk_write)
    );
    let disk_paragraph = Paragraph::new(disk_text)
        .alignment(Alignment::Left)
        .style(Style::default().fg(theme.warning));
    f.render_widget(disk_paragraph, layout[0]);

    if !usage.disk_read_history.is_empty() {
        let data: Vec<u64> = usage.disk_read_history.iter().cloned().collect();
        let sparkline = Sparkline::default()
            .data(&data)
            .style(Style::default().fg(theme.warning));
        f.render_widget(sparkline, layout[1]);
    }
}

pub(super) fn render_footer(f: &mut Frame, state: &AppState, area: Rect, translator: &Translator) {
    let usage = &state.dynamic_data.global_usage;

    let mut alerts = Vec::new();

    if usage.cpu > 85.0 {
        alerts.push(translator.t("alert.high_cpu"));
    }

    let mem_percent = if usage.mem_total > 0 {
        (usage.mem_used as f64 / usage.mem_total as f64) * 100.0
    } else {
        0.0
    };

    if mem_percent > 90.0 {
        alerts.push(translator.t("alert.critical_memory"));
    } else if mem_percent > 80.0 {
        alerts.push(translator.t("alert.high_memory"));
    }

    let full_disks = state
        .dynamic_data
        .disks
        .iter()
        .filter(|d| d.total > 0 && (d.used as f64 / d.total as f64) > 0.95)
        .count();

    if full_disks > 0 {
        alerts.push(translator.t("alert.disk_critical"));
    }

    let help_text = if let Some(ref replay) = state.replay_status {
        replay.clone()
    } else if state.paused {
        translator.t("help.paused")
    } else {
        match state.active_tab {
            0 => translator.t("help.dashboard"),
            1 => translator.t("help.process"),
            2 => translator.t("help.cpu_scroll"),
            6 => translator.t("help.gpu"),
            8 => {
                if state.services_subtab == 1 {
                    translator.t("help.timers_scroll")
                } else {
                    translator.t("help.services")
                }
            }
            9 => translator.t("help.logs"),
            10 => translator.t("help.config"),
            11 => translator.t("help.containers"),
            12 => translator.t("help.sensors"),
            13 => translator.t("help.cgroups"),
            _ => translator.t("help.main"),
        }
    };

    let alert_text = if !alerts.is_empty() {
        format!(
            "{}: {} | {}",
            translator.t("alert.title"),
            alerts.join(" | "),
            help_text
        )
    } else {
        help_text
    };

    let footer_style = if !alerts.is_empty() {
        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
    } else if state.replay_status.is_some() {
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD)
    } else if state.paused {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let self_overhead_str = if area.width >= 90 && usage.self_overhead.rss_bytes > 0 {
        format!(
            " | PULS: {:.1}% / {}",
            usage.self_overhead.cpu_percent,
            format_size(usage.self_overhead.rss_bytes)
        )
    } else {
        String::new()
    };

    let palette_hint = if area.width >= 76 {
        " | [: Palette | ?: Help]"
    } else {
        ""
    };
    let dry_prefix = if state.dry_run { "[DRY-RUN] | " } else { "" };
    let footer_msg = format!(
        "{}{} | [E] Export{} | {}{}",
        dry_prefix,
        alert_text,
        palette_hint,
        translator.t("help.settings_badge"),
        self_overhead_str
    );
    let footer = Paragraph::new(footer_msg)
        .style(footer_style)
        .alignment(Alignment::Center);

    f.render_widget(footer, area);
}
