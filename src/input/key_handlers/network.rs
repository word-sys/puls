use super::*;

pub(crate) fn handle_network_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
        KeyCode::Left if state.active_tab == 5 && !state.editing_filter => {
            state.network_subtab = (state.network_subtab + 2) % 3;
            state.network_deep_scroll = 0;
        }
        KeyCode::Right if state.active_tab == 5 && !state.editing_filter => {
            state.network_subtab = (state.network_subtab + 1) % 3;
            state.network_deep_scroll = 0;
        }
        KeyCode::Down if state.active_tab == 5 && state.network_subtab != 0 => {
            state.network_deep_scroll = state.network_deep_scroll.saturating_add(1);
        }
        KeyCode::Up if state.active_tab == 5 && state.network_subtab != 0 => {
            state.network_deep_scroll = state.network_deep_scroll.saturating_sub(1);
        }
        KeyCode::PageDown if state.active_tab == 5 && state.network_subtab != 0 => {
            state.network_deep_scroll = state.network_deep_scroll.saturating_add(10);
        }
        KeyCode::PageUp if state.active_tab == 5 && state.network_subtab != 0 => {
            state.network_deep_scroll = state.network_deep_scroll.saturating_sub(10);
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

        _ => return None,
    }
    Some(false)
}
