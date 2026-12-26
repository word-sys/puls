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
                if state.dry_run {
                    crate::admin::record_audit(
                        "kill",
                        &pid.to_string(),
                        "SIGKILL (9)",
                        "simulated",
                        true,
                    );
                    state.service_status_modal = Some((
                        "[DRY-RUN] Kill Preview".to_string(),
                        format!(
                            "Would send SIGKILL (9) to PID {}.\n\n{}",
                            pid,
                            crate::admin::signal_impact_summary(9, 1)
                        ),
                    ));
                } else {
                    match crate::sys::ffi::send_signal(pid, 9) {
                        Ok(()) => {
                            crate::admin::record_audit(
                                "kill",
                                &pid.to_string(),
                                "SIGKILL (9)",
                                "ok",
                                false,
                            );
                        }
                        Err(err) => {
                            crate::admin::record_audit(
                                "kill",
                                &pid.to_string(),
                                "SIGKILL (9)",
                                &err,
                                false,
                            );
                            if !state.has_sudo && crate::admin::is_permission_error(&err) {
                                state.pending_sudo_prompt = Some(format!("Force-kill PID {}", pid));
                            } else {
                                state.service_status_modal = Some(("Kill Failed".to_string(), err));
                            }
                        }
                    }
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
                let audit_action = format!("service_{}", action);
                let scope = if state.user_services_mode {
                    "user"
                } else {
                    "system"
                };
                if state.dry_run {
                    crate::admin::record_audit(
                        &audit_action,
                        &service_name,
                        scope,
                        "simulated",
                        true,
                    );
                    state.service_status_modal = Some((
                        "[DRY-RUN] Service Action Preview".to_string(),
                        format!(
                            "Would run '{}' on {} service '{}'.\n\n{}",
                            action,
                            scope,
                            service_name,
                            crate::admin::service_impact_summary(
                                &action,
                                &service_name,
                                state.user_services_mode
                            )
                        ),
                    ));
                    return Some(false);
                }

                let sys_mgr =
                    system_service::SystemManager::with_user_scope(state.user_services_mode);
                let result = match action.as_str() {
                    "start" => sys_mgr.start_service(&service_name),
                    "stop" => sys_mgr.stop_service(&service_name),
                    "restart" => sys_mgr.restart_service(&service_name),
                    "enable" => sys_mgr.enable_service(&service_name),
                    "disable" => sys_mgr.disable_service(&service_name),
                    _ => Ok(()),
                };

                match result {
                    Ok(_) => {
                        crate::admin::record_audit(
                            &audit_action,
                            &service_name,
                            scope,
                            "ok",
                            false,
                        );
                        state.service_status_modal = Some((
                            "Success".to_string(),
                            format!("{} completed on {}", action, service_name),
                        ));
                    }
                    Err(e) => {
                        crate::admin::record_audit(&audit_action, &service_name, scope, &e, false);
                        if !state.has_sudo
                            && !state.user_services_mode
                            && crate::admin::is_permission_error(&e)
                        {
                            state.pending_sudo_prompt =
                                Some(format!("{} system service '{}'", action, service_name));
                        } else {
                            state.service_status_modal = Some(("Error".to_string(), e));
                        }
                    }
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
                let audit_action = format!("container_{}", action);
                if state.dry_run {
                    crate::admin::record_audit(&audit_action, &name, &id, "simulated", true);
                    state.service_status_modal = Some((
                        "[DRY-RUN] Container Action Preview".to_string(),
                        format!(
                            "Would {} container '{}' ({}).\n\n{}",
                            action,
                            name,
                            id,
                            crate::admin::container_impact_summary(&action, &name, &id)
                        ),
                    ));
                    return Some(false);
                }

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
                            crate::admin::record_audit(&audit_action, &name, &id, "ok", false);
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
                            crate::admin::record_audit(&audit_action, &name, &id, &e, false);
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
