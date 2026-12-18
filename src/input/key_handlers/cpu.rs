use super::*;

pub(crate) fn handle_cpu_scroll_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
        KeyCode::Down if state.active_tab == 2 => {
            state.cpu_cores_scroll = state.cpu_cores_scroll.saturating_add(1);
        }
        KeyCode::Up if state.active_tab == 2 => {
            state.cpu_cores_scroll = state.cpu_cores_scroll.saturating_sub(1);
        }
        KeyCode::PageDown if state.active_tab == 2 => {
            state.cpu_cores_scroll = state.cpu_cores_scroll.saturating_add(6);
        }
        KeyCode::PageUp if state.active_tab == 2 => {
            state.cpu_cores_scroll = state.cpu_cores_scroll.saturating_sub(6);
        }
        KeyCode::Home if state.active_tab == 2 => {
            state.cpu_cores_scroll = 0;
        }
        KeyCode::End if state.active_tab == 2 => {
            state.cpu_cores_scroll = 999;
        }

        _ => return None,
    }
    Some(false)
}
