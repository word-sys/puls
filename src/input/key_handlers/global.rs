use super::*;

pub(crate) fn handle_filter_replay_export_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
        KeyCode::Char(':')
            if !state.editing_filter
                && state.editing_config.is_none()
                && state.editing_service.is_none() =>
        {
            state.show_command_palette = true;
            state.palette_query.clear();
            state.palette_selected_idx = 0;
        }

        KeyCode::Char('p') | KeyCode::Char('P')
            if key.modifiers.contains(KeyModifiers::CONTROL)
                && !state.editing_filter
                && state.editing_config.is_none()
                && state.editing_service.is_none() =>
        {
            state.show_command_palette = true;
            state.palette_query.clear();
            state.palette_selected_idx = 0;
        }

        KeyCode::Char('?')
            if !state.editing_filter
                && state.editing_config.is_none()
                && state.editing_service.is_none() =>
        {
            state.show_help_overlay = true;
            state.help_scroll = 0;
        }

        KeyCode::Char('A')
            if !state.editing_filter
                && state.editing_config.is_none()
                && state.editing_service.is_none() =>
        {
            state.show_alerts_modal = !state.show_alerts_modal;
            state.alerts_scroll = 0;
        }

        KeyCode::Char('x')
            if !state.editing_filter
                && state.editing_config.is_none()
                && state.editing_service.is_none()
                && state.active_tab != 8
                && state.active_tab != 11
                && !state.alerts.active.is_empty()
                && !state.alert_banner_dismissed =>
        {
            state.alert_banner_dismissed = true;
        }

        KeyCode::Char('C')
            if !state.editing_filter
                && state.editing_config.is_none()
                && state.editing_service.is_none() =>
        {
            state.compact_mode = !state.compact_mode;
            persist_settings(state);
        }

        KeyCode::Char('z') | KeyCode::Char('Z')
            if key.modifiers.contains(KeyModifiers::CONTROL)
                && !state.editing_filter
                && state.editing_config.is_none()
                && state.editing_service.is_none() =>
        {
            crate::admin::perform_undo(state);
        }

        KeyCode::Char('Z')
            if (state.active_tab == 1 || state.active_tab == 10)
                && !state.editing_filter
                && state.editing_config.is_none()
                && state.editing_service.is_none() =>
        {
            crate::admin::perform_undo(state);
        }

        KeyCode::Char('f') | KeyCode::Char('F')
            if key.modifiers.contains(KeyModifiers::CONTROL)
                && state.active_tab == 1
                && !state.filter_text.is_empty() =>
        {
            crate::palette::execute_palette_action(
                state,
                crate::palette::PaletteAction::SaveCurrentFilter,
            );
        }

        KeyCode::Char('\'')
            if state.active_tab == 1
                && !state.editing_filter
                && !state.saved_filters.is_empty() =>
        {
            cycle_saved_filter(state);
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
                snapshot::apply_replay_frame(state, &frames, idx);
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
                snapshot::apply_replay_frame(state, &frames, idx);
            }
        }

        KeyCode::Char(' ') | KeyCode::Char('p') | KeyCode::Char('P')
            if !state.replay_frames.is_empty()
                && !state.editing_filter
                && state.editing_config.is_none()
                && state.editing_service.is_none() =>
        {
            state.replay_playing = !state.replay_playing;
            let frames = state.replay_frames.clone();
            let idx = state.replay_idx;
            snapshot::apply_replay_frame(state, &frames, idx);
        }

        KeyCode::Char('[')
            if !state.replay_frames.is_empty()
                && !state.editing_filter
                && state.editing_config.is_none()
                && state.editing_service.is_none() =>
        {
            state.replay_speed = snapshot::step_replay_speed(state.replay_speed, false);
            let frames = state.replay_frames.clone();
            let idx = state.replay_idx;
            snapshot::apply_replay_frame(state, &frames, idx);
        }

        KeyCode::Char(']')
            if !state.replay_frames.is_empty()
                && !state.editing_filter
                && state.editing_config.is_none()
                && state.editing_service.is_none() =>
        {
            state.replay_speed = snapshot::step_replay_speed(state.replay_speed, true);
            let frames = state.replay_frames.clone();
            let idx = state.replay_idx;
            snapshot::apply_replay_frame(state, &frames, idx);
        }

        KeyCode::Char('n')
            if !state.replay_frames.is_empty()
                && !state.editing_filter
                && state.editing_config.is_none()
                && state.editing_service.is_none() =>
        {
            let cores = state.dynamic_data.cores.len().max(1);
            if let Some(target) = snapshot::find_next_alert_frame(
                &state.replay_frames,
                state.replay_idx,
                &state.alert_rules,
                cores,
                true,
            ) {
                state.replay_idx = target;
                let frames = state.replay_frames.clone();
                snapshot::apply_replay_frame(state, &frames, target);
            }
        }

        KeyCode::Char('N')
            if !state.replay_frames.is_empty()
                && !state.editing_filter
                && state.editing_config.is_none()
                && state.editing_service.is_none() =>
        {
            let cores = state.dynamic_data.cores.len().max(1);
            if let Some(target) = snapshot::find_next_alert_frame(
                &state.replay_frames,
                state.replay_idx,
                &state.alert_rules,
                cores,
                false,
            ) {
                state.replay_idx = target;
                let frames = state.replay_frames.clone();
                snapshot::apply_replay_frame(state, &frames, target);
            }
        }

        KeyCode::Char('m')
            if !state.replay_frames.is_empty()
                && !state.editing_filter
                && state.editing_config.is_none()
                && state.editing_service.is_none() =>
        {
            match (state.replay_range_start, state.replay_range_end) {
                (None, _) => {
                    state.replay_range_start = Some(state.replay_idx);
                    state.replay_range_end = None;
                }
                (Some(_), None) => {
                    state.replay_range_end = Some(state.replay_idx);
                }
                (Some(_), Some(_)) => {
                    state.replay_range_start = None;
                    state.replay_range_end = None;
                }
            }
            let frames = state.replay_frames.clone();
            let idx = state.replay_idx;
            snapshot::apply_replay_frame(state, &frames, idx);
        }

        KeyCode::Char('X')
            if !state.replay_frames.is_empty()
                && !state.editing_filter
                && state.editing_config.is_none()
                && state.editing_service.is_none() =>
        {
            let start = state.replay_range_start.unwrap_or(0);
            let end = state
                .replay_range_end
                .unwrap_or(state.replay_frames.len().saturating_sub(1));
            let csv = snapshot::export_replay_csv(&state.replay_frames, start, end);
            let ts = crate::utils::format_timestamp(
                crate::utils::current_timestamp() as i64,
                "%Y%m%d_%H%M%S",
            );
            let filename = format!("puls_replay_{}.csv", ts);
            match std::fs::write(&filename, csv) {
                Ok(_) => {
                    state.service_status_modal = Some((
                        "CSV Export".to_string(),
                        format!("Saved replay CSV to:\n\n  {}", filename),
                    ));
                }
                Err(e) => {
                    state.service_status_modal = Some((
                        "CSV Export Error".to_string(),
                        format!("Failed to write {}: {}", filename, e),
                    ));
                }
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

        _ => return None,
    }
    Some(false)
}

pub(crate) fn handle_tab_switch_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
        KeyCode::Tab => {
            state.active_tab = (state.active_tab + 1) % 14;
            state.selected_pid = None;
            state.network_socket_scroll = 0;
            state.cpu_cores_scroll = 0;
            state.pending_container_action = None;
            state.viewing_container_logs = None;
        }
        KeyCode::BackTab => {
            state.active_tab = (state.active_tab + 13) % 14;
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
        KeyCode::Char('\\')
            if state.editing_config.is_none() && state.editing_service.is_none() =>
        {
            state.active_tab = 13;
            state.selected_pid = None;
            state.network_socket_scroll = 0;
            state.cpu_cores_scroll = 0;
            state.pending_container_action = None;
            state.viewing_container_logs = None;
        }

        _ => return None,
    }
    Some(false)
}

pub(crate) fn handle_settings_theme_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
        KeyCode::F(2) | KeyCode::Char('S') => {
            state.show_settings_modal = true;
            return Some(false);
        }
        KeyCode::Char('s') if state.active_tab != 8 && state.active_tab != 11 => {
            state.show_settings_modal = true;
            return Some(false);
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
            persist_settings(state);
        }
        KeyCode::Char('t') | KeyCode::Char('T') => {
            let total = (crate::ui::colors::THEME_COUNT + state.custom_themes.len()).max(1);
            state.current_theme = (state.current_theme + 1) % total;
            persist_settings(state);
        }
        KeyCode::Char('L') => {
            state.language = state.language.next();
            persist_settings(state);
        }
        KeyCode::Char('l') if state.active_tab != 8 && state.active_tab != 11 => {
            state.language = state.language.next();
            persist_settings(state);
        }

        _ => return None,
    }
    Some(false)
}

pub(crate) fn handle_shortcut_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
        KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            state.show_system_processes = !state.show_system_processes;
        }

        KeyCode::Char('h') | KeyCode::F(1) => {
            state.show_help_overlay = true;
            state.help_scroll = 0;
        }

        _ => return None,
    }
    Some(false)
}

pub(crate) fn cycle_saved_filter(state: &mut AppState) {
    if state.saved_filters.is_empty() {
        return;
    }
    match state.active_saved_filter_idx {
        None => {
            state.active_saved_filter_idx = Some(0);
            state.filter_text = state.saved_filters[0].1.clone();
        }
        Some(idx) if idx + 1 < state.saved_filters.len() => {
            state.active_saved_filter_idx = Some(idx + 1);
            state.filter_text = state.saved_filters[idx + 1].1.clone();
        }
        Some(_) => {
            state.active_saved_filter_idx = None;
            state.filter_text.clear();
        }
    }
    state.process_table_state.select(Some(0));
}
