use super::*;

pub(super) fn render_network_tab(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    is_safe_mode: bool,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    if is_safe_mode {
        let message = Paragraph::new(translator.t("msg.network_disabled_safe"))
            .style(Style::default().fg(theme.text_secondary))
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .title(translator.t("title.network_interfaces"))
                    .borders(Borders::ALL)
                    .border_type(crate::term::widgets::BorderType::Rounded)
                    .border_style(Style::default().fg(theme.text_secondary)),
            );
        f.render_widget(message, area);
        return;
    }

    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(6)])
        .split(area);
    let subtabs = Tabs::new(vec![
        " Interfaces & Sockets ".to_string(),
        " Routes, DNS & Latency ".to_string(),
        " Per-Process Bandwidth ".to_string(),
    ])
    .select(state.network_subtab.min(2))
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
            .title(" Network ")
            .title(
                crate::term::widgets::block::Title::from(" [Left/Right: Subtab] ")
                    .alignment(Alignment::Right),
            )
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.primary)),
    );
    f.render_widget(subtabs, outer[0]);

    if state.network_subtab == 1 {
        render_network_routes_dns_subtab(f, state, outer[1], theme);
        return;
    } else if state.network_subtab == 2 {
        render_network_proc_bw_subtab(f, state, outer[1], theme);
        return;
    }
    let area = outer[1];

    let networks = &state.dynamic_data.networks;
    let iface_height = ((networks.len() as u16) + 4).clamp(5, 9);
    let show_filter_bar = state.editing_filter || !state.socket_filter.is_empty();
    let show_hist = !state.net_iface_history.is_empty() && area.height >= 20;
    let chunks = if show_filter_bar {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints(if show_hist {
                vec![
                    Constraint::Length(iface_height),
                    Constraint::Length(4),
                    Constraint::Length(3),
                    Constraint::Min(6),
                ]
            } else {
                vec![
                    Constraint::Length(iface_height),
                    Constraint::Length(3),
                    Constraint::Min(6),
                ]
            })
            .split(area)
    } else {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints(if show_hist {
                vec![
                    Constraint::Length(iface_height),
                    Constraint::Length(4),
                    Constraint::Min(6),
                ]
            } else {
                vec![Constraint::Length(iface_height), Constraint::Min(6)]
            })
            .split(area)
    };

    let n_sort = state.net_sort;
    let headers: Vec<Cell> = [
        translator.t("network.iface"),
        translator.t("network.status"),
        "Link / Wi-Fi".to_string(),
        "MTU".to_string(),
        translator.t("network.down_rate"),
        translator.t("network.up_rate"),
        translator.t("network.total_down"),
        translator.t("network.total_up"),
        translator.t("network.packets"),
    ]
    .iter()
    .enumerate()
    .map(|(i, label)| {
        Cell::from(sort_header(
            label,
            n_sort.column as usize == i,
            n_sort.ascending,
        ))
    })
    .collect();

    let mut sorted_nets: Vec<&crate::types::DetailedNetInfo> = networks.iter().collect();
    sorted_nets.sort_by(|a, b| {
        let cmp = match n_sort.column {
            1 => a.is_up.cmp(&b.is_up),
            2 => a
                .link_speed_mbps
                .unwrap_or(0)
                .cmp(&b.link_speed_mbps.unwrap_or(0)),
            3 => a.mtu.unwrap_or(0).cmp(&b.mtu.unwrap_or(0)),
            4 => a.down_rate.cmp(&b.down_rate),
            5 => a.up_rate.cmp(&b.up_rate),
            6 => a.total_down.cmp(&b.total_down),
            7 => a.total_up.cmp(&b.total_up),
            8 => a
                .packets_rx
                .saturating_add(a.packets_tx)
                .cmp(&b.packets_rx.saturating_add(b.packets_tx)),
            _ => a.name.cmp(&b.name),
        };
        if n_sort.ascending {
            cmp
        } else {
            cmp.reverse()
        }
    });

    let rows = sorted_nets.iter().map(|net| {
        let link_str = if let Some(dbm) = net.wifi_signal_dbm {
            if let Some(q) = net.wifi_quality {
                format!("{}dBm (Q:{})", dbm, q)
            } else {
                format!("{}dBm", dbm)
            }
        } else if let Some(mbps) = net.link_speed_mbps {
            if mbps >= 1000 {
                format!("{} Gbps", mbps / 1000)
            } else {
                format!("{} Mbps", mbps)
            }
        } else {
            "-".to_string()
        };
        let mtu_str = net
            .mtu
            .map(|m| m.to_string())
            .unwrap_or_else(|| "-".to_string());

        let status_cell = if net.is_up {
            Cell::from("● UP").style(
                Style::default()
                    .fg(theme.success)
                    .add_modifier(Modifier::BOLD),
            )
        } else {
            Cell::from("○ DOWN").style(Style::default().fg(theme.error))
        };
        let down_style = if net.down_rate > 0 {
            Style::default()
                .fg(theme.success)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.text_secondary)
        };
        let up_style = if net.up_rate > 0 {
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.text_secondary)
        };

        Row::new(vec![
            Cell::from(net.name.clone()).style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            status_cell,
            Cell::from(link_str).style(Style::default().fg(theme.highlight)),
            Cell::from(mtu_str).style(Style::default().fg(theme.text_secondary)),
            Cell::from(format_rate(net.down_rate)).style(down_style),
            Cell::from(format_rate(net.up_rate)).style(up_style),
            Cell::from(format_size(net.total_down)).style(Style::default().fg(theme.text)),
            Cell::from(format_size(net.total_up)).style(Style::default().fg(theme.text)),
            Cell::from(format!("{}/{}", net.packets_rx, net.packets_tx))
                .style(Style::default().fg(theme.text_secondary)),
        ])
    });

    let iface_widths = [
        Constraint::Min(10),
        Constraint::Length(6),
        Constraint::Length(16),
        Constraint::Length(7),
        Constraint::Length(11),
        Constraint::Length(11),
        Constraint::Length(11),
        Constraint::Length(11),
        Constraint::Length(15),
    ];
    let iface_table = Table::new(rows, iface_widths)
        .header(
            Row::new(headers).style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
        )
        .block(
            Block::default()
                .title(format!(" {} ", translator.t("title.network_interfaces")))
                .borders(Borders::ALL)
                .border_type(crate::term::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );

    let net_len = sorted_nets.len();
    f.render_widget(iface_table, chunks[0]);
    record_table_hit(
        &mut state.ui_hit_map,
        5,
        0,
        chunks[0],
        &iface_widths,
        0,
        0,
        0,
        net_len,
    );

    let (filter_chunk, socket_area) = if show_hist {
        let primary_iface = sorted_nets
            .iter()
            .find(|n| n.is_up && n.name != "lo")
            .or_else(|| sorted_nets.first())
            .map(|n| n.name.clone())
            .unwrap_or_default();
        if let Some((rx_hist, tx_hist)) = state.net_iface_history.get(&primary_iface) {
            let half = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
                .split(chunks[1]);
            let rx_data: Vec<u64> = rx_hist.iter().copied().collect();
            let tx_data: Vec<u64> = tx_hist.iter().copied().collect();
            let rx_block = Block::default()
                .title(format!(" {} RX History ", primary_iface))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border));
            let rx_inner = rx_block.inner(half[0]);
            f.render_widget(rx_block, half[0]);
            let rx_sp = Sparkline::default()
                .data(&rx_data)
                .style(Style::default().fg(theme.success));
            let tx_block = Block::default()
                .title(format!(" {} TX History ", primary_iface))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border));
            let tx_inner = tx_block.inner(half[1]);
            f.render_widget(tx_block, half[1]);
            let tx_sp = Sparkline::default()
                .data(&tx_data)
                .style(Style::default().fg(theme.accent));
            f.render_widget(rx_sp, rx_inner);
            f.render_widget(tx_sp, tx_inner);
        }
        if show_filter_bar {
            (Some(chunks[2]), chunks[3])
        } else {
            (None, chunks[2])
        }
    } else if show_filter_bar {
        (Some(chunks[1]), chunks[2])
    } else {
        (None, chunks[1])
    };

    if let Some(f_area) = filter_chunk {
        let prompt = if state.editing_filter {
            format!("{}█", state.edit_buffer)
        } else {
            state.socket_filter.clone()
        };
        let filter_widget = Paragraph::new(prompt)
            .style(if state.editing_filter {
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.success)
            })
            .block(
                Block::default()
                    .title(" Socket Filter (port / IP / state / process) ")
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(if state.editing_filter {
                        theme.primary
                    } else {
                        theme.border
                    })),
            );
        f.render_widget(filter_widget, f_area);
    }

    let mut filtered_sockets = crate::monitors::network_sockets::filter_sockets(
        &state.dynamic_data.sockets,
        &state.socket_filter,
    );
    let s_sort = state.socket_sort;
    filtered_sockets.sort_by(|a, b| {
        let cmp = match s_sort.column {
            1 => a
                .local_addr
                .cmp(&b.local_addr)
                .then_with(|| a.local_port.cmp(&b.local_port)),
            2 => a
                .remote_addr
                .cmp(&b.remote_addr)
                .then_with(|| a.remote_port.cmp(&b.remote_port)),
            3 => a.state.cmp(&b.state),
            4 => a
                .tx_queue
                .saturating_add(a.rx_queue)
                .cmp(&b.tx_queue.saturating_add(b.rx_queue)),
            5 => a.retransmits.cmp(&b.retransmits),
            6 => a
                .process_name
                .as_deref()
                .unwrap_or("")
                .cmp(b.process_name.as_deref().unwrap_or("")),
            7 => a.inode.cmp(&b.inode),
            _ => a.protocol.as_str().cmp(b.protocol.as_str()),
        };
        if s_sort.ascending {
            cmp
        } else {
            cmp.reverse()
        }
    });
    let socket_headers: Vec<Cell> = [
        translator.t("network.proto"),
        translator.t("network.local_addr"),
        translator.t("network.remote_addr"),
        translator.t("network.state"),
        "TxQ/RxQ".to_string(),
        "Retr".to_string(),
        translator.t("network.pid_prog"),
        translator.t("network.inode"),
    ]
    .iter()
    .enumerate()
    .map(|(i, label)| {
        Cell::from(sort_header(
            label,
            s_sort.column as usize == i,
            s_sort.ascending,
        ))
    })
    .collect();

    let total_sockets = filtered_sockets.len();
    let socket_block = Block::default()
        .borders(Borders::ALL)
        .border_type(crate::term::widgets::BorderType::Rounded)
        .border_style(Style::default().fg(theme.border));

    let inner_area = socket_block.inner(socket_area);
    let visible_rows = inner_area.height.saturating_sub(1).max(1) as usize;

    let selected_idx = state
        .network_socket_scroll
        .min(total_sockets.saturating_sub(1));
    let scroll_start = if selected_idx >= visible_rows {
        selected_idx + 1 - visible_rows
    } else {
        0
    };
    let end = (scroll_start + visible_rows).min(total_sockets);

    let range_title = if total_sockets == 0 {
        format!(" {} (0) ", translator.t("network.active_sockets"))
    } else {
        format!(
            " {} [{}-{}/{}] ",
            translator.t("network.active_sockets"),
            scroll_start + 1,
            end,
            total_sockets
        )
    };

    let socket_rows = filtered_sockets[scroll_start..end]
        .iter()
        .enumerate()
        .map(|(rel_idx, s)| {
            let is_selected = scroll_start + rel_idx == selected_idx;
            let local = if s.local_port == 0 {
                if matches!(
                    s.protocol,
                    crate::types::SocketProtocol::Tcp6 | crate::types::SocketProtocol::Udp6
                ) {
                    format!("[{}]:*", s.local_addr)
                } else {
                    format!("{}:*", s.local_addr)
                }
            } else if matches!(
                s.protocol,
                crate::types::SocketProtocol::Tcp6 | crate::types::SocketProtocol::Udp6
            ) {
                format!("[{}]:{}", s.local_addr, s.local_port)
            } else {
                format!("{}:{}", s.local_addr, s.local_port)
            };

            let remote = if s.remote_port == 0 {
                if matches!(
                    s.protocol,
                    crate::types::SocketProtocol::Tcp6 | crate::types::SocketProtocol::Udp6
                ) {
                    format!("[{}]:*", s.remote_addr)
                } else {
                    format!("{}:*", s.remote_addr)
                }
            } else if matches!(
                s.protocol,
                crate::types::SocketProtocol::Tcp6 | crate::types::SocketProtocol::Udp6
            ) {
                format!("[{}]:{}", s.remote_addr, s.remote_port)
            } else {
                format!("{}:{}", s.remote_addr, s.remote_port)
            };

            let proc_display = match (s.pid, &s.process_name) {
                (Some(pid), Some(name)) => format!("{}/{}", pid, name),
                (Some(pid), None) => pid.to_string(),
                _ => "-".to_string(),
            };

            let queue_str = if s.tx_queue > 0 || s.rx_queue > 0 {
                format!("{}/{}", s.tx_queue, s.rx_queue)
            } else {
                "0/0".to_string()
            };
            let retr_style = if s.retransmits > 0 {
                Style::default()
                    .fg(theme.warning)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.text_secondary)
            };

            let state_style = match s.state.as_str() {
                "LISTEN" => Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
                "ESTABLISHED" | "ESTAB" => Style::default().fg(theme.success),
                "TIME_WAIT" | "CLOSE_WAIT" | "SYN_SENT" | "SYN_RECV" => {
                    Style::default().fg(theme.warning)
                }
                _ => Style::default().fg(theme.text_secondary),
            };

            let row_style = if is_selected {
                Style::default()
                    .fg(theme.highlight)
                    .add_modifier(Modifier::REVERSED)
            } else {
                Style::default().fg(theme.text)
            };

            Row::new(vec![
                Cell::from(s.protocol.as_str().to_string())
                    .style(Style::default().fg(theme.accent)),
                Cell::from(truncate_string(&local, 26)),
                Cell::from(truncate_string(&remote, 26)),
                Cell::from(s.state.clone()).style(state_style),
                Cell::from(queue_str),
                Cell::from(s.retransmits.to_string()).style(retr_style),
                Cell::from(truncate_string(&proc_display, 22))
                    .style(Style::default().fg(theme.highlight)),
                Cell::from(if s.inode > 0 {
                    s.inode.to_string()
                } else {
                    "-".to_string()
                })
                .style(Style::default().fg(theme.text_secondary)),
            ])
            .style(row_style)
        });

    let socket_widths = [
        Constraint::Length(6),
        Constraint::Min(20),
        Constraint::Min(20),
        Constraint::Length(12),
        Constraint::Length(11),
        Constraint::Length(6),
        Constraint::Length(22),
        Constraint::Length(9),
    ];
    let socket_table = Table::new(socket_rows, socket_widths)
        .header(
            Row::new(socket_headers).style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
        )
        .block(
            socket_block.title(range_title).title(
                crate::term::widgets::block::Title::from(
                    " [/: Filter | Enter: Inspect PID | Up/Down: Select] ",
                )
                .alignment(Alignment::Right),
            ),
        );

    f.render_widget(socket_table, socket_area);
    record_table_hit(
        &mut state.ui_hit_map,
        5,
        1,
        socket_area,
        &socket_widths,
        0,
        0,
        scroll_start,
        total_sockets,
    );
}

fn render_network_routes_dns_subtab(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    theme: &crate::ui::colors::ColorScheme,
) {
    let nd = &state.dynamic_data.deep.network_deep;
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(5), Constraint::Min(6)])
        .split(area);

    let dns_str = if nd.dns_servers.is_empty() {
        "-".to_string()
    } else {
        nd.dns_servers.join(", ")
    };
    let search_str = if nd.search_domains.is_empty() {
        "-".to_string()
    } else {
        nd.search_domains.join(", ")
    };
    let gw_str = nd.gateway_ip.as_deref().unwrap_or("-");
    let rtt_str = nd
        .gateway_rtt_ms
        .map(|ms| format!("{:.2} ms", ms))
        .unwrap_or_else(|| "N/A".to_string());
    let info_lines = vec![
        Line::from(vec![
            Span::styled(
                " DNS Servers:    ",
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(dns_str, Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled(
                " Search Domains: ",
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(search_str, Style::default().fg(theme.text_secondary)),
        ]),
        Line::from(vec![
            Span::styled(
                " Default Gateway:",
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(" {}   RTT: {}", gw_str, rtt_str),
                Style::default().fg(theme.success),
            ),
        ]),
    ];
    let top_box = Paragraph::new(info_lines).block(
        Block::default()
            .title(" DNS & Gateway Latency ")
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border)),
    );
    f.render_widget(top_box, chunks[0]);

    let total = nd.routes.len();
    let offset = state.network_deep_scroll.min(total.saturating_sub(1));
    state.network_deep_scroll = offset;
    let visible = chunks[1].height.saturating_sub(3) as usize;
    let rows = nd.routes.iter().skip(offset).take(visible.max(1)).map(|r| {
        Row::new(vec![
            Cell::from(r.iface.clone()).style(Style::default().fg(theme.primary)),
            Cell::from(r.destination.clone()).style(Style::default().fg(theme.text)),
            Cell::from(r.gateway.clone()).style(Style::default().fg(theme.accent)),
            Cell::from(r.mask.clone()).style(Style::default().fg(theme.text_secondary)),
            Cell::from(r.flags.clone()).style(Style::default().fg(theme.highlight)),
            Cell::from(r.metric.to_string()).style(Style::default().fg(theme.text_secondary)),
        ])
    });
    let table = Table::new(
        rows,
        [
            Constraint::Length(14),
            Constraint::Length(18),
            Constraint::Length(18),
            Constraint::Length(18),
            Constraint::Length(8),
            Constraint::Min(8),
        ],
    )
    .header(
        Row::new([
            "Interface",
            "Destination",
            "Gateway",
            "Netmask",
            "Flags",
            "Metric",
        ])
        .style(
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(
        Block::default()
            .title(format!(" Routing Table ({}) [Up/Down: Scroll] ", total))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border)),
    );
    f.render_widget(table, chunks[1]);
}

fn render_network_proc_bw_subtab(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    theme: &crate::ui::colors::ColorScheme,
) {
    let list = &state.dynamic_data.deep.network_deep.proc_net_bw;
    if list.is_empty() {
        let p = Paragraph::new(
            "No per-process socket attribution visible (some /proc/<pid>/fd links require root).",
        )
        .alignment(Alignment::Center)
        .style(Style::default().fg(theme.text_secondary))
        .block(
            Block::default()
                .title(" Per-Process Network Attribution ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );
        f.render_widget(p, area);
        return;
    }
    let total = list.len();
    let offset = state.network_deep_scroll.min(total.saturating_sub(1));
    state.network_deep_scroll = offset;
    let visible = area.height.saturating_sub(3) as usize;
    let rows = list.iter().skip(offset).take(visible.max(1)).map(|e| {
        Row::new(vec![
            Cell::from(e.pid.to_string()).style(Style::default().fg(theme.text_secondary)),
            Cell::from(truncate_string(&e.name, 26)).style(Style::default().fg(theme.primary)),
            Cell::from(e.conn_count.to_string()).style(Style::default().fg(theme.highlight)),
            Cell::from(format!("{:.2}/s", e.conn_rate_per_s))
                .style(Style::default().fg(theme.accent)),
            Cell::from(format_rate(e.rx_bytes_s)).style(Style::default().fg(theme.success)),
            Cell::from(format_rate(e.tx_bytes_s)).style(Style::default().fg(theme.warning)),
        ])
    });
    let table = Table::new(
        rows,
        [
            Constraint::Length(9),
            Constraint::Min(22),
            Constraint::Length(10),
            Constraint::Length(12),
            Constraint::Length(14),
            Constraint::Length(14),
        ],
    )
    .header(
        Row::new([
            "PID",
            "Process",
            "Conns",
            "Conn Rate",
            "RX Queue/s",
            "TX Queue/s",
        ])
        .style(
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(
        Block::default()
            .title(format!(
                " Per-Process Network & Connection Rate ({}) [Up/Down: Scroll] ",
                total
            ))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border)),
    );
    f.render_widget(table, area);
}
