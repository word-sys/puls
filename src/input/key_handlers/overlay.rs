use super::*;

pub(crate) fn handle_overlay_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
        KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter
            if state.pending_grub_update_confirmation =>
        {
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
            let sysctl_undo: Vec<(String, String, String)> = state
                .sysctl_items
                .iter()
                .filter(|item| item.value != item.original_value)
                .map(|item| {
                    (
                        item.key.clone(),
                        item.original_value.clone(),
                        item.value.clone(),
                    )
                })
                .collect();

            if state.dry_run {
                let detail = format!(
                    "boot={} sysctl={}",
                    boot_changes.len(),
                    sysctl_changes.len()
                );
                crate::admin::record_audit("config_commit", "system", &detail, "simulated", true);
                let mut preview = format!(
                    "{}\n\n",
                    crate::admin::config_commit_impact_summary(
                        boot_changes.len(),
                        sysctl_changes.len()
                    )
                );
                for (k, v) in &boot_changes {
                    preview.push_str(&format!("  [boot] {} -> {}\n", k, v));
                }
                for (k, v) in &sysctl_changes {
                    preview.push_str(&format!("  [sysctl] {} -> {}\n", k, v));
                }
                state.service_status_modal =
                    Some(("[DRY-RUN] Config Commit Preview".to_string(), preview));
                state.pending_grub_update_confirmation = false;
                return Some(false);
            }

            let sys_mgr = system_service::SystemManager::new();
            let mut combined_log = String::new();
            let mut apply_err: Option<String> = None;

            if !boot_changes.is_empty() {
                match sys_mgr.apply_config_changes_with_backups(&boot_changes) {
                    Ok((msg, backups)) => {
                        for item in &mut state.config_items {
                            item.original_value = item.value.clone();
                        }
                        state.bootloader_backups.extend(backups);
                        crate::admin::record_audit(
                            "bootloader_commit",
                            "bootloader",
                            &format!("{} keys", boot_changes.len()),
                            "ok",
                            false,
                        );
                        combined_log.push_str(&msg);
                    }
                    Err(e) => {
                        crate::admin::record_audit(
                            "bootloader_commit",
                            "bootloader",
                            &format!("{} keys", boot_changes.len()),
                            &e,
                            false,
                        );
                        apply_err = Some(e);
                    }
                }
            }

            if apply_err.is_none() && !sysctl_changes.is_empty() {
                match sys_mgr.apply_sysctl_changes(&sysctl_changes) {
                    Ok(msg) => {
                        for item in &mut state.sysctl_items {
                            item.original_value = item.value.clone();
                        }
                        crate::admin::push_undo(
                            &mut state.undo_stack,
                            crate::admin::UndoEntry::Sysctl {
                                changes: sysctl_undo,
                            },
                        );
                        crate::admin::record_audit(
                            "sysctl_commit",
                            "sysctl",
                            &format!("{} keys", sysctl_changes.len()),
                            "ok",
                            false,
                        );
                        combined_log.push_str(&msg);
                    }
                    Err(e) => {
                        crate::admin::record_audit(
                            "sysctl_commit",
                            "sysctl",
                            &format!("{} keys", sysctl_changes.len()),
                            &e,
                            false,
                        );
                        apply_err = Some(e);
                    }
                }
            }

            match apply_err {
                Some(e) => {
                    if !state.has_sudo && crate::admin::is_permission_error(&e) {
                        state.pending_sudo_prompt =
                            Some("Commit bootloader / sysctl configuration changes".to_string());
                    } else {
                        state.service_status_modal = Some(("Error".to_string(), e));
                    }
                }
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
            if state.pending_bootloader_rollback.is_some() {
                state.pending_bootloader_rollback = None;
                return Some(false);
            }
            if state.pending_sudo_prompt.is_some() {
                state.pending_sudo_prompt = None;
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
