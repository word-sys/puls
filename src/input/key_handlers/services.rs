use super::*;

pub(crate) fn handle_service_view_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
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

        KeyCode::Char('f')
            if state.active_tab == 8
                && state.services_subtab == 0
                && state.service_status_modal.is_none() =>
        {
            if let Some(idx) = state.services_table_state.selected() {
                if let Some(service) = state.services.get(idx) {
                    let name = service.name.clone();
                    if let Some(pos) = state.pinned_services.iter().position(|n| n == &name) {
                        state.pinned_services.remove(pos);
                    } else {
                        state.pinned_services.push(name);
                    }
                    persist_settings(state);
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

        _ => return None,
    }
    Some(false)
}

pub(crate) fn handle_service_nav_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
        KeyCode::Left if state.active_tab == 8 && state.pending_service_action.is_none() => {
            state.services_subtab = (state.services_subtab + 3) % 4;
        }
        KeyCode::Right if state.active_tab == 8 && state.pending_service_action.is_none() => {
            state.services_subtab = (state.services_subtab + 1) % 4;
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
                2 => {
                    let len = state.boot_blame.len();
                    if len > 0 {
                        let current = state.boot_blame_table_state.selected().unwrap_or(0);
                        state
                            .boot_blame_table_state
                            .select(Some((current + 1) % len));
                    }
                }
                _ => {
                    let len = state.timers.len() + state.cron_entries.len();
                    if len > 0 {
                        let current = state.cron_table_state.selected().unwrap_or(0);
                        state.cron_table_state.select(Some((current + 1) % len));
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
                2 => {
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
                _ => {
                    let len = state.timers.len() + state.cron_entries.len();
                    if len > 0 {
                        let current = state.cron_table_state.selected().unwrap_or(0);
                        state.cron_table_state.select(Some(if current == 0 {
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
                2 => {
                    let len = state.boot_blame.len();
                    if len > 0 {
                        let current = state.boot_blame_table_state.selected().unwrap_or(0);
                        state
                            .boot_blame_table_state
                            .select(Some((current + 10).min(len - 1)));
                    }
                }
                _ => {
                    let len = state.timers.len() + state.cron_entries.len();
                    if len > 0 {
                        let current = state.cron_table_state.selected().unwrap_or(0);
                        state
                            .cron_table_state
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
                2 => {
                    let len = state.boot_blame.len();
                    if len > 0 {
                        let current = state.boot_blame_table_state.selected().unwrap_or(0);
                        state
                            .boot_blame_table_state
                            .select(Some(current.saturating_sub(10)));
                    }
                }
                _ => {
                    let len = state.timers.len() + state.cron_entries.len();
                    if len > 0 {
                        let current = state.cron_table_state.selected().unwrap_or(0);
                        state
                            .cron_table_state
                            .select(Some(current.saturating_sub(10)));
                    }
                }
            }
        }

        _ => return None,
    }
    Some(false)
}

pub(crate) fn handle_service_action_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
        KeyCode::Char('e') if state.active_tab == 8 => {
            if let Some(idx) = state.services_table_state.selected() {
                if state.has_sudo || state.user_services_mode || state.dry_run {
                    state.editing_service = Some(idx);
                    state.edit_buffer.clear();
                } else if let Some(service) = state.services.get(idx) {
                    state.pending_sudo_prompt =
                        Some(format!("Edit system service '{}'", service.name));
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
                    if service.can_start || state.dry_run {
                        if state.has_sudo || state.user_services_mode || state.dry_run {
                            state.pending_service_action =
                                Some(("start".to_string(), service.name.clone()));
                        } else {
                            state.pending_sudo_prompt =
                                Some(format!("Start system service '{}'", service.name));
                        }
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
                    if service.can_stop || state.dry_run {
                        if state.has_sudo || state.user_services_mode || state.dry_run {
                            state.pending_service_action =
                                Some(("stop".to_string(), service.name.clone()));
                        } else {
                            state.pending_sudo_prompt =
                                Some(format!("Stop system service '{}'", service.name));
                        }
                    }
                }
            }
        }

        KeyCode::Char('r')
            if state.active_tab == 8
                && state.editing_service.is_none()
                && state.pending_service_action.is_none() =>
        {
            if let Some(idx) = state.services_table_state.selected() {
                if let Some(service) = state.services.get(idx) {
                    if state.has_sudo || state.user_services_mode || state.dry_run {
                        state.pending_service_action =
                            Some(("restart".to_string(), service.name.clone()));
                    } else {
                        state.pending_sudo_prompt =
                            Some(format!("Restart system service '{}'", service.name));
                    }
                }
            }
        }

        _ => return None,
    }
    Some(false)
}

pub(crate) fn handle_service_adjust_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
        KeyCode::Char('+')
            if state.active_tab == 8
                && state.editing_service.is_none()
                && state.pending_service_action.is_none() =>
        {
            if let Some(idx) = state.services_table_state.selected() {
                if let Some(service) = state.services.get(idx) {
                    if state.has_sudo || state.user_services_mode || state.dry_run {
                        state.pending_service_action =
                            Some(("enable".to_string(), service.name.clone()));
                    } else {
                        state.pending_sudo_prompt =
                            Some(format!("Enable system service '{}'", service.name));
                    }
                }
            }
        }

        KeyCode::Char('_')
            if state.active_tab == 8
                && state.editing_service.is_none()
                && state.pending_service_action.is_none() =>
        {
            if let Some(idx) = state.services_table_state.selected() {
                if let Some(service) = state.services.get(idx) {
                    if state.has_sudo || state.user_services_mode || state.dry_run {
                        state.pending_service_action =
                            Some(("disable".to_string(), service.name.clone()));
                    } else {
                        state.pending_sudo_prompt =
                            Some(format!("Disable system service '{}'", service.name));
                    }
                }
            }
        }

        _ => return None,
    }
    Some(false)
}
