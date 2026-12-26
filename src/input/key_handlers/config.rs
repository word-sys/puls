use super::*;

pub(crate) fn handle_config_nav_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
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

        _ => return None,
    }
    Some(false)
}

pub(crate) fn handle_config_edit_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
        KeyCode::Enter if state.active_tab == 10 && state.editing_config.is_none() => {
            if state.has_sudo || state.dry_run {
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
            } else {
                state.pending_sudo_prompt =
                    Some("Edit bootloader / kernel sysctl configuration".to_string());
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
                if state.has_sudo || state.dry_run {
                    state.pending_grub_update_confirmation = true;
                } else {
                    state.pending_sudo_prompt =
                        Some("Commit staged bootloader / sysctl configuration".to_string());
                }
            }
        }

        KeyCode::Char('R')
            if state.active_tab == 10
                && state.editing_config.is_none()
                && state.pending_bootloader_rollback.is_none() =>
        {
            if !state.has_sudo && !state.dry_run {
                state.pending_sudo_prompt =
                    Some("Roll back bootloader configuration backup".to_string());
            } else if let Some(bak) = state.bootloader_backups.last().cloned().or_else(|| {
                crate::admin::find_latest_bootloader_backups()
                    .into_iter()
                    .next()
            }) {
                state.pending_bootloader_rollback = Some(bak);
            } else {
                state.service_status_modal = Some((
                    "No Bootloader Backup".to_string(),
                    "No bootloader backup (*.bak.*) found yet for rollback.".to_string(),
                ));
            }
        }

        _ => return None,
    }
    Some(false)
}
