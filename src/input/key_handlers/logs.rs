use super::*;

pub(crate) fn handle_logs_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
        KeyCode::Down if state.active_tab == 9 => {
            let len = state.logs.len();
            if len > 0 {
                let current = state.logs_table_state.selected().unwrap_or(0);
                state.logs_table_state.select(Some((current + 1) % len));
            }
        }
        KeyCode::Up if state.active_tab == 9 => {
            let len = state.logs.len();
            if len > 0 {
                let current = state.logs_table_state.selected().unwrap_or(0);
                state.logs_table_state.select(Some(if current == 0 {
                    len - 1
                } else {
                    current - 1
                }));
            }
        }

        KeyCode::Enter if state.active_tab == 9 => {
            if let Some(idx) = state.logs_table_state.selected() {
                if let Some(log) = state.logs.get(idx) {
                    state.viewing_log = Some(log.clone());
                }
            }
        }

        _ => return None,
    }
    Some(false)
}
