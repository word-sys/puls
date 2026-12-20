use super::*;

pub(crate) fn handle_overlay_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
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
            return Some(false);
        }

        KeyCode::Esc | KeyCode::Enter if state.viewing_log.is_some() => {
            state.viewing_log = None;
        }

        _ if state.viewing_log.is_some() => {
            return Some(false);
        }

        KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => {
            if state.show_settings_modal {
                state.show_settings_modal = false;
                persist_settings(state);
                return Some(false);
            }
            if state.signal_modal.is_some() {
                state.signal_modal = None;
                return Some(false);
            }
            if state.pending_kill_pid.is_some() {
                state.pending_kill_pid = None;
                return Some(false);
            }
            if state.pending_config_confirmation.is_some() {
                state.pending_config_confirmation = None;
                return Some(false);
            }
            if state.service_status_modal.is_some() {
                state.service_status_modal = None;
                return Some(false);
            }
            if state.editing_filter {
                state.editing_filter = false;
                state.edit_buffer.clear();
                return Some(false);
            }
            if state.editing_service.is_some() || state.editing_config.is_some() {
                state.editing_service = None;
                state.editing_config = None;
                state.edit_buffer.clear();
                return Some(false);
            }
            if state.pending_container_action.is_some() {
                state.pending_container_action = None;
                return Some(false);
            }
            if state.viewing_container_logs.is_some() {
                state.viewing_container_logs = None;
                return Some(false);
            }
            if state.active_tab == 1 && state.selected_pid.is_some() {
                state.selected_pid = None;
                state.process_detail_subtab = 0;
                state.process_detail_scroll = 0;
                return Some(false);
            }
            if state.active_tab == 1 && !state.selected_pids.is_empty() {
                state.selected_pids.clear();
                return Some(false);
            }
            if state.active_tab == 1 && !state.filter_text.is_empty() {
                state.filter_text.clear();
                state.process_table_state.select(Some(0));
                return Some(false);
            }
            if state.active_tab == 5 && !state.socket_filter.is_empty() {
                state.socket_filter.clear();
                state.network_socket_scroll = 0;
                return Some(false);
            }
            return Some(true);
        }

        _ => return None,
    }
    Some(false)
}
