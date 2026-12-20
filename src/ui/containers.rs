use super::*;

pub(super) fn render_containers_tab(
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
        &[" Docker / Podman ", " VMs & Guests ", " Kubernetes Node "],
        state.containers_subtab.min(2),
        " Containers & Virtualization ",
        " [Left/Right: Subtab | Up/Down: Scroll] ",
        theme,
    );
    match state.containers_subtab {
        1 => render_virt_guests_subtab(f, state, outer[1], theme),
        2 => render_k8s_node_subtab(f, state, outer[1], theme),
        _ => render_docker_containers_subtab(f, state, outer[1], translator, theme),
    }
}

fn render_virt_guests_subtab(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    theme: &crate::ui::colors::ColorScheme,
) {
    let guests = &state.dynamic_data.deep.virt_guests;
    if guests.is_empty() {
        let p = Paragraph::new(
            "No libvirt / LXC / systemd-nspawn guests detected (virsh, lxc/lxc-ls, machinectl).",
        )
        .alignment(Alignment::Center)
        .style(Style::default().fg(theme.text_secondary))
        .block(
            Block::default()
                .title(" Virtualization Guests ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );
        f.render_widget(p, area);
        return;
    }
    let total = guests.len();
    let offset = state.containers_detail_scroll.min(total.saturating_sub(1));
    state.containers_detail_scroll = offset;
    let vis = area.height.saturating_sub(3) as usize;
    let rows = guests.iter().skip(offset).take(vis.max(1)).map(|g| {
        let sc = if g.state.to_ascii_lowercase().contains("run") {
            theme.success
        } else {
            theme.warning
        };
        Row::new(vec![
            Cell::from(g.hypervisor.clone()).style(Style::default().fg(theme.accent)),
            Cell::from(g.name.clone()).style(Style::default().fg(theme.primary)),
            Cell::from(g.state.clone()).style(Style::default().fg(sc).add_modifier(Modifier::BOLD)),
            Cell::from(g.detail.clone()).style(Style::default().fg(theme.text_secondary)),
        ])
    });
    let table = Table::new(
        rows,
        [
            Constraint::Length(12),
            Constraint::Length(24),
            Constraint::Length(16),
            Constraint::Min(20),
        ],
    )
    .header(
        Row::new(vec!["Hypervisor", "Guest Name", "State", "Detail"]).style(
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(
        Block::default()
            .title(format!(" VMs & Guests ({}) ", total))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border)),
    );
    f.render_widget(table, area);
}

fn render_k8s_node_subtab(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    theme: &crate::ui::colors::ColorScheme,
) {
    let k = &state.dynamic_data.deep.k8s_node;
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(6)])
        .split(area);
    let summary = Paragraph::new(format!(
        " Node: {}   |   Status: {}   |   Source: {}   |   {} ",
        k.node_name, k.status, k.source, k.note
    ))
    .style(Style::default().fg(if k.available {
        theme.success
    } else {
        theme.text_secondary
    }))
    .block(
        Block::default()
            .title(" Kubernetes Node (Read-Only) ")
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border)),
    );
    f.render_widget(summary, chunks[0]);

    if k.pods.is_empty() {
        let p = Paragraph::new(
            "No pods/containers listed. Enable kubelet read-only :10255 or authorize crictl.",
        )
        .alignment(Alignment::Center)
        .style(Style::default().fg(theme.text_secondary))
        .block(
            Block::default()
                .title(" Pods / CRI Containers ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );
        f.render_widget(p, chunks[1]);
        return;
    }
    let total = k.pods.len();
    let offset = state.containers_detail_scroll.min(total.saturating_sub(1));
    state.containers_detail_scroll = offset;
    let vis = chunks[1].height.saturating_sub(3) as usize;
    let rows = k.pods.iter().skip(offset).take(vis.max(1)).map(|pod| {
        let sc = if pod.state.eq_ignore_ascii_case("Running") {
            theme.success
        } else {
            theme.warning
        };
        Row::new(vec![
            Cell::from(pod.namespace.clone()).style(Style::default().fg(theme.accent)),
            Cell::from(pod.name.clone()).style(Style::default().fg(theme.primary)),
            Cell::from(pod.container.clone()).style(Style::default().fg(theme.text)),
            Cell::from(pod.state.clone()).style(Style::default().fg(sc)),
        ])
    });
    let table = Table::new(
        rows,
        [
            Constraint::Length(18),
            Constraint::Min(24),
            Constraint::Length(22),
            Constraint::Length(14),
        ],
    )
    .header(
        Row::new(vec!["Namespace", "Pod / Name", "Container", "State"]).style(
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(
        Block::default()
            .title(format!(" Pods / CRI Containers ({}) ", total))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border)),
    );
    f.render_widget(table, chunks[1]);
}

fn render_docker_containers_subtab(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    use crate::term::widgets::BorderType;
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(6)])
        .split(area);
    let subtabs = Tabs::new(vec![
        " Docker / Podman ".to_string(),
        " VMs & Guests ".to_string(),
        " Kubernetes Node ".to_string(),
    ])
    .select(state.containers_subtab.min(2))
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
            .title(" Containers & Virtualization ")
            .title(
                crate::term::widgets::block::Title::from(" [Left/Right: Subtab] ")
                    .alignment(Alignment::Right),
            )
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.primary)),
    );
    f.render_widget(subtabs, outer[0]);

    if state.containers_subtab == 1 {
        render_virt_guests_subtab(f, state, outer[1], theme);
        return;
    } else if state.containers_subtab == 2 {
        render_k8s_node_subtab(f, state, outer[1], theme);
        return;
    }
    let area = outer[1];

    if let Some(err) = &state.dynamic_data.docker_error {
        let text = Paragraph::new(format!("Docker Error: {}", err))
            .style(Style::default().fg(theme.error))
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .style(Style::default().fg(theme.border))
                    .title(translator.t("msg.docker_unavailable")),
            );
        f.render_widget(text, area);
        return;
    }

    if state.dynamic_data.containers.is_empty() {
        let text = Paragraph::new(translator.t("msg.docker_disabled_or_none"))
            .style(Style::default().fg(theme.text_secondary))
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .style(Style::default().fg(theme.border))
                    .title(translator.t("title.containers")),
            );
        f.render_widget(text, area);
        return;
    }

    let containers = &state.dynamic_data.containers;

    let ct_sort = state.container_sort;
    let headers: Vec<Cell> = [
        translator.t("containers.id"),
        translator.t("header.name"),
        translator.t("containers.image"),
        translator.t("header.status"),
        translator.t("header.cpu"),
        translator.t("header.memory"),
        translator.t("containers.net_down"),
        translator.t("containers.net_up"),
        translator.t("containers.disk_r"),
        translator.t("containers.disk_w"),
        translator.t("containers.ports"),
    ]
    .iter()
    .enumerate()
    .map(|(i, label)| {
        Cell::from(sort_header(
            label,
            ct_sort.column as usize == i,
            ct_sort.ascending,
        ))
    })
    .collect();

    let rows = containers.iter().map(|c| {
        let status_color = if c.status.to_lowercase().contains("up") {
            theme.success
        } else if c.status.to_lowercase().contains("exit") {
            theme.error
        } else {
            theme.warning
        };

        Row::new(vec![
            Cell::from(c.id.clone()).style(Style::default().fg(theme.text_secondary)),
            Cell::from(truncate_string(&c.name, 20)).style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Cell::from(truncate_string(&c.image, 25)).style(Style::default().fg(theme.accent)),
            Cell::from(c.status.clone()).style(
                Style::default()
                    .fg(status_color)
                    .add_modifier(Modifier::BOLD),
            ),
            Cell::from(c.cpu.clone()).style(Style::default().fg(theme.text)),
            Cell::from(c.mem.clone()).style(Style::default().fg(theme.text)),
            Cell::from(c.net_down.clone()).style(Style::default().fg(theme.success)),
            Cell::from(c.net_up.clone()).style(Style::default().fg(theme.warning)),
            Cell::from(c.disk_r.clone()).style(Style::default().fg(theme.text_secondary)),
            Cell::from(c.disk_w.clone()).style(Style::default().fg(theme.text_secondary)),
            Cell::from(truncate_string(&c.ports, 20)).style(Style::default().fg(theme.highlight)),
        ])
    });

    let ct_widths = [
        Constraint::Length(12),
        Constraint::Min(15),
        Constraint::Length(25),
        Constraint::Length(12),
        Constraint::Length(8),
        Constraint::Length(10),
        Constraint::Length(10),
        Constraint::Length(10),
        Constraint::Length(10),
        Constraint::Length(10),
        Constraint::Min(15),
    ];
    let table = Table::new(rows, ct_widths)
        .header(
            Row::new(headers).style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
        )
        .highlight_style(
            Style::default()
                .bg(theme.border)
                .fg(theme.highlight)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ")
        .block(
            Block::default()
                .title(format!(" {} ", {
                    let title_fmt = translator.t("containers.title_with_controls");
                    if title_fmt.contains("{}") {
                        title_fmt.replacen("{}", &containers.len().to_string(), 1)
                    } else {
                        format!("{} ({})", title_fmt, containers.len())
                    }
                }))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );

    let ct_len = containers.len();
    f.render_stateful_widget(table, area, &mut state.container_table_state);
    record_table_hit(
        &mut state.ui_hit_map,
        11,
        0,
        area,
        &ct_widths,
        3,
        0,
        state.container_table_state.offset(),
        ct_len,
    );
}
