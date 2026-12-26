use super::*;
use crate::types::{ModalHitArea, ModalHitKind, ProcessSortBy, TableHitArea};
use crate::utils::LockExt;

fn is_double_click(state: &mut AppState, col: u16, row: u16) -> bool {
    let now = std::time::Instant::now();
    let hit = match state.last_mouse_click {
        Some((prev_t, pc, pr)) => {
            pc == col && pr == row && now.duration_since(prev_t).as_millis() <= 400
        }
        None => false,
    };
    if hit {
        state.last_mouse_click = None;
    } else {
        state.last_mouse_click = Some((now, col, row));
    }
    hit
}

fn handle_modal_mouse(state: &mut AppState, mouse: MouseEvent, modal: &ModalHitArea) -> bool {
    let inside = mouse.column >= modal.x
        && mouse.column < modal.x.saturating_add(modal.width)
        && mouse.row >= modal.y
        && mouse.row < modal.y.saturating_add(modal.height);

    match mouse.kind {
        MouseEventKind::ScrollDown => match modal.kind {
            ModalHitKind::Palette => {
                if modal.item_count > 0 {
                    state.palette_selected_idx =
                        (state.palette_selected_idx + 1).min(modal.item_count - 1);
                }
            }
            ModalHitKind::Help => {
                state.help_scroll = state.help_scroll.saturating_add(3);
            }
            ModalHitKind::Alerts => {
                state.alerts_scroll = state.alerts_scroll.saturating_add(3);
            }
            ModalHitKind::Settings => {
                if state.settings_selected_idx < 8 {
                    state.settings_selected_idx += 1;
                }
            }
            ModalHitKind::Signal => {
                if let Some((_, _, ref mut sel_idx)) = state.signal_modal {
                    if *sel_idx + 1 < crate::types::POSIX_SIGNALS.len() {
                        *sel_idx += 1;
                    } else {
                        *sel_idx = 0;
                    }
                }
            }
            ModalHitKind::Ioprio => {
                if let Some((_, _, ref mut sel_idx)) = state.ioprio_modal {
                    let count = crate::types::IO_PRIORITY_PRESETS.len();
                    *sel_idx = (*sel_idx + 1) % count;
                }
            }
            ModalHitKind::Viewer => {
                if let Some((_, _, ref logs, ref mut scroll)) = state.viewing_container_logs {
                    let max_scroll = logs.len().saturating_sub(1);
                    *scroll = (*scroll + 3).min(max_scroll);
                }
            }
            ModalHitKind::Affinity => {}
        },
        MouseEventKind::ScrollUp => match modal.kind {
            ModalHitKind::Palette => {
                state.palette_selected_idx = state.palette_selected_idx.saturating_sub(1);
            }
            ModalHitKind::Help => {
                state.help_scroll = state.help_scroll.saturating_sub(3);
            }
            ModalHitKind::Alerts => {
                state.alerts_scroll = state.alerts_scroll.saturating_sub(3);
            }
            ModalHitKind::Settings => {
                state.settings_selected_idx = state.settings_selected_idx.saturating_sub(1);
            }
            ModalHitKind::Signal => {
                if let Some((_, _, ref mut sel_idx)) = state.signal_modal {
                    if *sel_idx > 0 {
                        *sel_idx -= 1;
                    } else {
                        *sel_idx = crate::types::POSIX_SIGNALS.len() - 1;
                    }
                }
            }
            ModalHitKind::Ioprio => {
                if let Some((_, _, ref mut sel_idx)) = state.ioprio_modal {
                    let count = crate::types::IO_PRIORITY_PRESETS.len();
                    *sel_idx = if *sel_idx == 0 {
                        count - 1
                    } else {
                        *sel_idx - 1
                    };
                }
            }
            ModalHitKind::Viewer => {
                if let Some((_, _, _, ref mut scroll)) = state.viewing_container_logs {
                    *scroll = scroll.saturating_sub(3);
                }
            }
            ModalHitKind::Affinity => {}
        },
        MouseEventKind::Down(MouseButton::Left) => {
            if !inside {
                match modal.kind {
                    ModalHitKind::Palette => {
                        state.show_command_palette = false;
                        state.palette_query.clear();
                        state.palette_selected_idx = 0;
                    }
                    ModalHitKind::Help => {
                        state.show_help_overlay = false;
                    }
                    ModalHitKind::Alerts => {
                        state.show_alerts_modal = false;
                    }
                    ModalHitKind::Settings => {
                        state.show_settings_modal = false;
                        persist_settings(state);
                    }
                    ModalHitKind::Signal => {
                        state.signal_modal = None;
                        state.batch_signal_pids.clear();
                    }
                    ModalHitKind::Ioprio => {
                        state.ioprio_modal = None;
                    }
                    ModalHitKind::Affinity => {
                        state.affinity_modal = None;
                    }
                    ModalHitKind::Viewer => {
                        state.service_status_modal = None;
                        state.viewing_log = None;
                        state.viewing_container_logs = None;
                    }
                }
                return true;
            }

            let step = modal.row_step.max(1);
            match modal.kind {
                ModalHitKind::Palette => {
                    if mouse.row >= modal.list_start_row {
                        let rel = (mouse.row - modal.list_start_row) / step;
                        let idx = modal.scroll_offset + rel as usize;
                        if idx < modal.item_count {
                            if state.palette_selected_idx == idx
                                || is_double_click(state, mouse.column, mouse.row)
                            {
                                let translator = crate::language::Translator::new(state.language);
                                let items = crate::palette::filter_palette_items(
                                    crate::palette::build_palette_items(state, &translator),
                                    &state.palette_query,
                                );
                                state.show_command_palette = false;
                                state.palette_query.clear();
                                state.palette_selected_idx = 0;
                                if let Some(item) = items.get(idx) {
                                    crate::palette::execute_palette_action(
                                        state,
                                        item.action.clone(),
                                    );
                                }
                            } else {
                                state.palette_selected_idx = idx;
                            }
                        }
                    }
                }
                ModalHitKind::Settings => {
                    #[allow(clippy::manual_is_multiple_of)]
                    if mouse.row >= modal.list_start_row
                        && (mouse.row - modal.list_start_row) % step == 0
                    {
                        let idx = ((mouse.row - modal.list_start_row) / step) as usize;
                        if idx < 8 {
                            if state.settings_selected_idx == idx {
                                modify_setting(state, 1);
                            } else {
                                state.settings_selected_idx = idx;
                            }
                            persist_settings(state);
                        }
                    }
                }
                ModalHitKind::Signal => {
                    if mouse.row >= modal.list_start_row {
                        let idx = ((mouse.row - modal.list_start_row) / step) as usize;
                        if idx < crate::types::POSIX_SIGNALS.len() {
                            let apply = if let Some((_, _, cur)) = state.signal_modal {
                                cur == idx
                            } else {
                                false
                            };
                            if apply {
                                if let Some((pid, _, _)) = state.signal_modal.take() {
                                    let sig_num = crate::types::POSIX_SIGNALS[idx].num;
                                    let batch = std::mem::take(&mut state.batch_signal_pids);
                                    if batch.is_empty() {
                                        if let Err(err) = crate::sys::ffi::send_signal(pid, sig_num)
                                        {
                                            state.service_status_modal =
                                                Some(("Signal Failed".to_string(), err));
                                        }
                                    } else {
                                        let mut errs = Vec::new();
                                        for target_pid in batch {
                                            if let Err(err) =
                                                crate::sys::ffi::send_signal(target_pid, sig_num)
                                            {
                                                errs.push(format!("PID {}: {}", target_pid, err));
                                            }
                                        }
                                        state.selected_pids.clear();
                                        if !errs.is_empty() {
                                            state.service_status_modal = Some((
                                                "Batch Signal Errors".to_string(),
                                                errs.join("\n"),
                                            ));
                                        }
                                    }
                                }
                            } else if let Some((_, _, ref mut sel_idx)) = state.signal_modal {
                                *sel_idx = idx;
                            }
                        }
                    }
                }
                ModalHitKind::Ioprio => {
                    if mouse.row >= modal.list_start_row {
                        let idx = ((mouse.row - modal.list_start_row) / step) as usize;
                        if idx < crate::types::IO_PRIORITY_PRESETS.len() {
                            let apply = if let Some((_, _, cur)) = state.ioprio_modal {
                                cur == idx
                            } else {
                                false
                            };
                            if apply {
                                if let Some((pid, _, _)) = state.ioprio_modal.take() {
                                    let preset = &crate::types::IO_PRIORITY_PRESETS[idx];
                                    if let Err(err) = crate::sys::ffi::set_io_priority(
                                        pid,
                                        preset.class,
                                        preset.level,
                                    ) {
                                        state.service_status_modal =
                                            Some(("I/O Priority Failed".to_string(), err));
                                    }
                                }
                            } else if let Some((_, _, ref mut sel_idx)) = state.ioprio_modal {
                                *sel_idx = idx;
                            }
                        }
                    }
                }
                ModalHitKind::Affinity => {
                    if mouse.row >= modal.list_start_row && mouse.column >= modal.x + 2 {
                        let r = (mouse.row - modal.list_start_row) as usize;
                        let c = ((mouse.column - (modal.x + 2)) / 7) as usize;
                        if c < 8 {
                            let idx = r * 8 + c;
                            if let Some((_, _, ref mut mask, ref mut cursor)) = state.affinity_modal
                            {
                                if let Some(slot) = mask.get_mut(idx) {
                                    *slot = !*slot;
                                    *cursor = idx;
                                }
                            }
                        }
                    }
                }
                ModalHitKind::Help | ModalHitKind::Alerts | ModalHitKind::Viewer => {}
            }
        }
    }
    true
}

fn column_at_x(bounds: &[(u16, u16)], x: u16) -> Option<usize> {
    for (idx, &(start, end)) in bounds.iter().enumerate() {
        if x >= start && x < end {
            return Some(idx);
        }
    }
    None
}

fn apply_header_sort(state: &mut AppState, tab: usize, table_id: u8, col: usize) {
    match (tab, table_id) {
        (1, 0) => {
            let (new_sort, default_asc) = match col {
                0 => (ProcessSortBy::Pid, true),
                1 => (ProcessSortBy::Name, true),
                2 => (ProcessSortBy::Cgroup, true),
                3 => (ProcessSortBy::User, true),
                4 => (ProcessSortBy::Nice, true),
                5 => (ProcessSortBy::Cpu, false),
                6 => (ProcessSortBy::Memory, false),
                7 => (ProcessSortBy::DiskRead, false),
                8 => (ProcessSortBy::DiskWrite, false),
                _ => return,
            };
            if state.sort_by == new_sort {
                state.sort_ascending = !state.sort_ascending;
            } else {
                state.sort_by = new_sort;
                state.sort_ascending = default_asc;
            }
            let sort_by = state.sort_by.clone();
            let asc = state.sort_ascending;
            let total_mem = state.dynamic_data.global_usage.mem_total.max(1);
            if state.process_tree_mode {
                crate::monitors::system_monitor::build_process_tree(
                    &mut state.dynamic_data.processes,
                    &sort_by,
                    asc,
                    total_mem,
                );
            } else {
                crate::monitors::system_monitor::sort_processes(
                    &mut state.dynamic_data.processes,
                    &sort_by,
                    asc,
                    total_mem,
                );
            }
        }
        (4, 0) => {
            state.disk_sort.toggle(col as u8, col <= 2);
        }
        (5, 0) => {
            state.net_sort.toggle(col as u8, col <= 1);
        }
        (5, 1) => {
            state.socket_sort.toggle(col as u8, col <= 3);
        }
        (8, 0) => {
            state.service_sort.toggle(col as u8, true);
            let sort = state.service_sort;
            state.services.sort_by(|a, b| {
                let cmp = match sort.column {
                    1 => a
                        .status
                        .to_ascii_lowercase()
                        .cmp(&b.status.to_ascii_lowercase()),
                    2 => a.enabled.cmp(&b.enabled),
                    _ => a
                        .name
                        .to_ascii_lowercase()
                        .cmp(&b.name.to_ascii_lowercase()),
                };
                if sort.ascending {
                    cmp
                } else {
                    cmp.reverse()
                }
            });
        }
        (9, 0) => {
            state.log_sort.toggle(col as u8, col != 0);
            let sort = state.log_sort;
            state.logs.sort_by(|a, b| {
                let cmp = match sort.column {
                    1 => a.level.cmp(&b.level),
                    2 => a
                        .service
                        .to_ascii_lowercase()
                        .cmp(&b.service.to_ascii_lowercase()),
                    3 => a
                        .message
                        .to_ascii_lowercase()
                        .cmp(&b.message.to_ascii_lowercase()),
                    _ => a.timestamp.cmp(&b.timestamp),
                };
                if sort.ascending {
                    cmp
                } else {
                    cmp.reverse()
                }
            });
        }
        (10, 0) => {
            state.config_sort.toggle(col as u8, true);
            let sort = state.config_sort;
            let items = if state.config_subtab == 1 {
                &mut state.sysctl_items
            } else {
                &mut state.config_items
            };
            items.sort_by(|a, b| {
                let cmp = match sort.column {
                    1 => a
                        .value
                        .to_ascii_lowercase()
                        .cmp(&b.value.to_ascii_lowercase()),
                    2 => a
                        .description
                        .to_ascii_lowercase()
                        .cmp(&b.description.to_ascii_lowercase()),
                    _ => a.key.to_ascii_lowercase().cmp(&b.key.to_ascii_lowercase()),
                };
                if sort.ascending {
                    cmp
                } else {
                    cmp.reverse()
                }
            });
        }
        (11, 0) => {
            state.container_sort.toggle(col as u8, col <= 3);
            let sort = state.container_sort;
            state.dynamic_data.containers.sort_by(|a, b| {
                let cmp = match sort.column {
                    0 => a.id.cmp(&b.id),
                    2 => a
                        .image
                        .to_ascii_lowercase()
                        .cmp(&b.image.to_ascii_lowercase()),
                    3 => a
                        .status
                        .to_ascii_lowercase()
                        .cmp(&b.status.to_ascii_lowercase()),
                    4 => a.cpu.cmp(&b.cpu),
                    5 => a.mem.cmp(&b.mem),
                    6 => a.net_down.cmp(&b.net_down),
                    7 => a.net_up.cmp(&b.net_up),
                    8 => a.disk_r.cmp(&b.disk_r),
                    9 => a.disk_w.cmp(&b.disk_w),
                    10 => a.ports.cmp(&b.ports),
                    _ => a
                        .name
                        .to_ascii_lowercase()
                        .cmp(&b.name.to_ascii_lowercase()),
                };
                if sort.ascending {
                    cmp
                } else {
                    cmp.reverse()
                }
            });
        }
        (12, 0) => {
            state.sensor_sort.toggle(col as u8, col <= 1);
        }
        (13, 0) => {
            state.cgroups_sort.toggle(col as u8, col == 0);
        }
        _ => {}
    }
}

fn handle_table_click(state: &mut AppState, mouse: MouseEvent, table: &TableHitArea) -> bool {
    if mouse.column < table.left || mouse.column >= table.right {
        return false;
    }
    if mouse.row == table.header_row {
        if let Some(col) = column_at_x(&table.col_bounds, mouse.column) {
            apply_header_sort(state, table.tab, table.table_id, col);
            return true;
        }
        return false;
    }
    if mouse.row >= table.data_start_row && mouse.row < table.data_end_row {
        let idx = table.row_offset + (mouse.row - table.data_start_row) as usize;
        if idx >= table.data_len {
            return false;
        }
        let dbl = is_double_click(state, mouse.column, mouse.row);
        match (table.tab, table.table_id) {
            (1, 0) => {
                state.process_table_state.select(Some(idx));
                if dbl {
                    if let Some(p) = state.dynamic_data.processes.get(idx) {
                        if let Ok(pid_num) = p.pid.parse::<u32>() {
                            state.selected_pid = Some(crate::types::Pid::from(pid_num));
                            state.process_detail_subtab = 0;
                            state.process_detail_scroll = 0;
                        }
                    }
                }
            }
            (8, 0) => {
                if state.services_subtab == 0 {
                    state.services_table_state.select(Some(idx));
                    if dbl {
                        if let Some(service) = state.services.get(idx) {
                            let sys_mgr = system_service::SystemManager::with_user_scope(
                                state.user_services_mode,
                            );
                            let status = sys_mgr.get_service_status(&service.name);
                            state.service_status_modal = Some((service.name.clone(), status));
                        }
                    }
                } else if state.services_subtab == 1 {
                    state.timers_table_state.select(Some(idx));
                } else {
                    state.boot_blame_table_state.select(Some(idx));
                }
            }
            (9, 0) => {
                state.logs_table_state.select(Some(idx));
                if dbl {
                    if let Some(log) = state.logs.get(idx).cloned() {
                        state.viewing_log = Some(log);
                    }
                }
            }
            (10, 0) => {
                if state.config_subtab == 1 {
                    state.sysctl_table_state.select(Some(idx));
                    if dbl && state.has_sudo {
                        if let Some(item) = state.sysctl_items.get(idx) {
                            state.editing_config = Some(idx);
                            state.edit_buffer = item.value.clone();
                        }
                    }
                } else {
                    state.config_table_state.select(Some(idx));
                    if dbl && state.has_sudo {
                        if let Some(item) = state.config_items.get(idx) {
                            state.editing_config = Some(idx);
                            state.edit_buffer = item.value.clone();
                        }
                    }
                }
            }
            (11, 0) => {
                state.container_table_state.select(Some(idx));
            }
            _ => return false,
        }
        return true;
    }
    false
}

pub(crate) fn handle_mouse_event(
    mouse: MouseEvent,
    app_state: &Arc<Mutex<AppState>>,
    _config: &AppConfig,
) -> io::Result<()> {
    let mut state = app_state.lock_safe();

    if let Some(modal) = state.ui_hit_map.modal.clone() {
        if handle_modal_mouse(&mut state, mouse, &modal) {
            return Ok(());
        }
    } else if state.show_settings_modal {
        let fallback = ModalHitArea {
            kind: ModalHitKind::Settings,
            x: 6,
            y: 2,
            width: 68,
            height: 22,
            list_start_row: 5,
            row_step: 2,
            item_count: 8,
            scroll_offset: 0,
        };
        if handle_modal_mouse(&mut state, mouse, &fallback) {
            return Ok(());
        }
    }

    match mouse.kind {
        MouseEventKind::Down(MouseButton::Left) => {
            let (term_width, _) = crate::term::terminal::size().unwrap_or((80, 24));
            let tab_max_row = if state.ui_hit_map.compact { 0 } else { 2 };

            if mouse.row <= tab_max_row {
                let translator = crate::language::Translator::new(state.language);
                if let Some(tab_idx) = crate::ui::get_tab_at_column(mouse.column, &translator) {
                    state.active_tab = tab_idx;
                    state.selected_pid = None;
                    state.network_socket_scroll = 0;
                    state.cpu_cores_scroll = 0;
                    state.pending_container_action = None;
                    state.viewing_container_logs = None;
                    return Ok(());
                } else if mouse.column >= term_width.saturating_sub(30) {
                    state.show_settings_modal = true;
                    return Ok(());
                }
            }

            let tables = state.ui_hit_map.tables.clone();
            for table in &tables {
                if handle_table_click(&mut state, mouse, table) {
                    return Ok(());
                }
            }
        }
        MouseEventKind::ScrollDown => match state.active_tab {
            1 => {
                if state.selected_pid.is_some() {
                    state.process_detail_scroll = state.process_detail_scroll.saturating_add(3);
                } else {
                    handle_process_navigation(&mut state, true);
                }
            }
            2 => {
                state.cpu_cores_scroll = state.cpu_cores_scroll.saturating_add(1);
            }
            5 => {
                let max_s = crate::monitors::network_sockets::filter_sockets(
                    &state.dynamic_data.sockets,
                    &state.socket_filter,
                )
                .len()
                .saturating_sub(1);
                state.network_socket_scroll = (state.network_socket_scroll + 1).min(max_s);
            }
            8 => match state.services_subtab {
                0 => {
                    let cur = state.services_table_state.selected().unwrap_or(0);
                    if cur + 1 < state.services.len() {
                        state.services_table_state.select(Some(cur + 1));
                    }
                }
                1 => {
                    let cur = state.timers_table_state.selected().unwrap_or(0);
                    if cur + 1 < state.timers.len() {
                        state.timers_table_state.select(Some(cur + 1));
                    }
                }
                _ => {
                    let cur = state.boot_blame_table_state.selected().unwrap_or(0);
                    if cur + 1 < state.boot_blame.len() {
                        state.boot_blame_table_state.select(Some(cur + 1));
                    }
                }
            },
            9 => {
                let cur = state.logs_table_state.selected().unwrap_or(0);
                if cur + 1 < state.logs.len() {
                    state.logs_table_state.select(Some(cur + 1));
                }
            }
            10 => {
                if state.config_subtab == 1 {
                    let cur = state.sysctl_table_state.selected().unwrap_or(0);
                    if cur + 1 < state.sysctl_items.len() {
                        state.sysctl_table_state.select(Some(cur + 1));
                    }
                } else {
                    let cur = state.config_table_state.selected().unwrap_or(0);
                    if cur + 1 < state.config_items.len() {
                        state.config_table_state.select(Some(cur + 1));
                    }
                }
            }
            11 => {
                let cur = state.container_table_state.selected().unwrap_or(0);
                if cur + 1 < state.dynamic_data.containers.len() {
                    state.container_table_state.select(Some(cur + 1));
                }
            }
            _ => {}
        },
        MouseEventKind::ScrollUp => match state.active_tab {
            1 => {
                if state.selected_pid.is_some() {
                    state.process_detail_scroll = state.process_detail_scroll.saturating_sub(3);
                } else {
                    handle_process_navigation(&mut state, false);
                }
            }
            2 => {
                state.cpu_cores_scroll = state.cpu_cores_scroll.saturating_sub(1);
            }
            5 => {
                state.network_socket_scroll = state.network_socket_scroll.saturating_sub(1);
            }
            8 => match state.services_subtab {
                0 => {
                    let cur = state.services_table_state.selected().unwrap_or(0);
                    state
                        .services_table_state
                        .select(Some(cur.saturating_sub(1)));
                }
                1 => {
                    let cur = state.timers_table_state.selected().unwrap_or(0);
                    state.timers_table_state.select(Some(cur.saturating_sub(1)));
                }
                _ => {
                    let cur = state.boot_blame_table_state.selected().unwrap_or(0);
                    state
                        .boot_blame_table_state
                        .select(Some(cur.saturating_sub(1)));
                }
            },
            9 => {
                let cur = state.logs_table_state.selected().unwrap_or(0);
                state.logs_table_state.select(Some(cur.saturating_sub(1)));
            }
            10 => {
                if state.config_subtab == 1 {
                    let cur = state.sysctl_table_state.selected().unwrap_or(0);
                    state.sysctl_table_state.select(Some(cur.saturating_sub(1)));
                } else {
                    let cur = state.config_table_state.selected().unwrap_or(0);
                    state.config_table_state.select(Some(cur.saturating_sub(1)));
                }
            }
            11 => {
                let cur = state.container_table_state.selected().unwrap_or(0);
                state
                    .container_table_state
                    .select(Some(cur.saturating_sub(1)));
            }
            _ => {}
        },
    }

    Ok(())
}
