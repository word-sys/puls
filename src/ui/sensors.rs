use super::*;

pub(super) fn render_sensors_tab(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(area);
    render_subtab_bar(
        f,
        outer[0],
        &[" Sensors & Battery ", " Power & Wake-ups "],
        state.sensors_subtab.min(1),
        " Sensors & Power ",
        " [Left/Right: Subtab | Up/Down: Scroll] ",
        theme,
    );
    if state.sensors_subtab == 1 {
        render_power_wakeups_subtab(f, state, outer[1], theme);
    } else {
        render_sensors_main_subtab(f, state, outer[1], translator, theme);
    }
}

fn render_power_wakeups_subtab(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    theme: &crate::ui::colors::ColorScheme,
) {
    let pd = &state.dynamic_data.deep.power_deep;
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(6)])
        .split(area);
    let rapl_str = if pd.rapl_domains.is_empty() {
        "RAPL unavailable (may require read permission on /sys/class/powercap/*/energy_uj)"
            .to_string()
    } else {
        pd.rapl_domains
            .iter()
            .map(|(n, w)| format!("{}: {:.2}W", n, w))
            .collect::<Vec<_>>()
            .join("  |  ")
    };
    let bar = Paragraph::new(format!(" RAPL Power: {} ", rapl_str))
        .style(Style::default().fg(if pd.rapl_watts.is_some() {
            theme.accent
        } else {
            theme.text_secondary
        }))
        .block(
            Block::default()
                .title(" Energy Domains ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );
    f.render_widget(bar, chunks[0]);

    let split = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(48), Constraint::Percentage(52)])
        .split(chunks[1]);

    let e_total = pd.proc_energy.len();
    let e_off = state.sensors_detail_scroll.min(e_total.saturating_sub(1));
    let e_vis = split[0].height.saturating_sub(3) as usize;
    let e_rows = pd
        .proc_energy
        .iter()
        .skip(e_off)
        .take(e_vis.max(1))
        .map(|p| {
            Row::new(vec![
                Cell::from(p.pid.to_string()).style(Style::default().fg(theme.accent)),
                Cell::from(truncate_string(&p.name, 20)).style(Style::default().fg(theme.primary)),
                Cell::from(format!("{:.1}%", p.cpu_pct)).style(Style::default().fg(theme.text)),
                Cell::from(format!("{:.2} W", p.est_watts))
                    .style(Style::default().fg(theme.warning)),
            ])
        });
    let e_table = Table::new(
        e_rows,
        [
            Constraint::Length(8),
            Constraint::Min(14),
            Constraint::Length(9),
            Constraint::Length(10),
        ],
    )
    .header(
        Row::new(vec!["PID", "Process", "CPU %", "Est. W"]).style(
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(
        Block::default()
            .title(format!(" Per-Process Energy Est. ({}) ", e_total))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border)),
    );
    f.render_widget(e_table, split[0]);

    let w_total = pd.wakeups.len();
    let w_off = state.sensors_detail_scroll.min(w_total.saturating_sub(1));
    state.sensors_detail_scroll = w_off;
    let w_vis = split[1].height.saturating_sub(3) as usize;
    let w_rows = pd.wakeups.iter().skip(w_off).take(w_vis.max(1)).map(|w| {
        Row::new(vec![
            Cell::from(w.pid.to_string()).style(Style::default().fg(theme.accent)),
            Cell::from(truncate_string(&w.name, 20)).style(Style::default().fg(theme.primary)),
            Cell::from(format!("{:.1}/s", w.ctxt_per_s))
                .style(Style::default().fg(theme.highlight)),
            Cell::from(format!("{:.1}/s", w.nonvol_per_s))
                .style(Style::default().fg(theme.text_secondary)),
        ])
    });
    let w_table = Table::new(
        w_rows,
        [
            Constraint::Length(8),
            Constraint::Min(14),
            Constraint::Length(12),
            Constraint::Length(12),
        ],
    )
    .header(
        Row::new(vec!["PID", "Process", "Wake-ups/s", "Nonvol/s"]).style(
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(
        Block::default()
            .title(format!(" Wake-up Counters ({}) ", w_total))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border)),
    );
    f.render_widget(w_table, split[1]);
}

fn render_sensors_main_subtab(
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
        " Sensors & Battery ".to_string(),
        " Power & Wake-ups ".to_string(),
    ])
    .select(state.sensors_subtab.min(1))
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
            .title(" Sensors & Power ")
            .title(
                crate::term::widgets::block::Title::from(" [Left/Right: Subtab] ")
                    .alignment(Alignment::Right),
            )
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.primary)),
    );
    f.render_widget(subtabs, outer[0]);

    if state.sensors_subtab == 1 {
        render_power_wakeups_subtab(f, state, outer[1], theme);
        return;
    }
    let area = outer[1];

    let (bat_area, sensors_area) = if state.dynamic_data.battery.is_some() {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(5), Constraint::Min(0)])
            .split(area);
        (Some(chunks[0]), chunks[1])
    } else {
        (None, area)
    };

    if let (Some(b_area), Some(bat)) = (bat_area, &state.dynamic_data.battery) {
        let is_charging = bat.status.eq_ignore_ascii_case("charging");
        let fill_len = (((bat.capacity as f64).clamp(0.0, 100.0) / 100.0) * 16.0).round() as usize;
        let bat_color = if bat.capacity <= 15 {
            theme.error
        } else if bat.capacity <= 35 {
            theme.warning
        } else {
            theme.success
        };

        let health_str = if let Some(h) = bat.health_percent {
            let full_wh = bat.energy_full_wh.unwrap_or(0.0);
            let des_wh = bat.energy_design_wh.unwrap_or(0.0);
            if des_wh > 0.0 {
                format!("{:.1}% ({:.1} / {:.1} Wh)", h, full_wh, des_wh)
            } else {
                format!("{:.1}%", h)
            }
        } else {
            "—".to_string()
        };

        let power_str = bat
            .power_watts
            .map(|w| format!("{:.2} W", w))
            .unwrap_or_else(|| "—".into());
        let volt_str = bat
            .voltage_volts
            .map(|v| format!("{:.3} V", v))
            .unwrap_or_else(|| "—".into());
        let cycle_str = bat
            .cycle_count
            .map(|c| c.to_string())
            .unwrap_or_else(|| "—".into());
        let tech_str = bat.technology.as_deref().unwrap_or("—");
        let model_str = bat.model_name.as_deref().unwrap_or("—");
        let gov_str = bat.cpu_governor.as_deref().unwrap_or("—");
        let driver_str = bat.cpu_driver.as_deref().unwrap_or("");
        let gov_full = if driver_str.is_empty() {
            gov_str.to_string()
        } else {
            format!("{} ({})", gov_str, driver_str)
        };
        let ac_status = if bat.ac_online {
            "Connected (Online)"
        } else {
            "Disconnected (On Battery)"
        };

        let mut bat_line_spans = vec![
            Span::styled(
                " Battery: ",
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{}  ", bat.name),
                Style::default().fg(theme.text).add_modifier(Modifier::BOLD),
            ),
        ];
        bat_line_spans.extend(inline_bar_spans(fill_len, 16, bat_color));
        bat_line_spans.push(Span::styled(
            format!(" {}%", bat.capacity),
            Style::default().fg(bat_color).add_modifier(Modifier::BOLD),
        ));
        bat_line_spans.push(Span::raw(format!(
            "  Status: {}  Health: {}",
            bat.status, health_str
        )));

        let lines = vec![
            Line::from(bat_line_spans),
            Line::from(vec![
                Span::styled(
                    " Power:   ",
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(format!(
                    "Draw: {}  Voltage: {}  Cycles: {}  Tech: {}  Model: {}",
                    power_str, volt_str, cycle_str, tech_str, model_str
                )),
            ]),
            Line::from(vec![
                Span::styled(
                    " AC / CPU:",
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(
                    translator
                        .t("power.ac_cpu")
                        .replacen("{}", ac_status, 1)
                        .replacen("{}", &gov_full, 1),
                ),
            ]),
        ];

        let bat_block = Block::default()
            .title(format!(" {} ", {
                let title_fmt = translator.t("power.title");
                if title_fmt.contains("{}") {
                    title_fmt.replacen("{}", &bat.name, 1)
                } else {
                    format!("{} ({})", title_fmt, bat.name)
                }
            }))
            .borders(Borders::ALL)
            .border_type(crate::term::widgets::BorderType::Rounded)
            .border_style(Style::default().fg(if is_charging {
                theme.highlight
            } else {
                theme.border
            }));

        let bat_p = Paragraph::new(lines).block(bat_block);
        f.render_widget(bat_p, b_area);
    }

    let sensors = &state.dynamic_data.sensors;

    if sensors.is_empty() {
        let message = Paragraph::new(translator.t("msg.no_sensors"))
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .title(translator.t("title.sensors"))
                    .borders(Borders::ALL)
                    .border_type(crate::term::widgets::BorderType::Rounded)
                    .border_style(Style::default().fg(theme.border)),
            );
        f.render_widget(message, sensors_area);
        return;
    }

    let mut temp_sensors = Vec::new();
    let mut fan_sensors = Vec::new();
    let mut voltage_sensors = Vec::new();
    let mut power_sensors = Vec::new();
    let mut current_sensors = Vec::new();
    let mut other_sensors = Vec::new();

    for sensor in sensors.iter() {
        match sensor.sensor_type.as_str() {
            "temp" => temp_sensors.push(sensor),
            "fan" => fan_sensors.push(sensor),
            "in" => voltage_sensors.push(sensor),
            "power" => power_sensors.push(sensor),
            "curr" => current_sensors.push(sensor),
            _ => other_sensors.push(sensor),
        }
    }

    let sen_sort = state.sensor_sort;
    let sort_group = |group: &mut Vec<&crate::types::SensorInfo>| {
        group.sort_by(|a, b| {
            let cmp = match sen_sort.column {
                1 => a
                    .value
                    .partial_cmp(&b.value)
                    .unwrap_or(std::cmp::Ordering::Equal),
                2 => a
                    .max
                    .unwrap_or(0.0)
                    .partial_cmp(&b.max.unwrap_or(0.0))
                    .unwrap_or(std::cmp::Ordering::Equal),
                3 => a
                    .limit
                    .or(a.critical)
                    .unwrap_or(0.0)
                    .partial_cmp(&b.limit.or(b.critical).unwrap_or(0.0))
                    .unwrap_or(std::cmp::Ordering::Equal),
                _ => a
                    .label
                    .to_ascii_lowercase()
                    .cmp(&b.label.to_ascii_lowercase()),
            };
            if sen_sort.ascending {
                cmp
            } else {
                cmp.reverse()
            }
        });
    };
    sort_group(&mut temp_sensors);
    sort_group(&mut fan_sensors);
    sort_group(&mut voltage_sensors);
    sort_group(&mut power_sensors);
    sort_group(&mut current_sensors);
    sort_group(&mut other_sensors);

    let mut rows: Vec<Row> = Vec::new();

    if !temp_sensors.is_empty() {
        rows.push(
            Row::new(vec![
                format!(" ═══ {} ═══", translator.t("sensors.temperatures")),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            ])
            .style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
        );
        for s in &temp_sensors {
            let ratio = if let Some(lim) = s.limit {
                if lim > 0.0 {
                    s.value as f32 / lim
                } else {
                    0.0
                }
            } else if let Some(crit) = s.critical {
                if crit > 0.0 {
                    s.value as f32 / crit
                } else {
                    0.0
                }
            } else {
                s.value as f32 / 85.0
            };
            let color = if ratio > 0.9 {
                theme.error
            } else if ratio > 0.75 {
                theme.warning
            } else {
                theme.success
            };
            let filled = ((ratio.clamp(0.0, 1.0)) * 12.0).round() as usize;
            let bar_line = Line::from(inline_bar_spans(filled, 12, color));
            rows.push(Row::new(vec![
                Cell::from(format!("  {}", s.label)).style(Style::default().fg(theme.text)),
                Cell::from(crate::utils::format_temp(
                    s.value as f32,
                    state.temp_unit_fahrenheit,
                ))
                .style(Style::default().fg(color).add_modifier(Modifier::BOLD)),
                Cell::from(
                    s.max
                        .map(|v| crate::utils::format_temp(v, state.temp_unit_fahrenheit))
                        .unwrap_or_else(|| "—".into()),
                )
                .style(Style::default().fg(theme.text_secondary)),
                Cell::from(
                    s.limit
                        .map(|v| crate::utils::format_temp(v, state.temp_unit_fahrenheit))
                        .or_else(|| {
                            s.critical.map(|v| {
                                format!(
                                    "{} (crit)",
                                    crate::utils::format_temp(v, state.temp_unit_fahrenheit)
                                )
                            })
                        })
                        .unwrap_or_else(|| "—".into()),
                )
                .style(Style::default().fg(theme.text_secondary)),
                Cell::from(bar_line),
            ]));
        }
    }

    if !fan_sensors.is_empty() {
        rows.push(Row::new(vec![String::new(); 5]));
        rows.push(
            Row::new(vec![
                format!(" ═══ {} ═══", translator.t("sensors.fan_speeds")),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            ])
            .style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
        );
        for s in &fan_sensors {
            let color = if s.value > 0.0 {
                theme.success
            } else {
                theme.text_secondary
            };
            let status = if s.value > 0.0 { "* ACTIVE" } else { "o OFF" };
            rows.push(
                Row::new(vec![
                    format!("  {}", s.label),
                    format!("{:.0} RPM", s.value),
                    String::new(),
                    String::new(),
                    status.to_string(),
                ])
                .style(Style::default().fg(color)),
            );
        }
    }

    if !voltage_sensors.is_empty() {
        rows.push(Row::new(vec![String::new(); 5]));
        rows.push(
            Row::new(vec![
                format!(" ═══ {} ═══", translator.t("sensors.voltages")),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            ])
            .style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
        );
        for s in &voltage_sensors {
            let color = theme.text;
            rows.push(
                Row::new(vec![
                    format!("  {}", s.label),
                    format!("{:.3} V", s.value),
                    String::new(),
                    String::new(),
                    String::new(),
                ])
                .style(Style::default().fg(color)),
            );
        }
    }

    if !power_sensors.is_empty() {
        rows.push(Row::new(vec![String::new(); 5]));
        rows.push(
            Row::new(vec![
                format!(" ═══ {} ═══", translator.t("sensors.power_section")),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            ])
            .style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
        );
        for s in &power_sensors {
            let color = if s.value > 100.0 {
                theme.warning
            } else {
                theme.text
            };
            rows.push(
                Row::new(vec![
                    format!("  {}", s.label),
                    format!("{:.2} W", s.value),
                    String::new(),
                    String::new(),
                    String::new(),
                ])
                .style(Style::default().fg(color)),
            );
        }
    }

    if !current_sensors.is_empty() {
        rows.push(Row::new(vec![String::new(); 5]));
        rows.push(
            Row::new(vec![
                format!(" ═══ {} ═══", translator.t("sensors.current_section")),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            ])
            .style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
        );
        for s in &current_sensors {
            let color = theme.text;
            rows.push(
                Row::new(vec![
                    format!("  {}", s.label),
                    format!("{:.3} A", s.value),
                    String::new(),
                    String::new(),
                    String::new(),
                ])
                .style(Style::default().fg(color)),
            );
        }
    }

    if !other_sensors.is_empty() {
        rows.push(Row::new(vec![String::new(); 5]));
        rows.push(
            Row::new(vec![
                format!(" ═══ {} ═══", translator.t("sensors.other_section")),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            ])
            .style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
        );
        for s in &other_sensors {
            rows.push(
                Row::new(vec![
                    format!("  {}", s.label),
                    format!("{:.2} {}", s.value, s.unit),
                    String::new(),
                    String::new(),
                    String::new(),
                ])
                .style(Style::default().fg(theme.text)),
            );
        }
    }

    let count = sensors.len();
    let sen_widths = [
        Constraint::Percentage(34),
        Constraint::Percentage(14),
        Constraint::Percentage(14),
        Constraint::Percentage(14),
        Constraint::Percentage(24),
    ];
    let headers: Vec<Cell> = [
        translator.t("sensors.sensor"),
        translator.t("sensors.value"),
        translator.t("sensors.max_seen"),
        translator.t("sensors.limit"),
        translator.t("header.status"),
    ]
    .iter()
    .enumerate()
    .map(|(i, label)| {
        Cell::from(sort_header(
            label,
            sen_sort.column as usize == i,
            sen_sort.ascending,
        ))
    })
    .collect();

    let table = Table::new(rows, sen_widths)
        .header(
            Row::new(headers)
                .style(
                    Style::default()
                        .fg(theme.primary)
                        .add_modifier(Modifier::BOLD),
                )
                .bottom_margin(1),
        )
        .block(
            Block::default()
                .title(format!(
                    " {} ({}) ",
                    translator.t("title.hardware_sensors"),
                    count
                ))
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );

    f.render_widget(table, sensors_area);
    record_table_hit(
        &mut state.ui_hit_map,
        12,
        0,
        sensors_area,
        &sen_widths,
        0,
        1,
        0,
        0,
    );
}
