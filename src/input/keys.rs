use super::*;
use crate::utils::LockExt;

pub(crate) fn handle_key_event(
    key: crate::term::event::KeyEvent,
    app_state: &Arc<Mutex<AppState>>,
    data_collector: &SharedDataCollector,
    _config: &AppConfig,
) -> io::Result<bool> {
    let mut state = app_state.lock_safe();

    if handle_settings_modal_key(&mut state, key) {
        return Ok(false);
    }

    if handle_edit_key(&mut state, key) {
        return Ok(false);
    }

    if handle_signal_modal_key(&mut state, key) {
        return Ok(false);
    }

    if handle_affinity_modal_key(&mut state, key) {
        return Ok(false);
    }

    if handle_ioprio_modal_key(&mut state, key) {
        return Ok(false);
    }

    match key.code {
        KeyCode::Char('y') | KeyCode::Char('Y') if state.pending_grub_update_confirmation => {
            let sys_mgr = system_service::SystemManager::new();
            let boot_changes: Vec<(String, String)> = state
                .config_items
                .iter()
                .filter(|item| item.value != item.original_value)
                .map(|item| (item.key.clone(), item.value.clone()))
                .collect();
            let sysctl_changes: Vec<(String, String)> = state
                .sysctl_items
                .iter()
                .filter(|item| item.value != item.original_value)
                .map(|item| (item.key.clone(), item.value.clone()))
                .collect();

            let mut combined_log = String::new();
            let mut apply_err: Option<String> = None;

            if !boot_changes.is_empty() {
                match sys_mgr.apply_config_changes(&boot_changes) {
                    Ok(msg) => {
                        for item in &mut state.config_items {
                            item.original_value = item.value.clone();
                        }
                        combined_log.push_str(&msg);
                    }
                    Err(e) => apply_err = Some(e),
                }
            }

            if apply_err.is_none() && !sysctl_changes.is_empty() {
                match sys_mgr.apply_sysctl_changes(&sysctl_changes) {
                    Ok(msg) => {
                        for item in &mut state.sysctl_items {
                            item.original_value = item.value.clone();
                        }
                        combined_log.push_str(&msg);
                    }
                    Err(e) => apply_err = Some(e),
                }
            }

            match apply_err {
                Some(e) => state.service_status_modal = Some(("Error".to_string(), e)),
                None => state.service_status_modal = Some(("Success".to_string(), combined_log)),
            }
            state.pending_grub_update_confirmation = false;
        }

        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc
            if state.pending_grub_update_confirmation =>
        {
            state.pending_grub_update_confirmation = false;
        }

        _ if state.pending_grub_update_confirmation => {
            return Ok(false);
        }

        KeyCode::Esc | KeyCode::Enter if state.viewing_log.is_some() => {
            state.viewing_log = None;
        }

        _ if state.viewing_log.is_some() => {
            return Ok(false);
        }

        KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => {
            if state.show_settings_modal {
                state.show_settings_modal = false;
                persist_settings(&state);
                return Ok(false);
            }
            if state.signal_modal.is_some() {
                state.signal_modal = None;
                return Ok(false);
            }
            if state.pending_kill_pid.is_some() {
                state.pending_kill_pid = None;
                return Ok(false);
            }
            if state.pending_config_confirmation.is_some() {
                state.pending_config_confirmation = None;
                return Ok(false);
            }
            if state.service_status_modal.is_some() {
                state.service_status_modal = None;
                return Ok(false);
            }
            if state.editing_filter {
                state.editing_filter = false;
                state.edit_buffer.clear();
                return Ok(false);
            }
            if state.editing_service.is_some() || state.editing_config.is_some() {
                state.editing_service = None;
                state.editing_config = None;
                state.edit_buffer.clear();
                return Ok(false);
            }
            if state.pending_container_action.is_some() {
                state.pending_container_action = None;
                return Ok(false);
            }
            if state.viewing_container_logs.is_some() {
                state.viewing_container_logs = None;
                return Ok(false);
            }
            if state.active_tab == 1 && state.selected_pid.is_some() {
                state.selected_pid = None;
                state.process_detail_subtab = 0;
                state.process_detail_scroll = 0;
                return Ok(false);
            }
            if state.active_tab == 1 && !state.filter_text.is_empty() {
                state.filter_text.clear();
                state.process_table_state.select(Some(0));
                return Ok(false);
            }
            if state.active_tab == 5 && !state.socket_filter.is_empty() {
                state.socket_filter.clear();
                state.network_socket_scroll = 0;
                return Ok(false);
            }
            return Ok(true);
        }

        KeyCode::Up if state.viewing_container_logs.is_some() => {
            if let Some((_, _, _, ref mut scroll)) = state.viewing_container_logs {
                *scroll = scroll.saturating_sub(1);
            }
        }
        KeyCode::Down if state.viewing_container_logs.is_some() => {
            if let Some((_, _, ref logs, ref mut scroll)) = state.viewing_container_logs {
                let max_scroll = logs.len().saturating_sub(1);
                *scroll = (*scroll + 1).min(max_scroll);
            }
        }
        KeyCode::PageUp if state.viewing_container_logs.is_some() => {
            if let Some((_, _, _, ref mut scroll)) = state.viewing_container_logs {
                *scroll = scroll.saturating_sub(15);
            }
        }
        KeyCode::PageDown if state.viewing_container_logs.is_some() => {
            if let Some((_, _, ref logs, ref mut scroll)) = state.viewing_container_logs {
                let max_scroll = logs.len().saturating_sub(1);
                *scroll = (*scroll + 15).min(max_scroll);
            }
        }
        KeyCode::Home if state.viewing_container_logs.is_some() => {
            if let Some((_, _, _, ref mut scroll)) = state.viewing_container_logs {
                *scroll = 0;
            }
        }
        KeyCode::End if state.viewing_container_logs.is_some() => {
            if let Some((_, _, ref logs, ref mut scroll)) = state.viewing_container_logs {
                *scroll = logs.len().saturating_sub(1);
            }
        }

        KeyCode::Enter | KeyCode::Char('l')
            if state.active_tab == 11
                && state.pending_container_action.is_none()
                && state.viewing_container_logs.is_none() =>
        {
            if let Some(idx) = state.container_table_state.selected() {
                if let Some(container) = state.dynamic_data.containers.get(idx) {
                    let container_id = container.id.clone();
                    let container_name = container.name.clone();

                    let app_state_clone = app_state.clone();
                    let data_collector_clone = data_collector.clone();

                    state.viewing_container_logs = Some((
                        container_name.clone(),
                        container_id.clone(),
                        vec!["Fetching container logs...".to_string()],
                        0,
                    ));

                    thread::spawn(move || {
                        let logs_res = {
                            let dc = data_collector_clone.lock_safe();
                            dc.get_container_logs(&container_id)
                        };
                        let mut st = app_state_clone.lock_safe();
                        if let Some((_, ref id, ref mut logs, _)) = st.viewing_container_logs {
                            if *id == container_id {
                                match logs_res {
                                    Ok(l) => {
                                        if l.is_empty() {
                                            *logs =
                                                vec!["(No log entries found for container)"
                                                    .to_string()];
                                        } else {
                                            *logs = l;
                                        }
                                    }
                                    Err(e) => {
                                        *logs = vec![format!("Failed to retrieve logs: {}", e)];
                                    }
                                }
                            }
                        }
                    });
                }
            }
        }

        KeyCode::Char('l') if state.active_tab == 8 && state.service_status_modal.is_none() => {
            if let Some(idx) = state.services_table_state.selected() {
                if let Some(service) = state.services.get(idx) {
                    let sys_mgr =
                        system_service::SystemManager::with_user_scope(state.user_services_mode);
                    let status = sys_mgr.get_service_status(&service.name);
                    state.service_status_modal = Some((service.name.clone(), status));
                }
            }
        }

        KeyCode::Char('g') if state.active_tab == 8 && state.service_status_modal.is_none() => {
            if let Some(idx) = state.services_table_state.selected() {
                if let Some(service) = state.services.get(idx) {
                    let sys_mgr =
                        system_service::SystemManager::with_user_scope(state.user_services_mode);
                    let logs = sys_mgr.get_service_logs(&service.name);
                    state.service_status_modal = Some((format!("Logs: {}", service.name), logs));
                }
            }
        }

        KeyCode::Char('v')
            if state.active_tab == 8
                && state.services_subtab == 0
                && state.service_status_modal.is_none() =>
        {
            if let Some(idx) = state.services_table_state.selected() {
                if let Some(service) = state.services.get(idx) {
                    let sys_mgr =
                        system_service::SystemManager::with_user_scope(state.user_services_mode);
                    let unit_text = sys_mgr.get_service_unit_file(&service.name);
                    state.service_status_modal =
                        Some((format!("Unit: {}.service", service.name), unit_text));
                }
            }
        }

        KeyCode::Char('u')
            if state.active_tab == 8
                && state.pending_service_action.is_none()
                && state.service_status_modal.is_none() =>
        {
            state.user_services_mode = !state.user_services_mode;
            state.services_loaded = false;
            state.timers_loaded = false;
        }

        KeyCode::Char('/') if state.active_tab == 9 && !state.editing_filter => {
            state.editing_filter = true;
            state.edit_buffer = state.log_filter.clone();
        }

        KeyCode::Char('/') if state.active_tab == 1 && !state.editing_filter => {
            state.editing_filter = true;
            state.edit_buffer = state.filter_text.clone();
        }

        KeyCode::Char('/') if state.active_tab == 5 && !state.editing_filter => {
            state.editing_filter = true;
            state.edit_buffer = state.socket_filter.clone();
        }

        KeyCode::Char('>') | KeyCode::Right if state.active_tab == 9 && !state.editing_filter => {
            if !state.boots.is_empty() && state.current_boot_idx > 0 {
                state.current_boot_idx -= 1;
                let sys_mgr = system_service::SystemManager::new();
                let boot_id = state
                    .boots
                    .get(state.current_boot_idx)
                    .map(|b| b.id.as_str());
                let filter = if state.log_filter.is_empty() {
                    None
                } else {
                    Some(state.log_filter.as_str())
                };
                state.logs = sys_mgr.get_logs(1000, filter, boot_id);
                state.logs_table_state.select(Some(0));
            }
        }

        KeyCode::Char('<') | KeyCode::Left if state.active_tab == 9 && !state.editing_filter => {
            if !state.boots.is_empty() && state.current_boot_idx < state.boots.len() - 1 {
                state.current_boot_idx += 1;
                let sys_mgr = system_service::SystemManager::new();
                let boot_id = state
                    .boots
                    .get(state.current_boot_idx)
                    .map(|b| b.id.as_str());
                let filter = if state.log_filter.is_empty() {
                    None
                } else {
                    Some(state.log_filter.as_str())
                };
                state.logs = sys_mgr.get_logs(1000, filter, boot_id);
                state.logs_table_state.select(Some(0));
            }
        }

        KeyCode::Char('>')
            if !state.replay_frames.is_empty()
                && state.active_tab != 9
                && !state.editing_filter =>
        {
            if state.replay_idx + 1 < state.replay_frames.len() {
                state.replay_idx += 1;
                let frames = state.replay_frames.clone();
                let idx = state.replay_idx;
                snapshot::apply_replay_frame(&mut state, &frames, idx);
            }
        }

        KeyCode::Char('<')
            if !state.replay_frames.is_empty()
                && state.active_tab != 9
                && !state.editing_filter =>
        {
            if state.replay_idx > 0 {
                state.replay_idx -= 1;
                let frames = state.replay_frames.clone();
                let idx = state.replay_idx;
                snapshot::apply_replay_frame(&mut state, &frames, idx);
            }
        }

        KeyCode::Char('E')
            if !state.editing_filter
                && state.editing_config.is_none()
                && state.editing_service.is_none() =>
        {
            let ts = crate::utils::format_timestamp(
                crate::utils::current_timestamp() as i64,
                "%Y%m%d_%H%M%S",
            );
            let filename = format!("puls_snapshot_{}.json", ts);
            let json = snapshot::render_snapshot_json(&state.system_info, &state.dynamic_data);
            match std::fs::write(&filename, json) {
                Ok(_) => {
                    state.service_status_modal = Some((
                        "Snapshot Export".to_string(),
                        format!("Saved telemetry snapshot to:\n\n  {}", filename),
                    ));
                }
                Err(e) => {
                    state.service_status_modal = Some((
                        "Snapshot Export Error".to_string(),
                        format!("Failed to write {}: {}", filename, e),
                    ));
                }
            }
        }

        KeyCode::Char('p') | KeyCode::Char('P')
            if state.active_tab != 11 && state.replay_frames.is_empty() =>
        {
            state.paused = !state.paused;
        }

        KeyCode::Tab if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_subtab = (state.process_detail_subtab + 1) % 4;
            state.process_detail_scroll = 0;
        }
        KeyCode::BackTab if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_subtab = (state.process_detail_subtab + 3) % 4;
            state.process_detail_scroll = 0;
        }
        KeyCode::Right if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_subtab = (state.process_detail_subtab + 1) % 4;
            state.process_detail_scroll = 0;
        }
        KeyCode::Left if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_subtab = (state.process_detail_subtab + 3) % 4;
            state.process_detail_scroll = 0;
        }
        KeyCode::Char('1') if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_subtab = 0;
            state.process_detail_scroll = 0;
        }
        KeyCode::Char('2') if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_subtab = 1;
            state.process_detail_scroll = 0;
        }
        KeyCode::Char('3') if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_subtab = 2;
            state.process_detail_scroll = 0;
        }
        KeyCode::Char('4') if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_subtab = 3;
            state.process_detail_scroll = 0;
        }
        KeyCode::Down if state.active_tab == 1 && state.selected_pid.is_some() => {
            let max_items = state
                .dynamic_data
                .detailed_process
                .as_ref()
                .map_or(0, |proc| match state.process_detail_subtab {
                    1 => proc.fds.len(),
                    2 => proc.thread_list.len(),
                    3 => proc.environ.len(),
                    _ => 0,
                });
            if max_items > 0 {
                let max_scroll = max_items.saturating_sub(1);
                state.process_detail_scroll = (state.process_detail_scroll + 1).min(max_scroll);
            }
        }
        KeyCode::Up if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_scroll = state.process_detail_scroll.saturating_sub(1);
        }
        KeyCode::PageDown if state.active_tab == 1 && state.selected_pid.is_some() => {
            let max_items = state
                .dynamic_data
                .detailed_process
                .as_ref()
                .map_or(0, |proc| match state.process_detail_subtab {
                    1 => proc.fds.len(),
                    2 => proc.thread_list.len(),
                    3 => proc.environ.len(),
                    _ => 0,
                });
            if max_items > 0 {
                let max_scroll = max_items.saturating_sub(1);
                state.process_detail_scroll = (state.process_detail_scroll + 15).min(max_scroll);
            }
        }
        KeyCode::PageUp if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_scroll = state.process_detail_scroll.saturating_sub(15);
        }
        KeyCode::Home if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_scroll = 0;
        }
        KeyCode::End if state.active_tab == 1 && state.selected_pid.is_some() => {
            let max_items = state
                .dynamic_data
                .detailed_process
                .as_ref()
                .map_or(0, |proc| match state.process_detail_subtab {
                    1 => proc.fds.len(),
                    2 => proc.thread_list.len(),
                    3 => proc.environ.len(),
                    _ => 0,
                });
            state.process_detail_scroll = max_items.saturating_sub(1);
        }

        KeyCode::Down if state.active_tab == 5 => {
            let total = crate::monitors::network_sockets::filter_sockets(
                &state.dynamic_data.sockets,
                &state.socket_filter,
            )
            .len();
            if total > 0 {
                state.network_socket_scroll =
                    (state.network_socket_scroll + 1).min(total.saturating_sub(1));
            }
        }
        KeyCode::Up if state.active_tab == 5 => {
            state.network_socket_scroll = state.network_socket_scroll.saturating_sub(1);
        }
        KeyCode::PageDown if state.active_tab == 5 => {
            let total = crate::monitors::network_sockets::filter_sockets(
                &state.dynamic_data.sockets,
                &state.socket_filter,
            )
            .len();
            if total > 0 {
                state.network_socket_scroll =
                    (state.network_socket_scroll + 15).min(total.saturating_sub(1));
            }
        }
        KeyCode::PageUp if state.active_tab == 5 => {
            state.network_socket_scroll = state.network_socket_scroll.saturating_sub(15);
        }
        KeyCode::Home if state.active_tab == 5 => {
            state.network_socket_scroll = 0;
        }
        KeyCode::End if state.active_tab == 5 => {
            let total = crate::monitors::network_sockets::filter_sockets(
                &state.dynamic_data.sockets,
                &state.socket_filter,
            )
            .len();
            state.network_socket_scroll = total.saturating_sub(1);
        }
        KeyCode::Enter if state.active_tab == 5 => {
            let filtered = crate::monitors::network_sockets::filter_sockets(
                &state.dynamic_data.sockets,
                &state.socket_filter,
            );
            if let Some(sock) = filtered.get(state.network_socket_scroll) {
                if let Some(pid) = sock.pid {
                    state.active_tab = 1;
                    state.selected_pid = Some(crate::types::Pid::from(pid));
                    state.process_detail_subtab = 0;
                    state.process_detail_scroll = 0;
                }
            }
        }

        KeyCode::Tab => {
            state.active_tab = (state.active_tab + 1) % 13;
            state.selected_pid = None;
            state.network_socket_scroll = 0;
            state.cpu_cores_scroll = 0;
            state.pending_container_action = None;
            state.viewing_container_logs = None;
        }
        KeyCode::BackTab => {
            state.active_tab = (state.active_tab + 12) % 13;
            state.selected_pid = None;
            state.network_socket_scroll = 0;
            state.cpu_cores_scroll = 0;
            state.pending_container_action = None;
            state.viewing_container_logs = None;
        }

        KeyCode::Char('1') if state.editing_config.is_none() && state.editing_service.is_none() => {
            state.active_tab = 0;
            state.selected_pid = None;
            state.network_socket_scroll = 0;
            state.cpu_cores_scroll = 0;
            state.pending_container_action = None;
            state.viewing_container_logs = None;
        }
        KeyCode::Char('2') if state.editing_config.is_none() && state.editing_service.is_none() => {
            state.active_tab = 1;
            state.selected_pid = None;
            state.network_socket_scroll = 0;
            state.cpu_cores_scroll = 0;
            state.pending_container_action = None;
            state.viewing_container_logs = None;
        }
        KeyCode::Char('3') if state.editing_config.is_none() && state.editing_service.is_none() => {
            state.active_tab = 2;
            state.selected_pid = None;
            state.network_socket_scroll = 0;
            state.cpu_cores_scroll = 0;
            state.pending_container_action = None;
            state.viewing_container_logs = None;
        }
        KeyCode::Char('4') if state.editing_config.is_none() && state.editing_service.is_none() => {
            state.active_tab = 3;
            state.selected_pid = None;
            state.network_socket_scroll = 0;
            state.cpu_cores_scroll = 0;
            state.pending_container_action = None;
            state.viewing_container_logs = None;
        }
        KeyCode::Char('5') if state.editing_config.is_none() && state.editing_service.is_none() => {
            state.active_tab = 4;
            state.selected_pid = None;
            state.network_socket_scroll = 0;
            state.cpu_cores_scroll = 0;
            state.pending_container_action = None;
            state.viewing_container_logs = None;
        }
        KeyCode::Char('6') if state.editing_config.is_none() && state.editing_service.is_none() => {
            state.active_tab = 5;
            state.selected_pid = None;
            state.network_socket_scroll = 0;
            state.cpu_cores_scroll = 0;
            state.pending_container_action = None;
            state.viewing_container_logs = None;
        }
        KeyCode::Char('7') if state.editing_config.is_none() && state.editing_service.is_none() => {
            state.active_tab = 6;
            state.selected_pid = None;
            state.network_socket_scroll = 0;
            state.cpu_cores_scroll = 0;
            state.pending_container_action = None;
            state.viewing_container_logs = None;
        }
        KeyCode::Char('8') if state.editing_config.is_none() && state.editing_service.is_none() => {
            state.active_tab = 7;
            state.selected_pid = None;
            state.network_socket_scroll = 0;
            state.cpu_cores_scroll = 0;
            state.pending_container_action = None;
            state.viewing_container_logs = None;
        }
        KeyCode::Char('9') if state.editing_config.is_none() && state.editing_service.is_none() => {
            state.active_tab = 8;
            state.selected_pid = None;
            state.network_socket_scroll = 0;
            state.cpu_cores_scroll = 0;
            state.pending_container_action = None;
            state.viewing_container_logs = None;
        }
        KeyCode::Char('0') if state.editing_config.is_none() && state.editing_service.is_none() => {
            state.active_tab = 9;
            state.selected_pid = None;
            state.network_socket_scroll = 0;
            state.cpu_cores_scroll = 0;
            state.pending_container_action = None;
            state.viewing_container_logs = None;
        }
        KeyCode::Char('-') if state.editing_config.is_none() && state.editing_service.is_none() => {
            state.active_tab = 10;
            state.selected_pid = None;
            state.network_socket_scroll = 0;
            state.cpu_cores_scroll = 0;
            state.pending_container_action = None;
            state.viewing_container_logs = None;
        }
        KeyCode::Char('=') if state.editing_config.is_none() && state.editing_service.is_none() => {
            state.active_tab = 11;
            state.selected_pid = None;
            state.network_socket_scroll = 0;
            state.cpu_cores_scroll = 0;
            state.pending_container_action = None;
            state.viewing_container_logs = None;
        }
        KeyCode::Char('+')
            if state.editing_config.is_none()
                && state.editing_service.is_none()
                && state.active_tab != 8 =>
        {
            state.active_tab = 12;
            state.selected_pid = None;
            state.network_socket_scroll = 0;
            state.cpu_cores_scroll = 0;
            state.pending_container_action = None;
            state.viewing_container_logs = None;
        }

        KeyCode::F(2) | KeyCode::Char('S') => {
            state.show_settings_modal = true;
            return Ok(false);
        }
        KeyCode::Char('s') if state.active_tab != 8 && state.active_tab != 11 => {
            state.show_settings_modal = true;
            return Ok(false);
        }

        KeyCode::Char('t') | KeyCode::Char('T') | KeyCode::F(5)
            if state.active_tab == 1 && state.selected_pid.is_none() =>
        {
            state.process_tree_mode = !state.process_tree_mode;
            let sort_by = state.sort_by.clone();
            let sort_asc = state.sort_ascending;
            if state.process_tree_mode {
                crate::monitors::system_monitor::build_process_tree(
                    &mut state.dynamic_data.processes,
                    &sort_by,
                    sort_asc,
                    1,
                );
            } else {
                crate::monitors::system_monitor::sort_processes(
                    &mut state.dynamic_data.processes,
                    &sort_by,
                    sort_asc,
                    1,
                );
            }
            persist_settings(&state);
        }
        KeyCode::Char('t') | KeyCode::Char('T') => {
            state.current_theme = (state.current_theme + 1) % crate::ui::colors::THEME_COUNT;
            persist_settings(&state);
        }
        KeyCode::Char('L') => {
            state.language = state.language.next();
            persist_settings(&state);
        }
        KeyCode::Char('l') if state.active_tab != 8 && state.active_tab != 11 => {
            state.language = state.language.next();
            persist_settings(&state);
        }

        KeyCode::Down if state.active_tab == 1 && state.selected_pid.is_none() => {
            handle_process_navigation(&mut state, true);
        }
        KeyCode::Up if state.active_tab == 1 && state.selected_pid.is_none() => {
            handle_process_navigation(&mut state, false);
        }

        KeyCode::Down if state.active_tab == 2 => {
            state.cpu_cores_scroll = state.cpu_cores_scroll.saturating_add(1);
        }
        KeyCode::Up if state.active_tab == 2 => {
            state.cpu_cores_scroll = state.cpu_cores_scroll.saturating_sub(1);
        }
        KeyCode::PageDown if state.active_tab == 2 => {
            state.cpu_cores_scroll = state.cpu_cores_scroll.saturating_add(6);
        }
        KeyCode::PageUp if state.active_tab == 2 => {
            state.cpu_cores_scroll = state.cpu_cores_scroll.saturating_sub(6);
        }
        KeyCode::Home if state.active_tab == 2 => {
            state.cpu_cores_scroll = 0;
        }
        KeyCode::End if state.active_tab == 2 => {
            state.cpu_cores_scroll = 999;
        }

        KeyCode::Char('k') | KeyCode::Char('K') | KeyCode::F(9)
            if state.active_tab == 1
                && state.selected_pid.is_none()
                && state.signal_modal.is_none() =>
        {
            if let Some(idx) = state.process_table_state.selected() {
                if idx < state.dynamic_data.processes.len() {
                    let proc_info = &state.dynamic_data.processes[idx];
                    if let Ok(pid_num) = proc_info.pid.parse::<u32>() {
                        let pid = crate::types::Pid::from(pid_num);
                        state.signal_modal = Some((pid, proc_info.name.clone(), 0));
                    }
                }
            }
        }

        KeyCode::Char('a')
            if state.active_tab == 1
                && state.selected_pid.is_none()
                && state.signal_modal.is_none() =>
        {
            if let Some(idx) = state.process_table_state.selected() {
                if let Some(proc_info) = state.dynamic_data.processes.get(idx) {
                    if let Ok(pid_num) = proc_info.pid.parse::<u32>() {
                        let pid = crate::types::Pid::from(pid_num);
                        let core_count = state.dynamic_data.cores.len().max(1);
                        let mut mask = vec![false; core_count];
                        if let Ok(cpus) = crate::sys::ffi::get_cpu_affinity(pid) {
                            for c in cpus {
                                if c < mask.len() {
                                    mask[c] = true;
                                }
                            }
                        } else {
                            mask.fill(true);
                        }
                        state.affinity_modal = Some((pid, proc_info.name.clone(), mask, 0));
                    }
                }
            }
        }

        KeyCode::Char('i')
            if state.active_tab == 1
                && state.selected_pid.is_none()
                && state.signal_modal.is_none() =>
        {
            if let Some(idx) = state.process_table_state.selected() {
                if let Some(proc_info) = state.dynamic_data.processes.get(idx) {
                    if let Ok(pid_num) = proc_info.pid.parse::<u32>() {
                        let pid = crate::types::Pid::from(pid_num);
                        state.ioprio_modal = Some((pid, proc_info.name.clone(), 3));
                    }
                }
            }
        }

        KeyCode::Char('[') | KeyCode::Char(']')
            if state.active_tab == 1
                && state.selected_pid.is_none()
                && state.signal_modal.is_none() =>
        {
            if let Some(idx) = state.process_table_state.selected() {
                if let Some(proc_info) = state.dynamic_data.processes.get(idx) {
                    if let Ok(pid_num) = proc_info.pid.parse::<u32>() {
                        let current_nice = proc_info.nice;
                        let delta = if key.code == KeyCode::Char('[') {
                            -1
                        } else {
                            1
                        };
                        let new_nice = (current_nice + delta).clamp(-20, 19);

                        match crate::sys::ffi::set_process_nice(
                            crate::types::Pid::from(pid_num),
                            new_nice,
                        ) {
                            Ok(()) => {
                                if let Some(proc_mut) = state.dynamic_data.processes.get_mut(idx) {
                                    proc_mut.nice = new_nice;
                                }
                            }
                            Err(err) => {
                                state.service_status_modal =
                                    Some(("Renice Failed".to_string(), err));
                            }
                        }
                    }
                }
            }
        }

        KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter
            if state.pending_kill_pid.is_some() =>
        {
            if let Some(pid) = state.pending_kill_pid.take() {
                if let Err(err) = crate::sys::ffi::send_signal(pid, 9) {
                    state.service_status_modal = Some(("Kill Failed".to_string(), err));
                }
                state.selected_pid = None;
            }
        }

        KeyCode::Char('n') | KeyCode::Char('N') if state.pending_kill_pid.is_some() => {
            state.pending_kill_pid = None;
        }

        KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter
            if state.pending_service_action.is_some() =>
        {
            if let Some((action, service_name)) = state.pending_service_action.take() {
                let sys_mgr =
                    system_service::SystemManager::with_user_scope(state.user_services_mode);
                let result = match action.as_str() {
                    "stop" => sys_mgr.stop_service(&service_name),
                    _ => Ok(()),
                };

                match result {
                    Ok(_) => {
                        state.service_status_modal =
                            Some(("Success".to_string(), format!("Stopped {}", service_name)))
                    }
                    Err(e) => state.service_status_modal = Some(("Error".to_string(), e)),
                }
                state.services = sys_mgr.get_services();
            }
        }

        KeyCode::Char('n') | KeyCode::Char('N') if state.pending_service_action.is_some() => {
            state.pending_service_action = None;
        }

        KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter
            if state.pending_container_action.is_some() =>
        {
            if let Some((action, name, id)) = state.pending_container_action.take() {
                let app_state_clone = app_state.clone();
                let data_collector_clone = data_collector.clone();
                thread::spawn(move || {
                    let result = {
                        let dc = data_collector_clone.lock_safe();
                        match action.as_str() {
                            "start" => dc.start_container(&id),
                            "stop" => dc.stop_container(&id),
                            "restart" => dc.restart_container(&id),
                            "pause" => dc.pause_container(&id),
                            "unpause" => dc.unpause_container(&id),
                            _ => Ok(()),
                        }
                    };
                    let mut st = app_state_clone.lock_safe();
                    match result {
                        Ok(_) => {
                            st.service_status_modal = Some((
                                "Success".to_string(),
                                format!(
                                    "Container '{}' successfully {}.",
                                    name,
                                    match action.as_str() {
                                        "start" => "started",
                                        "stop" => "stopped",
                                        "restart" => "restarted",
                                        "pause" => "paused",
                                        "unpause" => "unpaused",
                                        _ => "processed",
                                    }
                                ),
                            ));
                        }
                        Err(e) => {
                            st.service_status_modal =
                                Some(("Container Action Error".to_string(), e));
                        }
                    }
                });
            }
        }

        KeyCode::Char('n') | KeyCode::Char('N') if state.pending_container_action.is_some() => {
            state.pending_container_action = None;
        }

        KeyCode::Left if state.active_tab == 8 && state.pending_service_action.is_none() => {
            state.services_subtab = (state.services_subtab + 2) % 3;
        }
        KeyCode::Right if state.active_tab == 8 && state.pending_service_action.is_none() => {
            state.services_subtab = (state.services_subtab + 1) % 3;
        }

        KeyCode::Down if state.active_tab == 8 && state.pending_service_action.is_none() => {
            match state.services_subtab {
                0 => {
                    let len = state.services.len();
                    if len > 0 {
                        let current = state.services_table_state.selected().unwrap_or(0);
                        state.services_table_state.select(Some((current + 1) % len));
                    }
                }
                1 => {
                    let len = state.timers.len();
                    if len > 0 {
                        let current = state.timers_table_state.selected().unwrap_or(0);
                        state.timers_table_state.select(Some((current + 1) % len));
                    }
                }
                _ => {
                    let len = state.boot_blame.len();
                    if len > 0 {
                        let current = state.boot_blame_table_state.selected().unwrap_or(0);
                        state
                            .boot_blame_table_state
                            .select(Some((current + 1) % len));
                    }
                }
            }
        }
        KeyCode::Up if state.active_tab == 8 && state.pending_service_action.is_none() => {
            match state.services_subtab {
                0 => {
                    let len = state.services.len();
                    if len > 0 {
                        let current = state.services_table_state.selected().unwrap_or(0);
                        state.services_table_state.select(Some(if current == 0 {
                            len - 1
                        } else {
                            current - 1
                        }));
                    }
                }
                1 => {
                    let len = state.timers.len();
                    if len > 0 {
                        let current = state.timers_table_state.selected().unwrap_or(0);
                        state.timers_table_state.select(Some(if current == 0 {
                            len - 1
                        } else {
                            current - 1
                        }));
                    }
                }
                _ => {
                    let len = state.boot_blame.len();
                    if len > 0 {
                        let current = state.boot_blame_table_state.selected().unwrap_or(0);
                        state.boot_blame_table_state.select(Some(if current == 0 {
                            len - 1
                        } else {
                            current - 1
                        }));
                    }
                }
            }
        }
        KeyCode::PageDown if state.active_tab == 8 && state.pending_service_action.is_none() => {
            match state.services_subtab {
                0 => {
                    let len = state.services.len();
                    if len > 0 {
                        let current = state.services_table_state.selected().unwrap_or(0);
                        state
                            .services_table_state
                            .select(Some((current + 10).min(len - 1)));
                    }
                }
                1 => {
                    let len = state.timers.len();
                    if len > 0 {
                        let current = state.timers_table_state.selected().unwrap_or(0);
                        state
                            .timers_table_state
                            .select(Some((current + 10).min(len - 1)));
                    }
                }
                _ => {
                    let len = state.boot_blame.len();
                    if len > 0 {
                        let current = state.boot_blame_table_state.selected().unwrap_or(0);
                        state
                            .boot_blame_table_state
                            .select(Some((current + 10).min(len - 1)));
                    }
                }
            }
        }
        KeyCode::PageUp if state.active_tab == 8 && state.pending_service_action.is_none() => {
            match state.services_subtab {
                0 => {
                    let len = state.services.len();
                    if len > 0 {
                        let current = state.services_table_state.selected().unwrap_or(0);
                        state
                            .services_table_state
                            .select(Some(current.saturating_sub(10)));
                    }
                }
                1 => {
                    let len = state.timers.len();
                    if len > 0 {
                        let current = state.timers_table_state.selected().unwrap_or(0);
                        state
                            .timers_table_state
                            .select(Some(current.saturating_sub(10)));
                    }
                }
                _ => {
                    let len = state.boot_blame.len();
                    if len > 0 {
                        let current = state.boot_blame_table_state.selected().unwrap_or(0);
                        state
                            .boot_blame_table_state
                            .select(Some(current.saturating_sub(10)));
                    }
                }
            }
        }

        KeyCode::Down if state.active_tab == 9 => {
            let len = state.logs.len();
            if len > 0 {
                let current = state.logs_table_state.selected().unwrap_or(0);
                state.logs_table_state.select(Some((current + 1) % len));
            }
        }
        KeyCode::Up if state.active_tab == 9 => {
            let len = state.logs.len();
            if len > 0 {
                let current = state.logs_table_state.selected().unwrap_or(0);
                state.logs_table_state.select(Some(if current == 0 {
                    len - 1
                } else {
                    current - 1
                }));
            }
        }

        KeyCode::Enter if state.active_tab == 9 => {
            if let Some(idx) = state.logs_table_state.selected() {
                if let Some(log) = state.logs.get(idx) {
                    state.viewing_log = Some(log.clone());
                }
            }
        }

        KeyCode::Left | KeyCode::Right
            if state.active_tab == 10 && state.editing_config.is_none() =>
        {
            state.config_subtab = (state.config_subtab + 1) % 2;
        }

        KeyCode::Down if state.active_tab == 10 => {
            if state.config_subtab == 1 {
                let len = state.sysctl_items.len();
                if len > 0 {
                    let current = state.sysctl_table_state.selected().unwrap_or(0);
                    state.sysctl_table_state.select(Some((current + 1) % len));
                }
            } else {
                let len = state.config_items.len();
                if len > 0 {
                    let current = state.config_table_state.selected().unwrap_or(0);
                    state.config_table_state.select(Some((current + 1) % len));
                }
            }
        }
        KeyCode::Up if state.active_tab == 10 => {
            if state.config_subtab == 1 {
                let len = state.sysctl_items.len();
                if len > 0 {
                    let current = state.sysctl_table_state.selected().unwrap_or(0);
                    state.sysctl_table_state.select(Some(if current == 0 {
                        len - 1
                    } else {
                        current - 1
                    }));
                }
            } else {
                let len = state.config_items.len();
                if len > 0 {
                    let current = state.config_table_state.selected().unwrap_or(0);
                    state.config_table_state.select(Some(if current == 0 {
                        len - 1
                    } else {
                        current - 1
                    }));
                }
            }
        }

        KeyCode::Down if state.active_tab == 11 => {
            let len = state.dynamic_data.containers.len();
            if len > 0 {
                let current = state.container_table_state.selected().unwrap_or(0);
                state
                    .container_table_state
                    .select(Some((current + 1) % len));
            }
        }
        KeyCode::Up if state.active_tab == 11 => {
            let len = state.dynamic_data.containers.len();
            if len > 0 {
                let current = state.container_table_state.selected().unwrap_or(0);
                state.container_table_state.select(Some(if current == 0 {
                    len - 1
                } else {
                    current - 1
                }));
            }
        }

        KeyCode::Char('e') if state.active_tab == 8 => {
            if let Some(idx) = state.services_table_state.selected() {
                if state.has_sudo {
                    state.editing_service = Some(idx);
                    state.edit_buffer.clear();
                }
            }
        }

        KeyCode::Char('s')
            if state.active_tab == 8
                && state.editing_service.is_none()
                && state.pending_service_action.is_none() =>
        {
            if let Some(idx) = state.services_table_state.selected() {
                if let Some(service) = state.services.get(idx) {
                    if service.can_start && (state.has_sudo || state.user_services_mode) {
                        let sys_mgr = system_service::SystemManager::with_user_scope(
                            state.user_services_mode,
                        );
                        let service_name = service.name.clone();
                        match sys_mgr.start_service(&service_name) {
                            Ok(_) => {
                                state.service_status_modal = Some((
                                    "Success".to_string(),
                                    format!("Started {}", service_name),
                                ))
                            }
                            Err(e) => state.service_status_modal = Some(("Error".to_string(), e)),
                        }
                        state.services = sys_mgr.get_services();
                    }
                }
            }
        }

        KeyCode::Char('x')
            if state.active_tab == 8
                && state.editing_service.is_none()
                && state.pending_service_action.is_none() =>
        {
            if let Some(idx) = state.services_table_state.selected() {
                if let Some(service) = state.services.get(idx) {
                    if service.can_stop && (state.has_sudo || state.user_services_mode) {
                        state.pending_service_action =
                            Some(("stop".to_string(), service.name.clone()));
                    }
                }
            }
        }

        KeyCode::Char('r') if state.active_tab == 8 && state.editing_service.is_none() => {
            if let Some(idx) = state.services_table_state.selected() {
                if let Some(service) = state.services.get(idx) {
                    if state.has_sudo || state.user_services_mode {
                        let sys_mgr = system_service::SystemManager::with_user_scope(
                            state.user_services_mode,
                        );
                        let service_name = service.name.clone();
                        match sys_mgr.restart_service(&service_name) {
                            Ok(_) => {
                                state.service_status_modal = Some((
                                    "Success".to_string(),
                                    format!("Restarted {}", service_name),
                                ))
                            }
                            Err(e) => state.service_status_modal = Some(("Error".to_string(), e)),
                        }
                        state.services = sys_mgr.get_services();
                    }
                }
            }
        }

        KeyCode::Char('s')
            if state.active_tab == 11
                && state.pending_container_action.is_none()
                && state.viewing_container_logs.is_none() =>
        {
            if let Some(idx) = state.container_table_state.selected() {
                if let Some(c) = state.dynamic_data.containers.get(idx) {
                    state.pending_container_action =
                        Some(("start".to_string(), c.name.clone(), c.id.clone()));
                }
            }
        }

        KeyCode::Char('x')
            if state.active_tab == 11
                && state.pending_container_action.is_none()
                && state.viewing_container_logs.is_none() =>
        {
            if let Some(idx) = state.container_table_state.selected() {
                if let Some(c) = state.dynamic_data.containers.get(idx) {
                    state.pending_container_action =
                        Some(("stop".to_string(), c.name.clone(), c.id.clone()));
                }
            }
        }

        KeyCode::Char('r')
            if state.active_tab == 11
                && state.pending_container_action.is_none()
                && state.viewing_container_logs.is_none() =>
        {
            if let Some(idx) = state.container_table_state.selected() {
                if let Some(c) = state.dynamic_data.containers.get(idx) {
                    state.pending_container_action =
                        Some(("restart".to_string(), c.name.clone(), c.id.clone()));
                }
            }
        }

        KeyCode::Char('p') | KeyCode::Char('P')
            if state.active_tab == 11
                && state.pending_container_action.is_none()
                && state.viewing_container_logs.is_none() =>
        {
            if let Some(idx) = state.container_table_state.selected() {
                if let Some(c) = state.dynamic_data.containers.get(idx) {
                    let action = if c.status.to_lowercase().contains("pause") {
                        "unpause".to_string()
                    } else {
                        "pause".to_string()
                    };
                    state.pending_container_action = Some((action, c.name.clone(), c.id.clone()));
                }
            }
        }

        KeyCode::Char('+') if state.active_tab == 8 && state.editing_service.is_none() => {
            if let Some(idx) = state.services_table_state.selected() {
                if let Some(service) = state.services.get(idx) {
                    if state.has_sudo || state.user_services_mode {
                        let sys_mgr = system_service::SystemManager::with_user_scope(
                            state.user_services_mode,
                        );
                        let service_name = service.name.clone();
                        match sys_mgr.enable_service(&service_name) {
                            Ok(_) => {
                                state.service_status_modal = Some((
                                    "Success".to_string(),
                                    format!("Enabled {}", service_name),
                                ))
                            }
                            Err(e) => state.service_status_modal = Some(("Error".to_string(), e)),
                        }
                        state.services = sys_mgr.get_services();
                    }
                }
            }
        }

        KeyCode::Char('_') if state.active_tab == 8 && state.editing_service.is_none() => {
            if let Some(idx) = state.services_table_state.selected() {
                if let Some(service) = state.services.get(idx) {
                    if state.has_sudo || state.user_services_mode {
                        let sys_mgr = system_service::SystemManager::with_user_scope(
                            state.user_services_mode,
                        );
                        let service_name = service.name.clone();
                        match sys_mgr.disable_service(&service_name) {
                            Ok(_) => {
                                state.service_status_modal = Some((
                                    "Success".to_string(),
                                    format!("Disabled {}", service_name),
                                ))
                            }
                            Err(e) => state.service_status_modal = Some(("Error".to_string(), e)),
                        }
                        state.services = sys_mgr.get_services();
                    }
                }
            }
        }

        KeyCode::Enter if state.active_tab == 10 && state.editing_config.is_none() => {
            if state.has_sudo {
                if state.config_subtab == 1 {
                    if let Some(idx) = state.sysctl_table_state.selected() {
                        state.editing_config = Some(idx);
                        if let Some(item) = state.sysctl_items.get(idx) {
                            state.edit_buffer = item.value.clone();
                        }
                    }
                } else if let Some(idx) = state.config_table_state.selected() {
                    state.editing_config = Some(idx);
                    if let Some(item) = state.config_items.get(idx) {
                        state.edit_buffer = item.value.clone();
                    }
                }
            }
        }

        KeyCode::Char('u') | KeyCode::Char('U')
            if state.active_tab == 10
                && state.editing_config.is_none()
                && !state.pending_grub_update_confirmation =>
        {
            let has_changes = state
                .config_items
                .iter()
                .any(|item| item.value != item.original_value)
                || state
                    .sysctl_items
                    .iter()
                    .any(|item| item.value != item.original_value);
            if has_changes {
                state.pending_grub_update_confirmation = true;
            }
        }

        KeyCode::Enter if state.active_tab == 1 && state.selected_pid.is_none() => {
            if let Some(selected_index) = state.process_table_state.selected() {
                if let Some(process) = state.dynamic_data.processes.get(selected_index) {
                    if let Ok(pid_val) = process.pid.parse::<u32>() {
                        state.selected_pid = Some(crate::types::Pid::from(pid_val));
                        state.process_detail_subtab = 0;
                        state.process_detail_scroll = 0;
                    }
                }
            }
        }

        KeyCode::Char('c')
            if state.active_tab == 1 && key.modifiers.contains(KeyModifiers::CONTROL) =>
        {
            state.sort_by = ProcessSortBy::Cpu;
            state.sort_ascending = !state.sort_ascending;
        }
        KeyCode::Char('m')
            if state.active_tab == 1 && key.modifiers.contains(KeyModifiers::CONTROL) =>
        {
            state.sort_by = ProcessSortBy::Memory;
            state.sort_ascending = !state.sort_ascending;
        }
        KeyCode::Char('n')
            if state.active_tab == 1 && key.modifiers.contains(KeyModifiers::CONTROL) =>
        {
            state.sort_by = ProcessSortBy::Name;
            state.sort_ascending = !state.sort_ascending;
        }
        KeyCode::Char('g')
            if state.active_tab == 1 && key.modifiers.contains(KeyModifiers::CONTROL) =>
        {
            state.sort_by = ProcessSortBy::General;
            state.sort_ascending = !state.sort_ascending;
        }
        KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            state.show_system_processes = !state.show_system_processes;
        }

        KeyCode::Char('h') | KeyCode::F(1) => {}

        _ => {}
    }

    Ok(false)
}
