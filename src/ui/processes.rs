use super::*;

pub(super) fn render_processes_tab(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    if state.selected_pid.is_some() {
        render_process_detail_tab(f, state, area, translator, theme);
    } else {
        render_process_table(f, state, area, translator, theme);
    }
}

fn select_overview_gpu(gpus: &[crate::types::GpuInfo]) -> Option<&crate::types::GpuInfo> {
    gpus.iter()
        .find(|g| !g.runtime_suspended)
        .or_else(|| gpus.first())
}

pub(super) fn render_system_status(
    f: &mut Frame,
    state: &AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let usage = &state.dynamic_data.global_usage;
    let system_info = &state.system_info;

    let cpu_cores = system_info
        .iter()
        .find(|(k, _)| k == "Cores")
        .and_then(|(_, v)| v.split_whitespace().next()?.parse::<usize>().ok())
        .unwrap_or(1);

    let (status_str, load_per_core) = crate::utils::get_system_health_localized(
        usage.load_average.0,
        cpu_cores,
        usage.mem_used,
        usage.mem_total,
        translator,
    );

    let mem_percent = if usage.mem_total > 0 {
        (usage.mem_used as f64 / usage.mem_total as f64) * 100.0
    } else {
        0.0
    };

    let cpu_efficiency = crate::utils::get_cpu_efficiency_localized(
        usage.cpu,
        usage.load_average.0,
        cpu_cores,
        translator,
    );
    let (mem_available, _availability_level) = crate::utils::estimate_memory_availability_localized(
        usage.mem_used,
        usage.mem_total,
        translator,
    );

    let cpu_temp = state.dynamic_data.temperatures.cpu_temp;
    let cpu_temp_str = cpu_temp
        .map(|t| {
            format!(
                " | {}",
                crate::utils::format_temp_int(t, state.temp_unit_fahrenheit)
            )
        })
        .unwrap_or_default();

    let gpu_str = if let Ok(gpus) = &state.dynamic_data.gpus {
        if let Some(gpu) = select_overview_gpu(gpus) {
            if gpu.runtime_suspended {
                " | GPU: D3cold".to_string()
            } else {
                let gpu_temp_str = gpu
                    .temperature
                    .map(|t| crate::utils::format_temp_int(t as f32, state.temp_unit_fahrenheit))
                    .unwrap_or_else(|| "N/A".to_string());
                if gpu.is_throttling {
                    format!(
                        " | GPU: {}% ({} [{}])",
                        gpu.utilization,
                        gpu_temp_str,
                        translator.t("overview.throttled")
                    )
                } else {
                    format!(" | GPU: {}% ({})", gpu.utilization, gpu_temp_str)
                }
            }
        } else {
            String::new()
        }
    } else {
        String::new()
    };

    let bat_str = if let Some(bat) = &state.dynamic_data.battery {
        let is_charging = bat.status.eq_ignore_ascii_case("charging");
        let sym = if is_charging {
            "+"
        } else if bat.ac_online {
            "="
        } else {
            "-"
        };
        format!(" | BAT: {}% ({}{})", bat.capacity, sym, bat.status)
    } else {
        String::new()
    };

    let reboot_str = if state.dynamic_data.reboot_required {
        format!(" | {}", translator.t("overview.reboot_required"))
    } else {
        String::new()
    };

    let status_text = format!(
        "{} {} | CPU: {:.0}% ({}: {}){}{}{}{} | {}: {:.2}/core | Mem: {:.0}% ({} {}) | Swap: {:.0}% | {}: {} | {}: {}",
        translator.t("overview.status"),
        status_str,
        usage.cpu,
        translator.t("overview.eff"),
        cpu_efficiency,
        cpu_temp_str,
        gpu_str,
        bat_str,
        reboot_str,
        translator.t("overview.load"),
        load_per_core.parse::<f64>().unwrap_or(0.0),
        mem_percent,
        format_size(mem_available),
        translator.t("overview.free"),
        if usage.swap_total > 0 { (usage.swap_used as f64 / usage.swap_total as f64) * 100.0 } else { 0.0 },
        translator.t("overview.up"),
        crate::utils::format_uptime(usage.uptime),
        translator.t("overview.procs"),
        state.dynamic_data.processes.len()
    );

    let (border_color, title_suffix) = if state.dynamic_data.reboot_required {
        (
            theme.warning,
            format!(" {}", translator.t("overview.reboot_required")),
        )
    } else {
        (theme.success, String::new())
    };

    let status_paragraph = Paragraph::new(status_text)
        .alignment(Alignment::Left)
        .style(Style::default().fg(theme.text))
        .block(
            Block::default()
                .title(format!(
                    "{}{}",
                    translator.t("title.system_overview"),
                    title_suffix
                ))
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(border_color)),
        );

    f.render_widget(status_paragraph, area);
}

pub(super) fn render_process_table(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let processes = &state.dynamic_data.processes;
    let header_pid = translator.t("header.pid");
    let header_name = translator.t("header.name");
    let header_user = translator.t("header.user");
    let header_nice = "NI".to_string();
    let header_cpu = translator.t("header.cpu");
    let header_memory = translator.t("header.memory");
    let header_disk_read = translator.t("header.disk_read");
    let header_disk_write = translator.t("header.disk_write");

    let chunks = if state.editing_filter || !state.filter_text.is_empty() {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Min(0)])
            .split(area)
    } else {
        vec![area]
    };

    let table_area = if state.editing_filter || !state.filter_text.is_empty() {
        let filter_title = translator.t("title.process_filter");
        let filter_prompt = if state.editing_filter {
            format!("{}█", state.edit_buffer)
        } else {
            state.filter_text.clone()
        };

        let filter_style = if state.editing_filter {
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.success)
        };

        let filter_widget = Paragraph::new(filter_prompt).style(filter_style).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(format!(" {} ", filter_title))
                .border_style(Style::default().fg(if state.editing_filter {
                    theme.primary
                } else {
                    theme.border
                })),
        );

        f.render_widget(filter_widget, chunks[0]);
        chunks[1]
    } else {
        chunks[0]
    };

    let rows = processes.iter().map(|p| {
        let pid_parsed = p.pid.parse::<u32>().ok().map(crate::types::Pid::from);
        let is_multi_sel = pid_parsed.is_some_and(|pid| state.selected_pids.contains(&pid));
        let is_pinned = state.pinned_processes.iter().any(|n| n == &p.name);
        let is_anomaly =
            pid_parsed.is_some_and(|pid| state.alerts.anomalous_pids.contains(&pid.as_u32()));
        let is_leak = pid_parsed.is_some_and(|pid| state.alerts.leak_pids.contains(&pid.as_u32()));
        let display_name = {
            let base = if state.process_tree_mode && !p.tree_prefix.is_empty() {
                format!("{}{}", p.tree_prefix, p.name)
            } else {
                p.name.clone()
            };
            let mut prefix = String::new();
            if is_pinned {
                prefix.push_str("★ ");
            }
            if is_anomaly {
                prefix.push_str("! ");
            } else if is_leak {
                prefix.push_str("↗ ");
            }
            format!("{}{}", prefix, base)
        };
        let pid_display = if is_multi_sel {
            format!("*{}", p.pid)
        } else {
            p.pid.clone()
        };
        let pid_style = if is_multi_sel {
            Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.text_secondary)
        };
        let cgroup_str = p.cgroup_unit.as_deref().unwrap_or("-");
        let cgroup_style = if cgroup_str == "-" {
            Style::default().fg(theme.text_secondary)
        } else {
            Style::default().fg(theme.primary)
        };
        let user_style = if p.user == "root" {
            Style::default().fg(theme.accent)
        } else {
            Style::default().fg(theme.text_secondary)
        };
        let nice_style = if p.nice < 0 {
            Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.text_secondary)
        };
        let cpu_color = get_usage_color(p.cpu);
        let cpu_style = if p.cpu >= 10.0 {
            Style::default().fg(cpu_color).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(cpu_color)
        };
        let mem_style = if p.mem >= 512 * 1024 * 1024 {
            Style::default().fg(theme.warning)
        } else {
            Style::default().fg(theme.text)
        };
        let read_style = if p.disk_read > 0 {
            Style::default().fg(theme.success)
        } else {
            Style::default().fg(theme.text_secondary)
        };
        let write_style = if p.disk_write > 0 {
            Style::default().fg(theme.warning)
        } else {
            Style::default().fg(theme.text_secondary)
        };

        Row::new(vec![
            Cell::from(pid_display).style(pid_style),
            Cell::from(truncate_string(&display_name, 30))
                .style(Style::default().fg(theme.text).add_modifier(Modifier::BOLD)),
            Cell::from(truncate_string(cgroup_str, 20)).style(cgroup_style),
            Cell::from(truncate_string(&p.user, 10)).style(user_style),
            Cell::from(format!("{:>3}", p.nice)).style(nice_style),
            Cell::from(format!("{:.2}%", p.cpu)).style(cpu_style),
            Cell::from(crate::utils::format_size(p.mem)).style(mem_style),
            Cell::from(crate::utils::format_rate(p.disk_read)).style(read_style),
            Cell::from(crate::utils::format_rate(p.disk_write)).style(write_style),
        ])
        .style(Style::default().fg(theme.text))
    });

    let proc_widths = [
        Constraint::Length(8),
        Constraint::Min(18),
        Constraint::Length(20),
        Constraint::Length(10),
        Constraint::Length(5),
        Constraint::Length(8),
        Constraint::Length(10),
        Constraint::Length(11),
        Constraint::Length(11),
    ];
    let asc = state.sort_ascending;
    let proc_title = {
        let mut t = format!(" {}", translator.t("title.processes"));
        if state.process_tree_mode {
            t.push_str(" [TREE]");
        }
        if !state.selected_pids.is_empty() {
            t.push_str(&format!(" [{} sel]", state.selected_pids.len()));
        }
        t.push(' ');
        t
    };

    let table = Table::new(rows, proc_widths)
        .header(
            Row::new(vec![
                sort_header(
                    &header_pid,
                    state.sort_by == crate::types::ProcessSortBy::Pid,
                    asc,
                ),
                sort_header(
                    &header_name,
                    state.sort_by == crate::types::ProcessSortBy::Name,
                    asc,
                ),
                sort_header(
                    "Unit / Cgroup",
                    state.sort_by == crate::types::ProcessSortBy::Cgroup,
                    asc,
                ),
                sort_header(
                    &header_user,
                    state.sort_by == crate::types::ProcessSortBy::User,
                    asc,
                ),
                sort_header(
                    &header_nice,
                    state.sort_by == crate::types::ProcessSortBy::Nice,
                    asc,
                ),
                sort_header(
                    &header_cpu,
                    state.sort_by == crate::types::ProcessSortBy::Cpu,
                    asc,
                ),
                sort_header(
                    &header_memory,
                    state.sort_by == crate::types::ProcessSortBy::Memory,
                    asc,
                ),
                sort_header(
                    &header_disk_read,
                    state.sort_by == crate::types::ProcessSortBy::DiskRead,
                    asc,
                ),
                sort_header(
                    &header_disk_write,
                    state.sort_by == crate::types::ProcessSortBy::DiskWrite,
                    asc,
                ),
            ])
            .style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            )
            .bottom_margin(1),
        )
        .block(
            Block::default()
                .title(proc_title)
                .title_style(Style::default().fg(theme.text))
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        )
        .highlight_style(
            Style::default()
                .bg(theme.border)
                .fg(theme.highlight)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ");

    let data_len = processes.len();
    f.render_stateful_widget(table, table_area, &mut state.process_table_state);
    record_table_hit(
        &mut state.ui_hit_map,
        1,
        0,
        table_area,
        &proc_widths,
        3,
        1,
        state.process_table_state.offset(),
        data_len,
    );
}

pub(super) fn render_container_table(
    f: &mut Frame,
    state: &AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let containers = &state.dynamic_data.containers;

    if containers.is_empty() {
        let message = if state
            .system_info
            .iter()
            .any(|(k, v)| k == "Mode" && v.contains("Safe"))
        {
            translator.t("msg.container_disabled")
        } else {
            translator.t("msg.no_containers")
        };

        let paragraph = Paragraph::new(message)
            .alignment(Alignment::Center)
            .style(Style::default().fg(theme.text_secondary))
            .block(
                Block::default()
                    .title(translator.t("title.containers"))
                    .borders(Borders::ALL)
                    .border_type(crate::term::widgets::BorderType::Rounded)
                    .border_style(Style::default().fg(theme.border)),
            );
        f.render_widget(paragraph, area);
        return;
    }

    let h_pid = translator.t("header.pid");
    let h_name = translator.t("header.name");
    let h_status = translator.t("header.status");
    let h_cpu = translator.t("header.cpu");
    let h_mem = translator.t("header.memory");
    let h_net_down = translator.t("containers.net_down");
    let h_net_up = translator.t("containers.net_up");
    let h_disk_r = translator.t("header.disk_read");
    let h_disk_w = translator.t("header.disk_write");

    let headers = vec![
        h_pid.as_str(),
        h_name.as_str(),
        h_status.as_str(),
        h_cpu.as_str(),
        h_mem.as_str(),
        h_net_down.as_str(),
        h_net_up.as_str(),
        h_disk_r.as_str(),
        h_disk_w.as_str(),
    ];

    let rows = containers.iter().map(|c| {
        Row::new(vec![
            c.id.clone(),
            truncate_string(&c.name, 20),
            c.status.clone(),
            c.cpu.clone(),
            c.mem.clone(),
            c.net_down.clone(),
            c.net_up.clone(),
            c.disk_r.clone(),
            c.disk_w.clone(),
        ])
        .style(Style::default().fg(theme.text))
    });

    let table = Table::new(
        rows,
        [
            Constraint::Length(12),
            Constraint::Min(15),
            Constraint::Length(10),
            Constraint::Length(8),
            Constraint::Length(10),
            Constraint::Length(10),
            Constraint::Length(10),
            Constraint::Length(10),
            Constraint::Length(10),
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
            .title(translator.t("title.containers"))
            .borders(Borders::ALL)
            .border_type(crate::term::widgets::BorderType::Rounded)
            .border_style(Style::default().fg(theme.border)),
    );

    f.render_widget(table, area);
}

pub(super) fn render_process_detail_tab(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    if state.dynamic_data.detailed_process.is_none() {
        let block = Block::default()
            .title(format!(" {} ", translator.t("title.process_details")))
            .borders(Borders::ALL)
            .border_type(crate::term::widgets::BorderType::Rounded)
            .border_style(Style::default().fg(theme.border));
        let inner_area = block.inner(area);
        f.render_widget(block, area);
        let message = Paragraph::new(translator.t("msg.loading_process_details"))
            .alignment(Alignment::Center)
            .style(Style::default().fg(theme.text_secondary));
        f.render_widget(message, inner_area);
        return;
    }

    let Some(process) = state.dynamic_data.detailed_process.clone() else {
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(area);

    let total_fds_count = process.file_descriptors.unwrap_or(process.fds.len() as u32);
    let subtab_titles = vec![
        Line::from(format!(" {} ", translator.t("proc_detail.overview"))),
        Line::from(format!(
            " {} ",
            translator
                .t("proc_detail.fds")
                .replace("{}", &total_fds_count.to_string())
        )),
        Line::from(format!(
            " {} ",
            translator
                .t("proc_detail.threads")
                .replace("{}", &process.threads.to_string())
        )),
        Line::from(format!(
            " {} ",
            translator
                .t("proc_detail.environ")
                .replace("{}", &process.environ.len().to_string())
        )),
    ];

    let title_str = format!(
        " {} ",
        translator
            .t("proc_detail.title")
            .replace("{}", &process.name)
            .replacen("{}", &process.pid, 1)
    );
    let nav_hint = format!(" {} ", translator.t("proc_detail.nav_hint"));

    let subtabs = Tabs::new(subtab_titles)
        .block(
            Block::default()
                .title(title_str)
                .title_style(
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                )
                .title(
                    crate::term::widgets::block::Title::from(nav_hint).alignment(Alignment::Right),
                )
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        )
        .select(state.process_detail_subtab)
        .highlight_style(
            Style::default()
                .fg(theme.highlight)
                .add_modifier(Modifier::BOLD | Modifier::REVERSED),
        );

    f.render_widget(subtabs, chunks[0]);
    let content_area = chunks[1];

    match state.process_detail_subtab {
        0 => {
            let overview_chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Percentage(55),
                    Constraint::Length(5),
                    Constraint::Min(6),
                ])
                .split(content_area);

            let spark_chunks = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Percentage(33),
                    Constraint::Percentage(34),
                    Constraint::Percentage(33),
                ])
                .split(overview_chunks[1]);

            let cpu_hist: Vec<u64> = state.process_history.cpu.iter().copied().collect();
            let cpu_block = Block::default()
                .title(format!(
                    " {} ({:.1}%) ",
                    translator.t("proc_detail.history_cpu"),
                    process.cpu_usage
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border));
            let cpu_inner = cpu_block.inner(spark_chunks[0]);
            f.render_widget(cpu_block, spark_chunks[0]);
            let cpu_spark = Sparkline::default()
                .data(&cpu_hist)
                .style(Style::default().fg(theme.primary));
            f.render_widget(cpu_spark, cpu_inner);

            let rss_hist: Vec<u64> = state.process_history.rss_kib.iter().copied().collect();
            let rss_block = Block::default()
                .title(format!(
                    " {} ({}) ",
                    translator.t("proc_detail.history_rss"),
                    format_size(process.memory_rss)
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border));
            let rss_inner = rss_block.inner(spark_chunks[1]);
            f.render_widget(rss_block, spark_chunks[1]);
            let rss_spark = Sparkline::default()
                .data(&rss_hist)
                .style(Style::default().fg(theme.accent));
            f.render_widget(rss_spark, rss_inner);

            let io_hist: Vec<u64> = state.process_history.io_kib_s.iter().copied().collect();
            let last_io = io_hist.last().copied().unwrap_or(0);
            let io_block = Block::default()
                .title(format!(
                    " {} ({}/s) ",
                    translator.t("proc_detail.history_io"),
                    format_size(last_io * 1024)
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border));
            let io_inner = io_block.inner(spark_chunks[2]);
            f.render_widget(io_block, spark_chunks[2]);
            let io_spark = Sparkline::default()
                .data(&io_hist)
                .style(Style::default().fg(theme.warning));
            f.render_widget(io_spark, io_inner);

            let block = Block::default()
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme.border));
            let inner_area = block.inner(overview_chunks[0]);
            f.render_widget(block, overview_chunks[0]);

            let layout = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Percentage(33),
                    Constraint::Percentage(33),
                    Constraint::Percentage(34),
                ])
                .split(inner_area);

            let mut info_lines = vec![
                Line::from(vec![
                    Span::styled(
                        format!("{}: ", translator.t("header.pid")),
                        Style::default()
                            .fg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(&process.pid, Style::default().fg(theme.text)),
                ]),
                Line::from(vec![
                    Span::styled(
                        format!("{}: ", translator.t("header.name")),
                        Style::default()
                            .fg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(&process.name, Style::default().fg(theme.text)),
                ]),
                Line::from(vec![
                    Span::styled(
                        format!("{}: ", translator.t("header.user")),
                        Style::default()
                            .fg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(&process.user, Style::default().fg(theme.text)),
                ]),
                Line::from(vec![
                    Span::styled(
                        format!("{} ", translator.t("proc_detail.nice_priority")),
                        Style::default()
                            .fg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(process.nice.to_string(), Style::default().fg(theme.text)),
                ]),
                Line::from(vec![
                    Span::styled(
                        format!("{}: ", translator.t("header.status")),
                        Style::default()
                            .fg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        &process.status,
                        Style::default()
                            .fg(crate::ui::colors::process_status_color(&process.status)),
                    ),
                ]),
                Line::from(vec![
                    Span::styled(
                        format!("{} ", translator.t("proc_detail.parent_pid")),
                        Style::default()
                            .fg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        process.parent.as_deref().unwrap_or("N/A"),
                        Style::default().fg(theme.text),
                    ),
                ]),
                Line::from(vec![
                    Span::styled(
                        format!("{} ", translator.t("proc_detail.started")),
                        Style::default()
                            .fg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(&process.start_time, Style::default().fg(theme.text)),
                ]),
                Line::from(vec![
                    Span::styled(
                        format!("{} ", translator.t("proc_detail.cpu_usage")),
                        Style::default()
                            .fg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        format!("{:.2}%", process.cpu_usage),
                        Style::default().fg(theme.text),
                    ),
                ]),
                Line::from(vec![
                    Span::styled(
                        format!("{} ", translator.t("proc_detail.mem_rss")),
                        Style::default()
                            .fg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        format_size(process.memory_rss),
                        Style::default().fg(theme.text),
                    ),
                ]),
                Line::from(vec![
                    Span::styled(
                        format!("{} ", translator.t("proc_detail.mem_vms")),
                        Style::default()
                            .fg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        format_size(process.memory_vms),
                        Style::default().fg(theme.text),
                    ),
                ]),
                Line::from(vec![
                    Span::styled(
                        format!("{} ", translator.t("proc_detail.disk_read")),
                        Style::default()
                            .fg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        format_size(process.io_read_bytes),
                        Style::default().fg(theme.text),
                    ),
                    Span::styled(
                        format!("  {} ", translator.t("proc_detail.disk_write")),
                        Style::default()
                            .fg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        format_size(process.io_write_bytes),
                        Style::default().fg(theme.text),
                    ),
                ]),
            ];

            if let Some(ref cwd) = process.cwd {
                info_lines.push(Line::from(vec![
                    Span::styled(
                        format!("{} ", translator.t("proc_detail.cwd")),
                        Style::default()
                            .fg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(truncate_string(cwd, 30), Style::default().fg(theme.text)),
                ]));
            }
            if let Some(ref cg) = process.cgroup_unit {
                info_lines.push(Line::from(vec![
                    Span::styled(
                        "Cgroup: ",
                        Style::default()
                            .fg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(truncate_string(cg, 30), Style::default().fg(theme.text)),
                ]));
            }
            if let Some(pss) = process.memory_pss {
                let priv_dirty = process.memory_private_dirty.unwrap_or(0);
                let shared = process.memory_shared.unwrap_or(0);
                let swap = process.memory_swap.unwrap_or(0);
                info_lines.push(Line::from(vec![
                    Span::styled(
                        "PSS/Priv/Shr/Swp: ",
                        Style::default()
                            .fg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        format!(
                            "{}/{}/{}/{}",
                            format_size(pss),
                            format_size(priv_dirty),
                            format_size(shared),
                            format_size(swap)
                        ),
                        Style::default().fg(theme.text),
                    ),
                ]));
            }
            if let Some(ref aff) = process.cpu_affinity {
                info_lines.push(Line::from(vec![
                    Span::styled(
                        "CPU Affinity: ",
                        Style::default()
                            .fg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(aff, Style::default().fg(theme.text)),
                ]));
            }
            if let Some(ref iop) = process.io_priority {
                info_lines.push(Line::from(vec![
                    Span::styled(
                        "I/O Priority: ",
                        Style::default()
                            .fg(theme.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(iop, Style::default().fg(theme.text)),
                ]));
            }

            let info_paragraph = Paragraph::new(info_lines)
                .block(Block::default().borders(Borders::NONE))
                .wrap(crate::term::widgets::Wrap { trim: false });
            f.render_widget(info_paragraph, layout[0]);

            let mut col1_lines = vec![
                Line::from(Span::styled(
                    translator.t("proc_detail.fds_sockets"),
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                )),
                Line::from(vec![
                    Span::styled(
                        format!("  {} ", translator.t("proc_detail.total_fds")),
                        Style::default().fg(theme.accent),
                    ),
                    Span::styled(
                        process
                            .file_descriptors
                            .map_or("N/A".to_string(), |v| v.to_string()),
                        Style::default().fg(theme.text),
                    ),
                ]),
                Line::from(vec![
                    Span::styled(
                        format!("  {} ", translator.t("proc_detail.active_sockets")),
                        Style::default().fg(theme.accent),
                    ),
                    Span::styled(
                        process
                            .sockets_count
                            .map_or("0".to_string(), |v| v.to_string()),
                        Style::default().fg(theme.text),
                    ),
                ]),
                Line::from(vec![
                    Span::styled(
                        format!("  {} ", translator.t("proc_detail.active_pipes")),
                        Style::default().fg(theme.accent),
                    ),
                    Span::styled(
                        process
                            .pipes_count
                            .map_or("0".to_string(), |v| v.to_string()),
                        Style::default().fg(theme.text),
                    ),
                ]),
                Line::from(""),
                Line::from(Span::styled(
                    translator.t("proc_detail.fds_preview"),
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                )),
            ];

            if process.fds.is_empty() {
                col1_lines.push(Line::from(Span::styled(
                    format!("  {}", translator.t("proc_detail.none_or_denied")),
                    Style::default().fg(theme.text_secondary),
                )));
            } else {
                for fd_info in process.fds.iter().take(4) {
                    col1_lines.push(Line::from(vec![
                        Span::styled(
                            format!("  [{}] ", fd_info.fd),
                            Style::default().fg(theme.accent),
                        ),
                        Span::styled(
                            truncate_string(&fd_info.target, 28),
                            Style::default().fg(theme.text),
                        ),
                    ]));
                }
                if process.fds.len() > 4 {
                    col1_lines.push(Line::from(Span::styled(
                        format!(
                            "  {}",
                            translator
                                .t("proc_detail.more_fds")
                                .replace("{}", &(process.fds.len() - 4).to_string())
                        ),
                        Style::default().fg(theme.highlight),
                    )));
                }
            }

            col1_lines.push(Line::from(""));
            col1_lines.push(Line::from(Span::styled(
                translator
                    .t("proc_detail.threads_preview")
                    .replace("{}", &process.threads.to_string()),
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            )));

            if process.thread_list.is_empty() {
                col1_lines.push(Line::from(Span::styled(
                    format!("  {}", translator.t("proc_detail.single_thread")),
                    Style::default().fg(theme.text_secondary),
                )));
            } else {
                for t in process.thread_list.iter().take(3) {
                    col1_lines.push(Line::from(vec![
                        Span::styled(format!("  [{}] ", t.tid), Style::default().fg(theme.accent)),
                        Span::styled(
                            truncate_string(&t.name, 16),
                            Style::default().fg(theme.text),
                        ),
                        Span::styled(
                            format!(" ({})", t.status),
                            Style::default().fg(crate::ui::colors::process_status_color(&t.status)),
                        ),
                    ]));
                }
                if process.thread_list.len() > 3 {
                    col1_lines.push(Line::from(Span::styled(
                        format!(
                            "  {}",
                            translator
                                .t("proc_detail.more_threads")
                                .replace("{}", &(process.thread_list.len() - 3).to_string())
                        ),
                        Style::default().fg(theme.highlight),
                    )));
                }
            }

            let col1_paragraph = Paragraph::new(col1_lines)
                .block(Block::default().borders(Borders::NONE))
                .wrap(crate::term::widgets::Wrap { trim: false });
            f.render_widget(col1_paragraph, layout[1]);

            let mut col2_lines = vec![
                Line::from(Span::styled(
                    translator.t("proc_detail.command"),
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                )),
                Line::from(Span::styled(
                    truncate_string(&process.command, 75),
                    Style::default().fg(theme.text),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    translator
                        .t("proc_detail.environ_preview")
                        .replace("{}", &process.environ.len().to_string()),
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                )),
            ];

            if process.environ.is_empty() {
                col2_lines.push(Line::from(Span::styled(
                    format!("  {}", translator.t("proc_detail.none_or_denied")),
                    Style::default().fg(theme.text_secondary),
                )));
            } else {
                for env in process.environ.iter().take(8) {
                    col2_lines.push(Line::from(Span::styled(
                        format!("  {}", truncate_string(env, 38)),
                        Style::default().fg(theme.text),
                    )));
                }
                if process.environ.len() > 8 {
                    col2_lines.push(Line::from(Span::styled(
                        format!(
                            "  {}",
                            translator
                                .t("proc_detail.more_environ")
                                .replace("{}", &(process.environ.len() - 8).to_string())
                        ),
                        Style::default().fg(theme.highlight),
                    )));
                }
            }

            let col2_paragraph = Paragraph::new(col2_lines)
                .block(Block::default().borders(Borders::NONE))
                .wrap(crate::term::widgets::Wrap { trim: false });
            f.render_widget(col2_paragraph, layout[2]);

            let cores = &state.dynamic_data.cores;
            let core_block = Block::default()
                .title(format!(" {} ", translator.t("proc_detail.core_usage")))
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme.border));

            let core_inner = core_block.inner(overview_chunks[2]);
            f.render_widget(core_block, overview_chunks[2]);

            let cores_per_row = 8;
            let rows_needed = cores.len().div_ceil(cores_per_row);
            if rows_needed > 0 {
                let row_constraints: Vec<Constraint> =
                    (0..rows_needed).map(|_| Constraint::Length(3)).collect();
                let rows_layout = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints(row_constraints)
                    .margin(1)
                    .split(core_inner);

                for (row_idx, row_area) in rows_layout.iter().enumerate() {
                    let start_core = row_idx * cores_per_row;
                    if start_core >= cores.len() {
                        break;
                    }

                    let core_constraints: Vec<Constraint> = (0..cores_per_row)
                        .map(|_| Constraint::Ratio(1, cores_per_row as u32))
                        .collect();
                    let cores_layout = Layout::default()
                        .direction(Direction::Horizontal)
                        .constraints(core_constraints)
                        .split(*row_area);

                    for (core_idx, core_area) in cores_layout.iter().enumerate() {
                        let actual_core_idx = start_core + core_idx;
                        if actual_core_idx >= cores.len() {
                            break;
                        }

                        let core = &cores[actual_core_idx];
                        let gauge = Gauge::default()
                            .block(
                                Block::default()
                                    .borders(Borders::ALL)
                                    .border_type(crate::term::widgets::BorderType::Rounded)
                                    .border_style(Style::default().fg(theme.border)),
                            )
                            .label(format!("C{} {:.0}%", actual_core_idx, core.usage))
                            .gauge_style(Style::default().fg(get_usage_color(core.usage)))
                            .ratio((core.usage / 100.0) as f64);
                        f.render_widget(gauge, *core_area);
                    }
                }
            }
        }

        1 => {
            let total_fds = process.fds.len();
            let base_block = Block::default()
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded);
            let inner = base_block.inner(content_area);

            let visible_rows = inner.height.saturating_sub(2) as usize;
            let max_scroll = total_fds.saturating_sub(visible_rows);
            if state.process_detail_scroll > max_scroll {
                state.process_detail_scroll = max_scroll;
            }
            let scroll = state.process_detail_scroll;
            let start_item = if total_fds == 0 { 0 } else { scroll + 1 };
            let end_item = (scroll + visible_rows).min(total_fds);

            let open_fds_title = translator
                .t("proc_detail.open_fds_title")
                .replace(
                    "{}",
                    &process
                        .file_descriptors
                        .unwrap_or(total_fds as u32)
                        .to_string(),
                )
                .replacen("{}", &process.sockets_count.unwrap_or(0).to_string(), 1)
                .replacen("{}", &process.pipes_count.unwrap_or(0).to_string(), 1);

            let showing_title = translator
                .t("proc_detail.showing")
                .replace("{}", &start_item.to_string())
                .replacen("{}", &end_item.to_string(), 1)
                .replacen("{}", &total_fds.to_string(), 1);

            let block = Block::default()
                .title(format!(" {} ", open_fds_title))
                .title_style(
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                )
                .title(
                    crate::term::widgets::block::Title::from(format!(" {} ", showing_title))
                        .alignment(Alignment::Right),
                )
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme.border));

            f.render_widget(block, content_area);

            let rows: Vec<Row> = process
                .fds
                .iter()
                .skip(scroll)
                .take(visible_rows)
                .map(|fd_info| {
                    let type_color = match fd_info.fd_type.as_str() {
                        "Socket" => theme.warning,
                        "Pipe" => theme.secondary,
                        "Device" => theme.accent,
                        "AnonInode" => theme.text_secondary,
                        _ => theme.text,
                    };
                    Row::new(vec![
                        Cell::from(Span::styled(
                            &fd_info.fd,
                            Style::default()
                                .fg(theme.accent)
                                .add_modifier(Modifier::BOLD),
                        )),
                        Cell::from(Span::styled(
                            &fd_info.fd_type,
                            Style::default().fg(type_color),
                        )),
                        Cell::from(Span::styled(
                            &fd_info.target,
                            Style::default().fg(theme.text),
                        )),
                    ])
                })
                .collect();

            let header = Row::new(vec![
                Cell::from(Span::styled(
                    translator.t("proc_detail.header_fd"),
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                )),
                Cell::from(Span::styled(
                    translator.t("proc_detail.header_type"),
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                )),
                Cell::from(Span::styled(
                    translator.t("proc_detail.header_target"),
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                )),
            ])
            .bottom_margin(1);

            let widths = [
                Constraint::Length(8),
                Constraint::Length(14),
                Constraint::Min(20),
            ];

            let table = Table::new(rows, widths)
                .header(header)
                .block(Block::default().borders(Borders::NONE));

            f.render_widget(table, inner);
        }

        2 => {
            let total_threads = process.thread_list.len();
            let base_block = Block::default()
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded);
            let inner = base_block.inner(content_area);

            let visible_rows = inner.height.saturating_sub(2) as usize;
            let max_scroll = total_threads.saturating_sub(visible_rows);
            if state.process_detail_scroll > max_scroll {
                state.process_detail_scroll = max_scroll;
            }
            let scroll = state.process_detail_scroll;
            let start_item = if total_threads == 0 { 0 } else { scroll + 1 };
            let end_item = (scroll + visible_rows).min(total_threads);

            let threads_title = translator
                .t("proc_detail.threads_title")
                .replace("{}", &total_threads.to_string());

            let showing_title = translator
                .t("proc_detail.showing")
                .replace("{}", &start_item.to_string())
                .replacen("{}", &end_item.to_string(), 1)
                .replacen("{}", &total_threads.to_string(), 1);

            let block = Block::default()
                .title(format!(" {} ", threads_title))
                .title_style(
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                )
                .title(
                    crate::term::widgets::block::Title::from(format!(" {} ", showing_title))
                        .alignment(Alignment::Right),
                )
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme.border));

            f.render_widget(block, content_area);

            let rows: Vec<Row> = process
                .thread_list
                .iter()
                .skip(scroll)
                .take(visible_rows)
                .map(|t| {
                    let status_color = crate::ui::colors::process_status_color(&t.status);
                    Row::new(vec![
                        Cell::from(Span::styled(
                            &t.tid,
                            Style::default()
                                .fg(theme.accent)
                                .add_modifier(Modifier::BOLD),
                        )),
                        Cell::from(Span::styled(&t.name, Style::default().fg(theme.text))),
                        Cell::from(Span::styled(&t.status, Style::default().fg(status_color))),
                    ])
                })
                .collect();

            let header = Row::new(vec![
                Cell::from(Span::styled(
                    translator.t("proc_detail.header_tid"),
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                )),
                Cell::from(Span::styled(
                    translator.t("proc_detail.header_comm"),
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                )),
                Cell::from(Span::styled(
                    translator.t("proc_detail.header_status"),
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                )),
            ])
            .bottom_margin(1);

            let widths = [
                Constraint::Length(12),
                Constraint::Length(35),
                Constraint::Min(15),
            ];

            let table = Table::new(rows, widths)
                .header(header)
                .block(Block::default().borders(Borders::NONE));

            f.render_widget(table, inner);
        }

        _ => {
            let total_env = process.environ.len();
            let base_block = Block::default()
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded);
            let inner = base_block.inner(content_area);

            let visible_rows = inner.height.saturating_sub(2) as usize;
            let max_scroll = total_env.saturating_sub(visible_rows);
            if state.process_detail_scroll > max_scroll {
                state.process_detail_scroll = max_scroll;
            }
            let scroll = state.process_detail_scroll;
            let start_item = if total_env == 0 { 0 } else { scroll + 1 };
            let end_item = (scroll + visible_rows).min(total_env);

            let environ_title = translator
                .t("proc_detail.environ_title")
                .replace("{}", &total_env.to_string());

            let showing_title = translator
                .t("proc_detail.showing")
                .replace("{}", &start_item.to_string())
                .replacen("{}", &end_item.to_string(), 1)
                .replacen("{}", &total_env.to_string(), 1);

            let block = Block::default()
                .title(format!(" {} ", environ_title))
                .title_style(
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                )
                .title(
                    crate::term::widgets::block::Title::from(format!(" {} ", showing_title))
                        .alignment(Alignment::Right),
                )
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme.border));

            f.render_widget(block, content_area);

            let rows: Vec<Row> = process
                .environ
                .iter()
                .skip(scroll)
                .take(visible_rows)
                .map(|env_str| {
                    let (var, val) = match env_str.split_once('=') {
                        Some((k, v)) => (k, v),
                        None => (env_str.as_str(), ""),
                    };
                    Row::new(vec![
                        Cell::from(Span::styled(
                            var,
                            Style::default()
                                .fg(theme.accent)
                                .add_modifier(Modifier::BOLD),
                        )),
                        Cell::from(Span::styled(val, Style::default().fg(theme.text))),
                    ])
                })
                .collect();

            let header = Row::new(vec![
                Cell::from(Span::styled(
                    translator.t("proc_detail.header_var"),
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                )),
                Cell::from(Span::styled(
                    translator.t("proc_detail.header_val"),
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                )),
            ])
            .bottom_margin(1);

            let widths = [Constraint::Length(32), Constraint::Min(30)];

            let table = Table::new(rows, widths)
                .header(header)
                .block(Block::default().borders(Borders::NONE));

            f.render_widget(table, inner);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::select_overview_gpu;
    use crate::types::GpuInfo;

    #[test]
    fn test_select_overview_gpu_prefers_active() {
        let suspended = GpuInfo {
            name: "NVIDIA dGPU".to_string(),
            runtime_suspended: true,
            ..Default::default()
        };
        let active = GpuInfo {
            name: "Intel iGPU".to_string(),
            runtime_suspended: false,
            ..Default::default()
        };

        assert!(select_overview_gpu(&[]).is_none());

        let hybrid = vec![suspended.clone(), active.clone()];
        assert_eq!(
            select_overview_gpu(&hybrid).map(|g| g.name.as_str()),
            Some("Intel iGPU")
        );

        let active_first = vec![active.clone(), suspended.clone()];
        assert_eq!(
            select_overview_gpu(&active_first).map(|g| g.name.as_str()),
            Some("Intel iGPU")
        );

        let all_suspended = vec![suspended];
        assert_eq!(
            select_overview_gpu(&all_suspended).map(|g| g.name.as_str()),
            Some("NVIDIA dGPU")
        );
    }
}
