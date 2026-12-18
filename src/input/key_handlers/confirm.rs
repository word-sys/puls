use super::*;
use crate::utils::LockExt;

pub(crate) fn handle_confirmation_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
    app_state: &Arc<Mutex<AppState>>,
    data_collector: &SharedDataCollector,
) -> Option<bool> {
    match key.code {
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

        _ => return None,
    }
    Some(false)
}
