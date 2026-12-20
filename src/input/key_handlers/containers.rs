use super::*;
use crate::utils::LockExt;

pub(crate) fn handle_container_log_scroll_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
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

        _ => return None,
    }
    Some(false)
}

pub(crate) fn handle_container_log_open_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
    app_state: &Arc<Mutex<AppState>>,
    data_collector: &SharedDataCollector,
) -> Option<bool> {
    match key.code {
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

        _ => return None,
    }
    Some(false)
}

pub(crate) fn handle_container_nav_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
        KeyCode::Down if state.active_tab == 11 && state.containers_subtab != 0 => {
            state.containers_detail_scroll = state.containers_detail_scroll.saturating_add(1);
        }
        KeyCode::Up if state.active_tab == 11 && state.containers_subtab != 0 => {
            state.containers_detail_scroll = state.containers_detail_scroll.saturating_sub(1);
        }
        KeyCode::PageDown if state.active_tab == 11 && state.containers_subtab != 0 => {
            state.containers_detail_scroll = state.containers_detail_scroll.saturating_add(10);
        }
        KeyCode::PageUp if state.active_tab == 11 && state.containers_subtab != 0 => {
            state.containers_detail_scroll = state.containers_detail_scroll.saturating_sub(10);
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

        _ => return None,
    }
    Some(false)
}

pub(crate) fn handle_container_action_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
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

        _ => return None,
    }
    Some(false)
}
