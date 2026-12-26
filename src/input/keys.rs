use super::*;
use crate::utils::LockExt;

pub(crate) fn handle_key_event(
    key: crate::term::event::KeyEvent,
    app_state: &Arc<Mutex<AppState>>,
    data_collector: &SharedDataCollector,
    _config: &AppConfig,
) -> io::Result<bool> {
    let mut state = app_state.lock_safe();

    if let Some(quit) = handle_sudo_prompt_modal_key(&mut state, key) {
        return Ok(quit);
    }

    if handle_bootloader_rollback_modal_key(&mut state, key) {
        return Ok(false);
    }

    if handle_palette_modal_key(&mut state, key) {
        return Ok(false);
    }

    if handle_help_overlay_key(&mut state, key) {
        return Ok(false);
    }

    if handle_alerts_modal_key(&mut state, key) {
        return Ok(false);
    }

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

    if let Some(action) = state.keymap.matches_override(key) {
        if let Some(quit) = handle_custom_key_action(&mut state, action) {
            return Ok(quit);
        }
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

    if let Some(quit) = handle_deep_keys(&mut state, key) {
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

fn handle_custom_key_action(
    state: &mut AppState,
    action: crate::keymap::KeyAction,
) -> Option<bool> {
    use crate::keymap::KeyAction;
    match action {
        KeyAction::Quit => return Some(true),
        KeyAction::CommandPalette => {
            state.show_command_palette = true;
            state.palette_query.clear();
            state.palette_selected_idx = 0;
        }
        KeyAction::HelpOverlay => {
            state.show_help_overlay = true;
            state.help_scroll = 0;
        }
        KeyAction::AlertsPanel => {
            state.show_alerts_modal = true;
            state.alerts_scroll = 0;
        }
        KeyAction::Settings => {
            state.show_settings_modal = true;
        }
        KeyAction::Pause => {
            if state.replay_frames.is_empty() {
                state.paused = !state.paused;
            }
        }
        KeyAction::ExportSnapshot => {
            crate::palette::execute_palette_action(
                state,
                crate::palette::PaletteAction::ExportSnapshot,
            );
        }
        KeyAction::CycleTheme => {
            crate::palette::execute_palette_action(
                state,
                crate::palette::PaletteAction::CycleTheme,
            );
        }
        KeyAction::CycleLanguage => {
            crate::palette::execute_palette_action(
                state,
                crate::palette::PaletteAction::CycleLanguage,
            );
        }
        KeyAction::ToggleTree => {
            crate::palette::execute_palette_action(
                state,
                crate::palette::PaletteAction::ToggleTreeMode,
            );
        }
        KeyAction::ToggleCompact => {
            crate::palette::execute_palette_action(
                state,
                crate::palette::PaletteAction::ToggleCompactMode,
            );
        }
        KeyAction::ToggleSystemProcs => {
            state.show_system_processes = !state.show_system_processes;
        }
        KeyAction::Filter => {
            if state.active_tab == 1 {
                state.editing_filter = true;
                state.edit_buffer = state.filter_text.clone();
            } else if state.active_tab == 5 {
                state.editing_filter = true;
                state.edit_buffer = state.socket_filter.clone();
            } else if state.active_tab == 9 {
                state.editing_filter = true;
                state.edit_buffer = state.log_filter.clone();
            }
        }
        KeyAction::SaveFilter => {
            crate::palette::execute_palette_action(
                state,
                crate::palette::PaletteAction::SaveCurrentFilter,
            );
        }
        KeyAction::CycleSavedFilter => {
            cycle_saved_filter(state);
        }
        KeyAction::ProcessKill => {
            if state.active_tab == 1 && state.selected_pid.is_none() {
                open_process_signal_modal(state);
            }
        }
        KeyAction::ProcessAffinity => {
            if state.active_tab == 1 && state.selected_pid.is_none() {
                if let Some(idx) = state.process_table_state.selected() {
                    if let Some(proc_info) = state.dynamic_data.processes.get(idx) {
                        if let Ok(pid_num) = proc_info.pid.parse::<u32>() {
                            let pid = crate::types::Pid::from(pid_num);
                            let core_count = state.dynamic_data.cores.len().max(1);
                            let mut mask = vec![false; core_count];
                            if let Ok(cpus) = crate::sys::ffi::get_cpu_affinity(pid) {
                                for c in cpus {
                                    if c < mask.len() {
                                        mask[c] = true;
                                    }
                                }
                            } else {
                                mask.fill(true);
                            }
                            state.affinity_modal = Some((pid, proc_info.name.clone(), mask, 0));
                        }
                    }
                }
            }
        }
        KeyAction::ProcessIoprio => {
            if state.active_tab == 1 && state.selected_pid.is_none() {
                if let Some(idx) = state.process_table_state.selected() {
                    if let Some(proc_info) = state.dynamic_data.processes.get(idx) {
                        if let Ok(pid_num) = proc_info.pid.parse::<u32>() {
                            state.ioprio_modal =
                                Some((crate::types::Pid::from(pid_num), proc_info.name.clone(), 3));
                        }
                    }
                }
            }
        }
        KeyAction::ProcessPin => {
            if state.active_tab == 1 && state.selected_pid.is_none() {
                if let Some(idx) = state.process_table_state.selected() {
                    if let Some(p) = state.dynamic_data.processes.get(idx) {
                        let name = p.name.clone();
                        crate::palette::execute_palette_action(
                            state,
                            crate::palette::PaletteAction::PinProcess(name),
                        );
                    }
                }
            }
        }
        KeyAction::ProcessMultiSelect => {
            if state.active_tab == 1 && state.selected_pid.is_none() {
                toggle_process_multi_select(state);
            }
        }
        KeyAction::ReniceUp => {
            if state.active_tab == 1 && state.selected_pid.is_none() {
                apply_renice_delta(state, -1);
            }
        }
        KeyAction::ReniceDown => {
            if state.active_tab == 1 && state.selected_pid.is_none() {
                apply_renice_delta(state, 1);
            }
        }
        KeyAction::ServicePin => {
            if state.active_tab == 8 && state.services_subtab == 0 {
                if let Some(idx) = state.services_table_state.selected() {
                    if let Some(s) = state.services.get(idx) {
                        let name = s.name.clone();
                        crate::palette::execute_palette_action(
                            state,
                            crate::palette::PaletteAction::PinService(name),
                        );
                    }
                }
            }
        }
    }
    Some(false)
}
