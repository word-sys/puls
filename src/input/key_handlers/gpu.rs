use super::*;

pub(crate) fn handle_gpu_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    if state.active_tab != 6 {
        return None;
    }
    let count = match state.dynamic_data.gpus {
        Ok(ref gpus) => gpus.len(),
        Err(_) => 0,
    };
    if count <= 1 {
        return None;
    }
    match key.code {
        KeyCode::Left | KeyCode::Up => {
            let cur = state.selected_gpu_idx % count;
            state.selected_gpu_idx = if cur == 0 { count - 1 } else { cur - 1 };
        }
        KeyCode::Right | KeyCode::Down => {
            state.selected_gpu_idx = (state.selected_gpu_idx + 1) % count;
        }
        _ => return None,
    }
    Some(false)
}
