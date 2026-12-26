use crate::language::Translator;
use crate::types::{AppState, Pid};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaletteAction {
    SwitchTab(usize),
    OpenSettings,
    OpenHelp,
    OpenAlerts,
    ClearAlerts,
    TogglePause,
    CycleTheme,
    CycleLanguage,
    ToggleTreeMode,
    ToggleCompactMode,
    ToggleTransparentBg,
    ToggleDryRun,
    UndoLastAdminChange,
    RollbackBootloader,
    ToggleTempUnit,
    ToggleSystemProcs,
    ExportSnapshot,
    ReloadThemes,
    InspectProcess(Pid),
    ApplySavedFilter(String),
    SaveCurrentFilter,
    ClearFilter,
    PinProcess(String),
    PinService(String),
}

#[derive(Clone, Debug)]
pub struct PaletteItem {
    pub category: &'static str,
    pub label: String,
    pub hint: String,
    pub action: PaletteAction,
}

pub fn fuzzy_score(query: &str, candidate: &str) -> Option<i32> {
    let q = query.trim();
    if q.is_empty() {
        return Some(0);
    }
    let q_chars: Vec<char> = q.chars().flat_map(|c| c.to_lowercase()).collect();
    let c_chars: Vec<char> = candidate.chars().flat_map(|c| c.to_lowercase()).collect();
    if q_chars.is_empty() {
        return Some(0);
    }

    let mut qi = 0usize;
    let mut score: i32 = 0;
    let mut last_match: Option<usize> = None;

    for (ci, &cc) in c_chars.iter().enumerate() {
        if qi < q_chars.len() && cc == q_chars[qi] {
            score += 5;
            if ci == 0 {
                score += 15;
            } else {
                let prev = c_chars[ci - 1];
                if matches!(prev, ' ' | ':' | '/' | '_' | '-' | '.') {
                    score += 8;
                }
            }
            if let Some(lm) = last_match {
                if ci == lm + 1 {
                    score += 10;
                } else {
                    score -= ((ci - lm - 1) as i32).min(5);
                }
            }
            last_match = Some(ci);
            qi += 1;
        }
    }

    if qi == q_chars.len() {
        if c_chars.starts_with(&q_chars) {
            score += 15;
        }
        score -= (c_chars.len().saturating_sub(q_chars.len()) as i32).min(20);
        Some(score)
    } else {
        None
    }
}

pub fn build_palette_items(state: &AppState, translator: &Translator) -> Vec<PaletteItem> {
    let mut items = Vec::with_capacity(48);

    let tabs = [
        ("1", "tab.dashboard"),
        ("2", "tab.process"),
        ("3", "tab.cpu"),
        ("4", "tab.memory"),
        ("5", "tab.disks"),
        ("6", "tab.network"),
        ("7", "tab.gpu"),
        ("8", "tab.system"),
        ("9", "tab.services"),
        ("0", "tab.logs"),
        ("-", "tab.config"),
        ("=", "tab.containers"),
        ("+", "tab.sensors"),
        ("\\", "tab.cgroups"),
    ];
    for (idx, (shortcut, key)) in tabs.iter().enumerate() {
        items.push(PaletteItem {
            category: "Tab",
            label: format!("Tab: {}", translator.t(key)),
            hint: (*shortcut).to_string(),
            action: PaletteAction::SwitchTab(idx),
        });
    }

    items.push(PaletteItem {
        category: "Action",
        label: "Open Settings".to_string(),
        hint: "F2 / S".to_string(),
        action: PaletteAction::OpenSettings,
    });
    items.push(PaletteItem {
        category: "Action",
        label: "Show Help / Keybindings".to_string(),
        hint: "? / F1".to_string(),
        action: PaletteAction::OpenHelp,
    });
    items.push(PaletteItem {
        category: "Alert",
        label: format!(
            "Open Alerts & Anomalies ({} active)",
            state.alerts.active.len()
        ),
        hint: "A".to_string(),
        action: PaletteAction::OpenAlerts,
    });
    if !state.alerts.history.is_empty() {
        items.push(PaletteItem {
            category: "Alert",
            label: "Clear Alert History".to_string(),
            hint: "c (Alerts)".to_string(),
            action: PaletteAction::ClearAlerts,
        });
    }
    items.push(PaletteItem {
        category: "Action",
        label: if state.paused {
            "Resume Monitoring".to_string()
        } else {
            "Pause Monitoring".to_string()
        },
        hint: "p".to_string(),
        action: PaletteAction::TogglePause,
    });
    items.push(PaletteItem {
        category: "Action",
        label: "Export Telemetry Snapshot (JSON)".to_string(),
        hint: "E".to_string(),
        action: PaletteAction::ExportSnapshot,
    });
    items.push(PaletteItem {
        category: "Action",
        label: "Toggle Process Tree View".to_string(),
        hint: "t (Tab 2)".to_string(),
        action: PaletteAction::ToggleTreeMode,
    });
    items.push(PaletteItem {
        category: "Action",
        label: "Toggle System Processes".to_string(),
        hint: "Ctrl+S".to_string(),
        action: PaletteAction::ToggleSystemProcs,
    });
    items.push(PaletteItem {
        category: "Setting",
        label: format!(
            "Cycle Theme ({})",
            crate::ui::colors::ThemeManager::theme_name_with_custom(
                state.current_theme,
                &state.custom_themes
            )
        ),
        hint: "t".to_string(),
        action: PaletteAction::CycleTheme,
    });
    items.push(PaletteItem {
        category: "Setting",
        label: format!("Cycle Language ({})", state.language.name()),
        hint: "L".to_string(),
        action: PaletteAction::CycleLanguage,
    });
    items.push(PaletteItem {
        category: "Setting",
        label: if state.compact_mode {
            "Disable Compact Mode".to_string()
        } else {
            "Enable Compact Mode".to_string()
        },
        hint: "C".to_string(),
        action: PaletteAction::ToggleCompactMode,
    });
    items.push(PaletteItem {
        category: "Setting",
        label: if state.transparent_background {
            "Disable Transparent Background".to_string()
        } else {
            "Enable Transparent Background".to_string()
        },
        hint: "Settings".to_string(),
        action: PaletteAction::ToggleTransparentBg,
    });
    items.push(PaletteItem {
        category: "Setting",
        label: if state.temp_unit_fahrenheit {
            "Temperature Unit: Switch to Celsius".to_string()
        } else {
            "Temperature Unit: Switch to Fahrenheit".to_string()
        },
        hint: "Settings".to_string(),
        action: PaletteAction::ToggleTempUnit,
    });
    items.push(PaletteItem {
        category: "Setting",
        label: if state.dry_run {
            "Disable Dry-Run Mode (Live Admin)".to_string()
        } else {
            "Enable Dry-Run Mode (Simulate Admin)".to_string()
        },
        hint: "Settings".to_string(),
        action: PaletteAction::ToggleDryRun,
    });
    items.push(PaletteItem {
        category: "Admin",
        label: "Undo Last Sysctl / Renice Change".to_string(),
        hint: "Ctrl+Z".to_string(),
        action: PaletteAction::UndoLastAdminChange,
    });
    items.push(PaletteItem {
        category: "Admin",
        label: "Rollback Latest Bootloader Backup".to_string(),
        hint: "Config: R".to_string(),
        action: PaletteAction::RollbackBootloader,
    });
    items.push(PaletteItem {
        category: "Setting",
        label: "Reload Custom Themes".to_string(),
        hint: "themes/".to_string(),
        action: PaletteAction::ReloadThemes,
    });

    if !state.filter_text.is_empty() {
        items.push(PaletteItem {
            category: "Filter",
            label: format!("Save Current Filter: {}", state.filter_text),
            hint: "Ctrl+F".to_string(),
            action: PaletteAction::SaveCurrentFilter,
        });
        items.push(PaletteItem {
            category: "Filter",
            label: "Clear Process Filter".to_string(),
            hint: "Esc".to_string(),
            action: PaletteAction::ClearFilter,
        });
    }
    for (name, query) in &state.saved_filters {
        items.push(PaletteItem {
            category: "Filter",
            label: format!("Filter: {} ({})", name, query),
            hint: "'".to_string(),
            action: PaletteAction::ApplySavedFilter(query.clone()),
        });
    }

    for p in state.dynamic_data.processes.iter().take(25) {
        if let Ok(pid_num) = p.pid.parse::<u32>() {
            items.push(PaletteItem {
                category: "Process",
                label: format!("Inspect: {} (PID {})", p.name, pid_num),
                hint: format!("{:.1}%", p.cpu),
                action: PaletteAction::InspectProcess(Pid::from(pid_num)),
            });
        }
    }

    for name in &state.pinned_processes {
        items.push(PaletteItem {
            category: "Pin",
            label: format!("Unpin Process: {}", name),
            hint: "f".to_string(),
            action: PaletteAction::PinProcess(name.clone()),
        });
    }
    for name in &state.pinned_services {
        items.push(PaletteItem {
            category: "Pin",
            label: format!("Unpin Service: {}", name),
            hint: "f".to_string(),
            action: PaletteAction::PinService(name.clone()),
        });
    }

    items
}

pub fn filter_palette_items(items: Vec<PaletteItem>, query: &str) -> Vec<PaletteItem> {
    let q = query.trim();
    if q.is_empty() {
        return items;
    }
    let mut scored: Vec<(i32, usize, PaletteItem)> = items
        .into_iter()
        .enumerate()
        .filter_map(|(idx, item)| {
            let s1 = fuzzy_score(q, &item.label);
            let s2 = fuzzy_score(q, item.category);
            let best = match (s1, s2) {
                (Some(a), Some(b)) => Some(a.max(b - 10)),
                (Some(a), None) => Some(a),
                (None, Some(b)) => Some(b - 10),
                (None, None) => None,
            }?;
            Some((best, idx, item))
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    scored.into_iter().map(|(_, _, item)| item).collect()
}

pub fn execute_palette_action(state: &mut AppState, action: PaletteAction) {
    match action {
        PaletteAction::SwitchTab(idx) => {
            state.active_tab = idx.min(13);
            state.selected_pid = None;
            state.network_socket_scroll = 0;
            state.cpu_cores_scroll = 0;
            state.pending_container_action = None;
            state.viewing_container_logs = None;
        }
        PaletteAction::OpenSettings => {
            state.show_settings_modal = true;
        }
        PaletteAction::OpenHelp => {
            state.show_help_overlay = true;
            state.help_scroll = 0;
        }
        PaletteAction::OpenAlerts => {
            state.show_alerts_modal = true;
            state.alerts_scroll = 0;
        }
        PaletteAction::ClearAlerts => {
            state.alerts.history.clear();
            state.alerts.oom_kills.clear();
            state.alerts.total_fired = 0;
            state.clear_alerts_requested = true;
            state.alert_banner_dismissed = true;
        }
        PaletteAction::TogglePause => {
            state.paused = !state.paused;
        }
        PaletteAction::CycleTheme => {
            let count = crate::ui::colors::THEME_COUNT + state.custom_themes.len();
            state.current_theme = (state.current_theme + 1) % count.max(1);
            crate::input::persist_settings(state);
        }
        PaletteAction::CycleLanguage => {
            state.language = state.language.next();
            crate::input::persist_settings(state);
        }
        PaletteAction::ToggleTreeMode => {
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
            crate::input::persist_settings(state);
        }
        PaletteAction::ToggleCompactMode => {
            state.compact_mode = !state.compact_mode;
            crate::input::persist_settings(state);
        }
        PaletteAction::ToggleTransparentBg => {
            state.transparent_background = !state.transparent_background;
            crate::input::persist_settings(state);
        }
        PaletteAction::ToggleDryRun => {
            state.dry_run = !state.dry_run;
        }
        PaletteAction::UndoLastAdminChange => {
            crate::admin::perform_undo(state);
        }
        PaletteAction::RollbackBootloader => {
            if !state.has_sudo && !state.dry_run {
                state.pending_sudo_prompt =
                    Some("Roll back bootloader configuration backup".to_string());
            } else if let Some(bak) = state.bootloader_backups.last().cloned().or_else(|| {
                crate::admin::find_latest_bootloader_backups()
                    .into_iter()
                    .next()
            }) {
                state.pending_bootloader_rollback = Some(bak);
            } else {
                state.service_status_modal = Some((
                    "No Bootloader Backup".to_string(),
                    "No bootloader backup (*.bak.*) found yet for rollback.".to_string(),
                ));
            }
        }
        PaletteAction::ToggleTempUnit => {
            state.temp_unit_fahrenheit = !state.temp_unit_fahrenheit;
            crate::input::persist_settings(state);
        }
        PaletteAction::ToggleSystemProcs => {
            state.show_system_processes = !state.show_system_processes;
        }
        PaletteAction::ExportSnapshot => {
            let ts = crate::utils::format_timestamp(
                crate::utils::current_timestamp() as i64,
                "%Y%m%d_%H%M%S",
            );
            let filename = format!("puls_snapshot_{}.json", ts);
            let json =
                crate::snapshot::render_snapshot_json(&state.system_info, &state.dynamic_data);
            match std::fs::write(&filename, json) {
                Ok(_) => {
                    state.service_status_modal = Some((
                        "Snapshot Export".to_string(),
                        format!("Saved telemetry snapshot to:\n\n  {}", filename),
                    ));
                }
                Err(e) => {
                    state.service_status_modal = Some((
                        "Snapshot Export Error".to_string(),
                        format!("Failed to write {}: {}", filename, e),
                    ));
                }
            }
        }
        PaletteAction::ReloadThemes => {
            state.custom_themes = crate::ui::colors::load_custom_themes();
            let total = crate::ui::colors::THEME_COUNT + state.custom_themes.len();
            if total > 0 {
                state.current_theme %= total;
            }
        }
        PaletteAction::InspectProcess(pid) => {
            state.active_tab = 1;
            state.selected_pid = Some(pid);
            state.process_detail_subtab = 0;
            state.process_detail_scroll = 0;
        }
        PaletteAction::ApplySavedFilter(query) => {
            state.active_tab = 1;
            state.filter_text = query;
            state.process_table_state.select(Some(0));
        }
        PaletteAction::SaveCurrentFilter => {
            let q = state.filter_text.trim().to_string();
            if !q.is_empty()
                && !state
                    .saved_filters
                    .iter()
                    .any(|(_, existing)| existing == &q)
            {
                let name = q.clone();
                state.saved_filters.push((name, q));
                crate::input::persist_settings(state);
            }
        }
        PaletteAction::ClearFilter => {
            state.filter_text.clear();
            state.active_saved_filter_idx = None;
            state.process_table_state.select(Some(0));
        }
        PaletteAction::PinProcess(name) => {
            if let Some(pos) = state.pinned_processes.iter().position(|n| n == &name) {
                state.pinned_processes.remove(pos);
            } else {
                state.pinned_processes.push(name);
            }
            crate::input::persist_settings(state);
        }
        PaletteAction::PinService(name) => {
            if let Some(pos) = state.pinned_services.iter().position(|n| n == &name) {
                state.pinned_services.remove(pos);
            } else {
                state.pinned_services.push(name);
            }
            crate::input::persist_settings(state);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fuzzy_score_ranking() {
        let s_exact = fuzzy_score("gpu", "Tab: GPU").unwrap();
        let s_sub = fuzzy_score("gpu", "General Pause Utility").unwrap();
        assert!(s_exact > s_sub);
        assert!(fuzzy_score("zzz", "Dashboard").is_none());
        assert_eq!(fuzzy_score("", "Anything"), Some(0));
    }

    #[test]
    fn test_palette_filter_and_execute() {
        let mut state = AppState::default();
        let tr = Translator::new(crate::language::Language::English);
        let items = build_palette_items(&state, &tr);
        let filtered = filter_palette_items(items, "compact");
        assert!(!filtered.is_empty());
        assert_eq!(filtered[0].action, PaletteAction::ToggleCompactMode);

        execute_palette_action(&mut state, PaletteAction::SwitchTab(6));
        assert_eq!(state.active_tab, 6);

        execute_palette_action(&mut state, PaletteAction::OpenHelp);
        assert!(state.show_help_overlay);

        execute_palette_action(&mut state, PaletteAction::InspectProcess(Pid::from(42u32)));
        assert_eq!(state.active_tab, 1);
        assert_eq!(state.selected_pid, Some(Pid::from(42u32)));

        execute_palette_action(&mut state, PaletteAction::PinProcess("sshd".to_string()));
        assert_eq!(state.pinned_processes, vec!["sshd".to_string()]);
        execute_palette_action(&mut state, PaletteAction::PinProcess("sshd".to_string()));
        assert!(state.pinned_processes.is_empty());
    }
}
