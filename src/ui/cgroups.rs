use super::*;

pub(super) fn render_cgroups_tab(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    translator: &Translator,
    theme: &crate::ui::colors::ColorScheme,
) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(6)])
        .split(area);

    let deep = &state.dynamic_data.deep;
    let total_slices = deep.cgroups.len();
    let total_throttled: u64 = deep.cgroups.iter().map(|c| c.nr_throttled).sum();
    let status_text = if deep.cgroup_v2_available {
        format!(
            " cgroup v2: Active  |  Slices: {}  |  Total Throttled Periods: {}  |  [Up/Down: Scroll | Click Header: Sort] ",
            total_slices, total_throttled
        )
    } else if total_slices > 0 {
        format!(
            " cgroup v2 Slices: {}  |  Total Throttled Periods: {} ",
            total_slices, total_throttled
        )
    } else {
        " cgroup v2 unified hierarchy not detected (/sys/fs/cgroup/cgroup.controllers missing) "
            .to_string()
    };

    let summary = Paragraph::new(status_text)
        .style(Style::default().fg(if total_throttled > 0 {
            theme.warning
        } else {
            theme.success
        }))
        .block(
            Block::default()
                .title(format!(" {} ", translator.t("title.cgroups")))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );
    f.render_widget(summary, chunks[0]);

    if deep.cgroups.is_empty() {
        let empty = Paragraph::new(
            "No cgroup v2 slices collected yet (switch to this tab on a Linux cgroup v2 host).",
        )
        .alignment(Alignment::Center)
        .style(Style::default().fg(theme.text_secondary))
        .block(
            Block::default()
                .title(" Slices ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );
        f.render_widget(empty, chunks[1]);
        return;
    }

    let c_sort = state.cgroups_sort;
    let headers: Vec<Cell> = [
        "Slice / Cgroup",
        "CPU %",
        "Quota",
        "Throttled",
        "Mem Cur / Max",
        "I/O Read",
        "I/O Write",
        "PIDs",
    ]
    .iter()
    .enumerate()
    .map(|(i, lbl)| {
        Cell::from(sort_header(
            lbl,
            c_sort.column as usize == i,
            c_sort.ascending,
        ))
    })
    .collect();

    let mut sorted: Vec<&crate::types::CgroupSliceInfo> = deep.cgroups.iter().collect();
    sorted.sort_by(|a, b| {
        let cmp = match c_sort.column {
            1 => a
                .cpu_pct
                .partial_cmp(&b.cpu_pct)
                .unwrap_or(std::cmp::Ordering::Equal),
            2 => a
                .cpu_quota_us
                .unwrap_or(u64::MAX)
                .cmp(&b.cpu_quota_us.unwrap_or(u64::MAX)),
            3 => a.nr_throttled.cmp(&b.nr_throttled),
            4 => a.mem_current.cmp(&b.mem_current),
            5 => a.io_read_bytes.cmp(&b.io_read_bytes),
            6 => a.io_write_bytes.cmp(&b.io_write_bytes),
            7 => a.pids_current.cmp(&b.pids_current),
            _ => a.path.cmp(&b.path),
        };
        if c_sort.ascending {
            cmp
        } else {
            cmp.reverse()
        }
    });

    let total_len = sorted.len();
    let max_scroll = total_len.saturating_sub(1);
    let offset = state.cgroups_scroll.min(max_scroll);
    state.cgroups_scroll = offset;
    let visible_rows = chunks[1].height.saturating_sub(3) as usize;

    let rows = sorted
        .iter()
        .skip(offset)
        .take(visible_rows.max(1))
        .map(|cg| {
            let quota_str = match cg.cpu_quota_us {
                Some(q) => format!("{:.1} cores", q as f64 / cg.cpu_period_us.max(1) as f64),
                None => "max".to_string(),
            };
            let thr_str = if cg.nr_throttled > 0 {
                format!(
                    "{} ({:.1}ms)",
                    cg.nr_throttled,
                    cg.throttled_usec as f64 / 1000.0
                )
            } else {
                "0".to_string()
            };
            let mem_max_str = cg
                .mem_max
                .map(format_size)
                .unwrap_or_else(|| "max".to_string());
            let pids_max_str = cg
                .pids_max
                .map(|m| m.to_string())
                .unwrap_or_else(|| "max".to_string());
            Row::new(vec![
                Cell::from(truncate_string(&cg.path, 34)).style(Style::default().fg(theme.primary)),
                Cell::from(format!("{:.1}%", cg.cpu_pct))
                    .style(Style::default().fg(get_usage_color(cg.cpu_pct))),
                Cell::from(quota_str).style(Style::default().fg(theme.text_secondary)),
                Cell::from(thr_str).style(Style::default().fg(if cg.nr_throttled > 0 {
                    theme.warning
                } else {
                    theme.text_secondary
                })),
                Cell::from(format!("{} / {}", format_size(cg.mem_current), mem_max_str))
                    .style(Style::default().fg(theme.text)),
                Cell::from(format_size(cg.io_read_bytes)).style(Style::default().fg(theme.success)),
                Cell::from(format_size(cg.io_write_bytes))
                    .style(Style::default().fg(theme.warning)),
                Cell::from(format!("{} / {}", cg.pids_current, pids_max_str))
                    .style(Style::default().fg(theme.accent)),
            ])
        });

    let widths = [
        Constraint::Min(24),
        Constraint::Length(8),
        Constraint::Length(11),
        Constraint::Length(15),
        Constraint::Length(22),
        Constraint::Length(11),
        Constraint::Length(11),
        Constraint::Length(13),
    ];

    let table = Table::new(rows, widths)
        .header(
            Row::new(headers).style(
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
        )
        .block(
            Block::default()
                .title(format!(
                    " cgroup v2 Slices ({}/{}) ",
                    offset.saturating_add(1),
                    total_len
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border)),
        );
    f.render_widget(table, chunks[1]);
    record_table_hit(
        &mut state.ui_hit_map,
        13,
        0,
        chunks[1],
        &widths,
        0,
        0,
        offset,
        total_len,
    );
}
