use super::*;

mod key_handlers;
mod keys;
mod modal_keys;
mod mouse;
mod navigation;
mod settings;

pub(crate) use self::key_handlers::*;
pub(crate) use self::keys::*;
pub(crate) use self::modal_keys::*;
pub(crate) use self::mouse::*;
pub(crate) use self::navigation::*;
pub(crate) use self::settings::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::term::event::{KeyCode, KeyEvent, KeyModifiers};

    fn press(state: &Arc<Mutex<AppState>>, code: KeyCode) -> bool {
        let config = AppConfig::default();
        let dc: SharedDataCollector = Arc::new(Mutex::new(crate::monitors::DataCollector::new(
            config.clone(),
        )));
        let key = KeyEvent {
            code,
            modifiers: KeyModifiers::NONE,
        };
        handle_key_event(key, state, &dc, &config).unwrap()
    }

    #[test]
    fn digit_keys_switch_tabs() {
        let state = Arc::new(Mutex::new(AppState::default()));
        assert!(!press(&state, KeyCode::Char('3')));
        assert_eq!(state.lock().unwrap().active_tab, 2);
        assert!(!press(&state, KeyCode::Char('1')));
        assert_eq!(state.lock().unwrap().active_tab, 0);
    }

    #[test]
    fn tab_key_cycles_forward_and_back() {
        let state = Arc::new(Mutex::new(AppState::default()));
        press(&state, KeyCode::Tab);
        assert_eq!(state.lock().unwrap().active_tab, 1);
        press(&state, KeyCode::BackTab);
        assert_eq!(state.lock().unwrap().active_tab, 0);
    }

    #[test]
    fn q_quits_and_other_keys_do_not() {
        let state = Arc::new(Mutex::new(AppState::default()));
        assert!(press(&state, KeyCode::Char('q')));
        assert!(!press(&state, KeyCode::Char('z')));
    }

    #[test]
    fn settings_key_opens_modal_and_modal_captures_keys() {
        let state = Arc::new(Mutex::new(AppState::default()));
        press(&state, KeyCode::F(2));
        assert!(state.lock().unwrap().show_settings_modal);
        press(&state, KeyCode::Char('3'));
        assert_eq!(state.lock().unwrap().active_tab, 0);
    }

    #[test]
    fn filter_mode_collects_text_instead_of_switching_tabs() {
        let state = Arc::new(Mutex::new(AppState::default()));
        press(&state, KeyCode::Char('2'));
        press(&state, KeyCode::Char('/'));
        assert!(state.lock().unwrap().editing_filter);
        press(&state, KeyCode::Char('5'));
        let st = state.lock().unwrap();
        assert_eq!(st.edit_buffer, "5");
        assert_eq!(st.active_tab, 1);
    }

    #[test]
    fn test_gpu_tab_left_right_switches_selected_gpu() {
        let mut init = AppState {
            active_tab: 6,
            ..Default::default()
        };
        init.dynamic_data.gpus = Ok(vec![
            crate::types::GpuInfo {
                name: "GPU 0".to_string(),
                brand: "NVIDIA".to_string(),
                ..Default::default()
            },
            crate::types::GpuInfo {
                name: "GPU 1".to_string(),
                brand: "Intel".to_string(),
                ..Default::default()
            },
            crate::types::GpuInfo {
                name: "GPU 2".to_string(),
                brand: "AMD".to_string(),
                ..Default::default()
            },
        ]);
        let state = Arc::new(Mutex::new(init));
        press(&state, KeyCode::Right);
        assert_eq!(state.lock().unwrap().selected_gpu_idx, 1);
        press(&state, KeyCode::Right);
        assert_eq!(state.lock().unwrap().selected_gpu_idx, 2);
        press(&state, KeyCode::Right);
        assert_eq!(state.lock().unwrap().selected_gpu_idx, 0);
        press(&state, KeyCode::Left);
        assert_eq!(state.lock().unwrap().selected_gpu_idx, 2);
    }

    fn press_mod(state: &Arc<Mutex<AppState>>, code: KeyCode, modifiers: KeyModifiers) -> bool {
        let config = AppConfig::default();
        let dc: SharedDataCollector = Arc::new(Mutex::new(crate::monitors::DataCollector::new(
            config.clone(),
        )));
        handle_key_event(KeyEvent { code, modifiers }, state, &dc, &config).unwrap()
    }

    #[test]
    fn command_palette_open_type_execute_and_escape() {
        let state = Arc::new(Mutex::new(AppState::default()));
        press(&state, KeyCode::Char(':'));
        assert!(state.lock().unwrap().show_command_palette);
        for c in "compact".chars() {
            press(&state, KeyCode::Char(c));
        }
        press(&state, KeyCode::Enter);
        {
            let st = state.lock().unwrap();
            assert!(!st.show_command_palette);
            assert!(st.compact_mode);
        }

        press_mod(&state, KeyCode::Char('p'), KeyModifiers::CONTROL);
        assert!(state.lock().unwrap().show_command_palette);
        press(&state, KeyCode::Esc);
        assert!(!state.lock().unwrap().show_command_palette);
    }

    #[test]
    fn help_overlay_open_scroll_and_close() {
        let state = Arc::new(Mutex::new(AppState::default()));
        press(&state, KeyCode::Char('?'));
        assert!(state.lock().unwrap().show_help_overlay);
        press(&state, KeyCode::Down);
        assert_eq!(state.lock().unwrap().help_scroll, 1);
        press(&state, KeyCode::Up);
        assert_eq!(state.lock().unwrap().help_scroll, 0);
        press(&state, KeyCode::Esc);
        assert!(!state.lock().unwrap().show_help_overlay);

        press(&state, KeyCode::F(1));
        assert!(state.lock().unwrap().show_help_overlay);
        press(&state, KeyCode::F(1));
        assert!(!state.lock().unwrap().show_help_overlay);
    }

    #[test]
    fn multi_select_batch_signal_and_pins() {
        let mut init = AppState {
            active_tab: 1,
            ..Default::default()
        };
        init.dynamic_data.processes = vec![
            crate::types::ProcessInfo {
                pid: "111".to_string(),
                name: "alpha".to_string(),
                cpu: 10.0,
                mem: 1000,
                disk_read: 0,
                disk_write: 0,
                user: "root".to_string(),
                status: "Running".to_string(),
                parent_pid: None,
                tree_prefix: String::new(),
                nice: 0,
                cgroup_unit: None,
            },
            crate::types::ProcessInfo {
                pid: "222".to_string(),
                name: "beta".to_string(),
                cpu: 5.0,
                mem: 2000,
                disk_read: 0,
                disk_write: 0,
                user: "root".to_string(),
                status: "Running".to_string(),
                parent_pid: None,
                tree_prefix: String::new(),
                nice: 0,
                cgroup_unit: None,
            },
        ];
        init.process_table_state.select(Some(0));
        let state = Arc::new(Mutex::new(init));

        press(&state, KeyCode::Char(' '));
        {
            let st = state.lock().unwrap();
            assert!(st.selected_pids.contains(&crate::types::Pid::from(111u32)));
            assert_eq!(st.process_table_state.selected(), Some(1));
        }

        press(&state, KeyCode::Char('k'));
        {
            let st = state.lock().unwrap();
            assert_eq!(st.batch_signal_pids, vec![crate::types::Pid::from(111u32)]);
            assert!(st.signal_modal.is_some());
        }
        press(&state, KeyCode::Esc);
        assert!(state.lock().unwrap().batch_signal_pids.is_empty());

        press(&state, KeyCode::Esc);
        assert!(state.lock().unwrap().selected_pids.is_empty());

        press(&state, KeyCode::Char('f'));
        assert!(state
            .lock()
            .unwrap()
            .pinned_processes
            .contains(&"beta".to_string()));
        press(&state, KeyCode::Char('f'));
        assert!(!state
            .lock()
            .unwrap()
            .pinned_processes
            .contains(&"beta".to_string()));

        {
            let mut st = state.lock().unwrap();
            st.active_tab = 8;
            st.services_subtab = 0;
            st.services = vec![crate::types::ServiceInfo {
                name: "ssh.service".to_string(),
                status: "active".to_string(),
                enabled: true,
                can_start: true,
                can_stop: true,
            }];
            st.services_table_state.select(Some(0));
        }
        press(&state, KeyCode::Char('f'));
        assert!(state
            .lock()
            .unwrap()
            .pinned_services
            .contains(&"ssh.service".to_string()));
    }

    #[test]
    fn custom_keybinding_override_triggers_action() {
        let mut init = AppState::default();
        let mut ov = std::collections::HashMap::new();
        ov.insert("command_palette".to_string(), "Ctrl+K".to_string());
        init.keymap.apply_overrides(&ov);
        let state = Arc::new(Mutex::new(init));
        press_mod(&state, KeyCode::Char('k'), KeyModifiers::CONTROL);
        assert!(state.lock().unwrap().show_command_palette);
    }

    #[test]
    fn mouse_header_sort_row_select_double_click_and_modal_dismiss() {
        let mut init = AppState {
            active_tab: 1,
            sort_by: ProcessSortBy::Cpu,
            sort_ascending: false,
            ..Default::default()
        };
        init.dynamic_data.processes = vec![
            crate::types::ProcessInfo {
                pid: "10".to_string(),
                name: "first".to_string(),
                cpu: 10.0,
                mem: 100,
                disk_read: 0,
                disk_write: 0,
                user: "root".to_string(),
                status: "Running".to_string(),
                parent_pid: None,
                tree_prefix: String::new(),
                nice: 0,
                cgroup_unit: None,
            },
            crate::types::ProcessInfo {
                pid: "20".to_string(),
                name: "second".to_string(),
                cpu: 5.0,
                mem: 200,
                disk_read: 0,
                disk_write: 0,
                user: "root".to_string(),
                status: "Running".to_string(),
                parent_pid: None,
                tree_prefix: String::new(),
                nice: 0,
                cgroup_unit: None,
            },
        ];
        init.process_table_state.select(Some(0));

        let mut term = crate::term::Terminal::new(Vec::<u8>::new()).unwrap();
        let tr = crate::language::Translator::new(crate::language::Language::English);
        term.draw(|f| crate::ui::render_ui(f, &mut init, false, &tr))
            .unwrap();

        let proc_table = init
            .ui_hit_map
            .tables
            .iter()
            .find(|t| t.tab == 1 && t.table_id == 0)
            .cloned()
            .expect("process table hit area");

        let config = AppConfig::default();
        let state = Arc::new(Mutex::new(init));

        let pid_col_x = proc_table.col_bounds[0].0;
        handle_mouse_event(
            MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: pid_col_x,
                row: proc_table.header_row,
            },
            &state,
            &config,
        )
        .unwrap();
        assert_eq!(state.lock().unwrap().sort_by, ProcessSortBy::Pid);
        assert!(state.lock().unwrap().sort_ascending);

        let row2_y = proc_table.data_start_row + 1;
        handle_mouse_event(
            MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: pid_col_x,
                row: row2_y,
            },
            &state,
            &config,
        )
        .unwrap();
        assert_eq!(
            state.lock().unwrap().process_table_state.selected(),
            Some(1)
        );

        handle_mouse_event(
            MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: pid_col_x,
                row: row2_y,
            },
            &state,
            &config,
        )
        .unwrap();
        assert_eq!(
            state.lock().unwrap().selected_pid,
            Some(crate::types::Pid::from(20u32))
        );

        {
            let mut st = state.lock().unwrap();
            st.show_help_overlay = true;
            term.draw(|f| crate::ui::render_ui(f, &mut st, false, &tr))
                .unwrap();
        }
        handle_mouse_event(
            MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: 0,
                row: 0,
            },
            &state,
            &config,
        )
        .unwrap();
        assert!(!state.lock().unwrap().show_help_overlay);
    }

    #[test]
    fn alerts_modal_open_scroll_clear_close_and_banner_dismiss() {
        let mut init = AppState::default();
        init.alerts.active.push(crate::alerts::AlertEvent {
            timestamp: 1000,
            time_str: "12:00:00".to_string(),
            kind: "cpu".to_string(),
            severity: crate::alerts::AlertSeverity::Critical,
            message: "CPU high".to_string(),
            value: "99%".to_string(),
        });
        init.alerts
            .history
            .push_front(init.alerts.active[0].clone());
        init.alerts.total_fired = 1;
        let state = Arc::new(Mutex::new(init));

        press(&state, KeyCode::Char('x'));
        assert!(state.lock().unwrap().alert_banner_dismissed);

        press(&state, KeyCode::Char('A'));
        assert!(state.lock().unwrap().show_alerts_modal);
        press(&state, KeyCode::Down);
        assert_eq!(state.lock().unwrap().alerts_scroll, 1);
        press(&state, KeyCode::Up);
        assert_eq!(state.lock().unwrap().alerts_scroll, 0);
        press(&state, KeyCode::Char('c'));
        {
            let st = state.lock().unwrap();
            assert!(st.alerts.history.is_empty());
            assert!(st.clear_alerts_requested);
        }
        press(&state, KeyCode::Esc);
        assert!(!state.lock().unwrap().show_alerts_modal);
    }

    #[test]
    fn replay_playback_speed_alert_jump_and_range_mark() {
        let make = |ts: u64, cpu: f32| crate::snapshot::FlightFrame {
            ts,
            cpu,
            mem_used: 100,
            mem_total: 1000,
            mem_cached: 0,
            swap_used: 0,
            swap_total: 0,
            net_down: 0,
            net_up: 0,
            disk_read: 0,
            disk_write: 0,
            load_avg: (0.1, 0.1, 0.1),
            uptime: 100,
            cpu_temp: Some(50.0),
            gpu_util: Some(10),
            psi_cpu: 0.0,
            psi_mem: 0.0,
            psi_io: 0.0,
            processes: Vec::new(),
        };
        let init = AppState {
            replay_frames: vec![make(1, 5.0), make(2, 95.0), make(3, 10.0), make(4, 99.0)],
            replay_speed: 1.0,
            replay_playing: false,
            alert_rules: crate::alerts::AlertRules {
                cpu_pct: 90.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let state = Arc::new(Mutex::new(init));

        press(&state, KeyCode::Char(' '));
        assert!(state.lock().unwrap().replay_playing);
        press(&state, KeyCode::Char(']'));
        assert_eq!(state.lock().unwrap().replay_speed, 2.0);
        press(&state, KeyCode::Char('['));
        assert_eq!(state.lock().unwrap().replay_speed, 1.0);
        press(&state, KeyCode::Char('n'));
        assert_eq!(state.lock().unwrap().replay_idx, 1);
        press(&state, KeyCode::Char('n'));
        assert_eq!(state.lock().unwrap().replay_idx, 3);
        press(&state, KeyCode::Char('N'));
        assert_eq!(state.lock().unwrap().replay_idx, 1);
        press(&state, KeyCode::Char('m'));
        assert_eq!(state.lock().unwrap().replay_range_start, Some(1));
        press(&state, KeyCode::Char('n'));
        press(&state, KeyCode::Char('m'));
        assert_eq!(state.lock().unwrap().replay_range_end, Some(3));
        press(&state, KeyCode::Char('m'));
        assert_eq!(state.lock().unwrap().replay_range_start, None);
    }

    #[test]
    fn phase6_cgroups_and_subtab_keys() {
        let state = Arc::new(Mutex::new(AppState::default()));
        press(&state, KeyCode::BackTab);
        assert_eq!(state.lock().unwrap().active_tab, 13);
        press(&state, KeyCode::Tab);
        assert_eq!(state.lock().unwrap().active_tab, 0);
        press(&state, KeyCode::Char('\\'));
        assert_eq!(state.lock().unwrap().active_tab, 13);

        press(&state, KeyCode::Char('5'));
        assert_eq!(state.lock().unwrap().active_tab, 4);
        press(&state, KeyCode::Right);
        assert_eq!(state.lock().unwrap().disks_subtab, 1);
        press(&state, KeyCode::Right);
        assert_eq!(state.lock().unwrap().disks_subtab, 2);
        press(&state, KeyCode::Right);
        assert_eq!(state.lock().unwrap().disks_subtab, 0);

        press(&state, KeyCode::Char('6'));
        press(&state, KeyCode::Right);
        assert_eq!(state.lock().unwrap().network_subtab, 1);
        press(&state, KeyCode::Left);
        assert_eq!(state.lock().unwrap().network_subtab, 0);

        press(&state, KeyCode::Char('8'));
        press(&state, KeyCode::Right);
        assert_eq!(state.lock().unwrap().system_subtab, 1);
        press(&state, KeyCode::Char('f'));
        assert_eq!(state.lock().unwrap().dmesg_level_filter, 1);
        press(&state, KeyCode::Right);
        assert_eq!(state.lock().unwrap().system_subtab, 2);

        press(&state, KeyCode::Char('9'));
        press(&state, KeyCode::Right);
        press(&state, KeyCode::Right);
        press(&state, KeyCode::Right);
        assert_eq!(state.lock().unwrap().services_subtab, 3);
        press(&state, KeyCode::Right);
        assert_eq!(state.lock().unwrap().services_subtab, 0);

        press(&state, KeyCode::Char('='));
        press(&state, KeyCode::Right);
        assert_eq!(state.lock().unwrap().containers_subtab, 1);
        press(&state, KeyCode::Right);
        assert_eq!(state.lock().unwrap().containers_subtab, 2);

        press(&state, KeyCode::Char('+'));
        press(&state, KeyCode::Right);
        assert_eq!(state.lock().unwrap().sensors_subtab, 1);
        press(&state, KeyCode::Right);
        assert_eq!(state.lock().unwrap().sensors_subtab, 0);
    }

    fn press_with_mod(
        state: &Arc<Mutex<AppState>>,
        code: KeyCode,
        modifiers: KeyModifiers,
    ) -> bool {
        let config = AppConfig::default();
        let dc: SharedDataCollector = Arc::new(Mutex::new(crate::monitors::DataCollector::new(
            config.clone(),
        )));
        handle_key_event(KeyEvent { code, modifiers }, state, &dc, &config).unwrap()
    }

    #[test]
    fn phase7_dry_run_confirm_undo_rollback_and_sudo_prompt() {
        let mut init = AppState {
            active_tab: 8,
            has_sudo: false,
            user_services_mode: false,
            dry_run: false,
            ..Default::default()
        };
        init.services.push(crate::types::ServiceInfo {
            name: "nginx".to_string(),
            status: "Running".to_string(),
            enabled: true,
            can_start: true,
            can_stop: true,
        });
        init.services_table_state.select(Some(0));
        let state = Arc::new(Mutex::new(init));

        press(&state, KeyCode::Char('r'));
        assert!(state.lock().unwrap().pending_sudo_prompt.is_some());
        assert!(!press(&state, KeyCode::Char('n')));
        assert!(state.lock().unwrap().pending_sudo_prompt.is_none());

        press(&state, KeyCode::Char('s'));
        assert!(state.lock().unwrap().pending_sudo_prompt.is_some());
        assert!(press(&state, KeyCode::Char('y')));
        assert!(state.lock().unwrap().sudo_reexec_requested);

        {
            let mut st = state.lock().unwrap();
            st.sudo_reexec_requested = false;
            st.pending_sudo_prompt = None;
            st.dry_run = true;
            st.pending_service_action = None;
        }
        for (ch, expected) in [
            ('s', "start"),
            ('r', "restart"),
            ('+', "enable"),
            ('_', "disable"),
        ] {
            press(&state, KeyCode::Char(ch));
            assert_eq!(
                state.lock().unwrap().pending_service_action,
                Some((expected.to_string(), "nginx".to_string()))
            );
            press(&state, KeyCode::Char('y'));
            assert!(state
                .lock()
                .unwrap()
                .service_status_modal
                .as_ref()
                .unwrap()
                .0
                .contains("[DRY-RUN]"));
            state.lock().unwrap().service_status_modal = None;
        }

        {
            let mut st = state.lock().unwrap();
            st.pending_kill_pid = Some(crate::types::Pid::from(42u32));
        }
        press(&state, KeyCode::Char('y'));
        assert!(state
            .lock()
            .unwrap()
            .service_status_modal
            .as_ref()
            .unwrap()
            .0
            .contains("Kill Preview"));
        state.lock().unwrap().service_status_modal = None;

        {
            let mut st = state.lock().unwrap();
            st.pending_container_action = Some((
                "restart".to_string(),
                "web".to_string(),
                "abcdef123456".to_string(),
            ));
        }
        press(&state, KeyCode::Char('y'));
        assert!(state
            .lock()
            .unwrap()
            .service_status_modal
            .as_ref()
            .unwrap()
            .0
            .contains("Container Action Preview"));
        state.lock().unwrap().service_status_modal = None;

        {
            let mut st = state.lock().unwrap();
            st.signal_modal = Some((crate::types::Pid::from(42u32), "demo".to_string(), 0));
        }
        press(&state, KeyCode::Enter);
        assert!(state
            .lock()
            .unwrap()
            .service_status_modal
            .as_ref()
            .unwrap()
            .0
            .contains("Signal Preview"));
        state.lock().unwrap().service_status_modal = None;

        {
            let mut st = state.lock().unwrap();
            st.active_tab = 1;
            st.dynamic_data.processes.push(crate::types::ProcessInfo {
                pid: "77".to_string(),
                name: "worker".to_string(),
                cpu: 1.0,
                mem: 1024,
                disk_read: 0,
                disk_write: 0,
                user: "u".to_string(),
                status: "R".to_string(),
                parent_pid: None,
                tree_prefix: String::new(),
                nice: 0,
                cgroup_unit: None,
            });
            st.process_table_state.select(Some(0));
        }
        press(&state, KeyCode::Char(']'));
        assert_eq!(state.lock().unwrap().dynamic_data.processes[0].nice, 0);
        assert!(state
            .lock()
            .unwrap()
            .service_status_modal
            .as_ref()
            .unwrap()
            .0
            .contains("Renice Preview"));
        state.lock().unwrap().service_status_modal = None;

        {
            let mut st = state.lock().unwrap();
            st.undo_stack.push(crate::admin::UndoEntry::Renice {
                pid: crate::types::Pid::from(77u32),
                name: "worker".to_string(),
                old_nice: 0,
                new_nice: 3,
            });
        }
        press_with_mod(&state, KeyCode::Char('z'), KeyModifiers::CONTROL);
        assert!(state.lock().unwrap().undo_stack.is_empty());
        assert!(state
            .lock()
            .unwrap()
            .service_status_modal
            .as_ref()
            .unwrap()
            .0
            .contains("Undo Renice"));
        state.lock().unwrap().service_status_modal = None;

        {
            let mut st = state.lock().unwrap();
            st.active_tab = 10;
            st.config_items.push(crate::types::ConfigItem {
                key: "GRUB_TIMEOUT".to_string(),
                value: "1".to_string(),
                original_value: "5".to_string(),
                description: "timeout".to_string(),
            });
            st.bootloader_backups.push(crate::admin::BootloaderBackup {
                original_path: "/etc/default/grub".to_string(),
                backup_path: "/etc/default/grub.bak.20261226".to_string(),
                timestamp: "20261226".to_string(),
            });
        }
        press(&state, KeyCode::Char('u'));
        assert!(state.lock().unwrap().pending_grub_update_confirmation);
        press(&state, KeyCode::Char('y'));
        assert_eq!(state.lock().unwrap().config_items[0].original_value, "5");
        assert!(state
            .lock()
            .unwrap()
            .service_status_modal
            .as_ref()
            .unwrap()
            .0
            .contains("Config Commit Preview"));
        state.lock().unwrap().service_status_modal = None;

        press(&state, KeyCode::Char('R'));
        assert!(state.lock().unwrap().pending_bootloader_rollback.is_some());
        press(&state, KeyCode::Char('y'));
        assert!(state.lock().unwrap().pending_bootloader_rollback.is_none());
        assert!(state
            .lock()
            .unwrap()
            .service_status_modal
            .as_ref()
            .unwrap()
            .0
            .contains("Rollback Preview"));
    }
}
