use super::*;
use crate::utils::LockExt;

pub(crate) fn handle_mouse_event(
    mouse: MouseEvent,
    app_state: &Arc<Mutex<AppState>>,
    _config: &AppConfig,
) -> io::Result<()> {
    let mut state = app_state.lock_safe();

    if state.show_settings_modal {
        match mouse.kind {
            MouseEventKind::ScrollDown => {
                if state.settings_selected_idx < 5 {
                    state.settings_selected_idx += 1;
                }
            }
            MouseEventKind::ScrollUp => {
                state.settings_selected_idx = state.settings_selected_idx.saturating_sub(1);
            }
            MouseEventKind::Down(MouseButton::Left) => {
                let (term_width, term_height) = crate::term::terminal::size().unwrap_or((80, 24));
                let width = 68.min(term_width.saturating_sub(4));
                let height = 20.min(term_height.saturating_sub(2));
                let popup_x = (term_width.saturating_sub(width)) / 2;
                let popup_y = (term_height.saturating_sub(height)) / 2;

                if mouse.column < popup_x
                    || mouse.column >= popup_x + width
                    || mouse.row < popup_y
                    || mouse.row >= popup_y + height
                {
                    state.show_settings_modal = false;
                    persist_settings(&state);
                } else {
                    for idx in 0..6 {
                        let item_row = popup_y + 3 + (idx as u16 * 2);
                        if mouse.row == item_row {
                            if state.settings_selected_idx == idx {
                                modify_setting(&mut state, 1);
                            } else {
                                state.settings_selected_idx = idx;
                            }
                            persist_settings(&state);
                            break;
                        }
                    }
                }
            }
        }
        return Ok(());
    }

    match mouse.kind {
        MouseEventKind::Down(MouseButton::Left) => {
            let (term_width, _) = crate::term::terminal::size().unwrap_or((80, 24));

            if mouse.row <= 2 {
                let translator = crate::language::Translator::new(state.language);
                if let Some(tab_idx) = crate::ui::get_tab_at_column(mouse.column, &translator) {
                    state.active_tab = tab_idx;
                    state.selected_pid = None;
                    state.network_socket_scroll = 0;
                    state.cpu_cores_scroll = 0;
                    state.pending_container_action = None;
                    state.viewing_container_logs = None;
                } else if mouse.column >= term_width.saturating_sub(30) {
                    state.show_settings_modal = true;
                }
            }
        }
        MouseEventKind::ScrollDown => {
            if let Some((_, _, ref mut sel_idx)) = state.signal_modal {
                if *sel_idx < crate::types::POSIX_SIGNALS.len() - 1 {
                    *sel_idx += 1;
                } else {
                    *sel_idx = 0;
                }
            } else if let Some((_, _, ref logs, ref mut scroll)) = state.viewing_container_logs {
                let max_scroll = logs.len().saturating_sub(1);
                *scroll = (*scroll + 3).min(max_scroll);
            } else {
                match state.active_tab {
                    1 => {
                        if state.selected_pid.is_some() {
                            state.process_detail_scroll =
                                state.process_detail_scroll.saturating_add(3);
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
                }
            }
        }
        MouseEventKind::ScrollUp => {
            if let Some((_, _, ref mut sel_idx)) = state.signal_modal {
                if *sel_idx > 0 {
                    *sel_idx -= 1;
                } else {
                    *sel_idx = crate::types::POSIX_SIGNALS.len() - 1;
                }
            } else if let Some((_, _, _, ref mut scroll)) = state.viewing_container_logs {
                *scroll = scroll.saturating_sub(3);
            } else {
                match state.active_tab {
                    1 => {
                        if state.selected_pid.is_some() {
                            state.process_detail_scroll =
                                state.process_detail_scroll.saturating_sub(3);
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
                }
            }
        }
    }

    Ok(())
}
