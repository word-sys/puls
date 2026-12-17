use super::*;

pub(crate) fn handle_process_navigation(state: &mut AppState, down: bool) {
    let processes = &state.dynamic_data.processes;
    if processes.is_empty() {
        return;
    }

    let current = state.process_table_state.selected().unwrap_or(0);
    let new_index = if down {
        if current >= processes.len() - 1 {
            0
        } else {
            current + 1
        }
    } else {
        if current == 0 {
            processes.len() - 1
        } else {
            current - 1
        }
    };

    state.process_table_state.select(Some(new_index));
}
