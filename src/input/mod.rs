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
}
