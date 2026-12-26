use super::*;

pub(crate) fn persist_settings(state: &AppState) {
    let path = crate::config::get_config_file_path();
    let _ = crate::config::save_full_user_settings(
        &path,
        state.language,
        state.current_theme,
        state.refresh_rate_ms,
        state.temp_unit_fahrenheit,
        state.default_tab,
        state.process_tree_mode,
        state.transparent_background,
        state.compact_mode,
        &state.keymap.raw_overrides,
        &state.saved_filters,
        &state.pinned_processes,
        &state.pinned_services,
        &state.alert_rules,
    );
}

pub(crate) fn modify_setting(state: &mut AppState, direction: i32) {
    match state.settings_selected_idx {
        0 => {
            let rates = [500u64, 1000, 2000, 5000];
            let cur_idx = rates
                .iter()
                .position(|&r| r == state.refresh_rate_ms)
                .unwrap_or(1);
            let next_idx = if direction >= 0 {
                (cur_idx + 1) % rates.len()
            } else {
                (cur_idx + rates.len() - 1) % rates.len()
            };
            state.refresh_rate_ms = rates[next_idx];
        }
        1 => {
            state.temp_unit_fahrenheit = !state.temp_unit_fahrenheit;
        }
        2 => {
            let count = (crate::ui::colors::THEME_COUNT + state.custom_themes.len()).max(1);
            state.current_theme = if direction >= 0 {
                (state.current_theme + 1) % count
            } else {
                (state.current_theme + count - 1) % count
            };
        }
        3 => {
            let count = 14;
            state.default_tab = if direction >= 0 {
                (state.default_tab + 1) % count
            } else {
                (state.default_tab + count - 1) % count
            };
        }
        4 => {
            state.process_tree_mode = !state.process_tree_mode;
            if state.active_tab == 1 {
                let sort_by = state.sort_by.clone();
                let sort_asc = state.sort_ascending;
                if state.process_tree_mode {
                    crate::monitors::system_monitor::build_process_tree(
                        &mut state.dynamic_data.processes,
                        &sort_by,
                        sort_asc,
                        1,
                    );
                } else {
                    crate::monitors::system_monitor::sort_processes(
                        &mut state.dynamic_data.processes,
                        &sort_by,
                        sort_asc,
                        1,
                    );
                }
            }
        }
        5 => {
            state.language = if direction >= 0 {
                state.language.next()
            } else {
                state.language.prev()
            };
        }
        6 => {
            state.transparent_background = !state.transparent_background;
        }
        7 => {
            state.compact_mode = !state.compact_mode;
        }
        8 => {
            state.dry_run = !state.dry_run;
        }
        _ => {}
    }
}
