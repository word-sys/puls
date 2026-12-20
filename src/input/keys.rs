use super::*;
use crate::utils::LockExt;

pub(crate) fn handle_key_event(
    key: crate::term::event::KeyEvent,
    app_state: &Arc<Mutex<AppState>>,
    data_collector: &SharedDataCollector,
    _config: &AppConfig,
) -> io::Result<bool> {
    let mut state = app_state.lock_safe();

    if handle_settings_modal_key(&mut state, key) {
        return Ok(false);
    }

    if handle_edit_key(&mut state, key) {
        return Ok(false);
    }

    if handle_signal_modal_key(&mut state, key) {
        return Ok(false);
    }

    if handle_affinity_modal_key(&mut state, key) {
        return Ok(false);
    }

    if handle_ioprio_modal_key(&mut state, key) {
        return Ok(false);
    }

    if let Some(quit) = handle_overlay_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_container_log_scroll_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_container_log_open_keys(&mut state, key, app_state, data_collector) {
        return Ok(quit);
    }

    if let Some(quit) = handle_service_view_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_filter_replay_export_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_process_inspector_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_network_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_tab_switch_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_settings_theme_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_process_list_nav_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_cpu_scroll_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_gpu_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_process_action_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_confirmation_keys(&mut state, key, app_state, data_collector) {
        return Ok(quit);
    }

    if let Some(quit) = handle_service_nav_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_logs_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_config_nav_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_container_nav_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_service_action_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_container_action_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_service_adjust_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_config_edit_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_process_open_keys(&mut state, key) {
        return Ok(quit);
    }

    if let Some(quit) = handle_shortcut_keys(&mut state, key) {
        return Ok(quit);
    }

    Ok(false)
}
