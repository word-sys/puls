use super::*;

pub(crate) fn handle_process_inspector_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
        KeyCode::Tab if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_subtab = (state.process_detail_subtab + 1) % 4;
            state.process_detail_scroll = 0;
        }
        KeyCode::BackTab if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_subtab = (state.process_detail_subtab + 3) % 4;
            state.process_detail_scroll = 0;
        }
        KeyCode::Right if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_subtab = (state.process_detail_subtab + 1) % 4;
            state.process_detail_scroll = 0;
        }
        KeyCode::Left if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_subtab = (state.process_detail_subtab + 3) % 4;
            state.process_detail_scroll = 0;
        }
        KeyCode::Char('1') if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_subtab = 0;
            state.process_detail_scroll = 0;
        }
        KeyCode::Char('2') if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_subtab = 1;
            state.process_detail_scroll = 0;
        }
        KeyCode::Char('3') if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_subtab = 2;
            state.process_detail_scroll = 0;
        }
        KeyCode::Char('4') if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_subtab = 3;
            state.process_detail_scroll = 0;
        }
        KeyCode::Down if state.active_tab == 1 && state.selected_pid.is_some() => {
            let max_items = state
                .dynamic_data
                .detailed_process
                .as_ref()
                .map_or(0, |proc| match state.process_detail_subtab {
                    1 => proc.fds.len(),
                    2 => proc.thread_list.len(),
                    3 => proc.environ.len(),
                    _ => 0,
                });
            if max_items > 0 {
                let max_scroll = max_items.saturating_sub(1);
                state.process_detail_scroll = (state.process_detail_scroll + 1).min(max_scroll);
            }
        }
        KeyCode::Up if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_scroll = state.process_detail_scroll.saturating_sub(1);
        }
        KeyCode::PageDown if state.active_tab == 1 && state.selected_pid.is_some() => {
            let max_items = state
                .dynamic_data
                .detailed_process
                .as_ref()
                .map_or(0, |proc| match state.process_detail_subtab {
                    1 => proc.fds.len(),
                    2 => proc.thread_list.len(),
                    3 => proc.environ.len(),
                    _ => 0,
                });
            if max_items > 0 {
                let max_scroll = max_items.saturating_sub(1);
                state.process_detail_scroll = (state.process_detail_scroll + 15).min(max_scroll);
            }
        }
        KeyCode::PageUp if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_scroll = state.process_detail_scroll.saturating_sub(15);
        }
        KeyCode::Home if state.active_tab == 1 && state.selected_pid.is_some() => {
            state.process_detail_scroll = 0;
        }
        KeyCode::End if state.active_tab == 1 && state.selected_pid.is_some() => {
            let max_items = state
                .dynamic_data
                .detailed_process
                .as_ref()
                .map_or(0, |proc| match state.process_detail_subtab {
                    1 => proc.fds.len(),
                    2 => proc.thread_list.len(),
                    3 => proc.environ.len(),
                    _ => 0,
                });
            state.process_detail_scroll = max_items.saturating_sub(1);
        }

        _ => return None,
    }
    Some(false)
}

pub(crate) fn handle_process_list_nav_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
        KeyCode::Down if state.active_tab == 1 && state.selected_pid.is_none() => {
            handle_process_navigation(state, true);
        }
        KeyCode::Up if state.active_tab == 1 && state.selected_pid.is_none() => {
            handle_process_navigation(state, false);
        }

        _ => return None,
    }
    Some(false)
}

pub(crate) fn handle_process_action_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
        KeyCode::Char('k') | KeyCode::Char('K') | KeyCode::F(9)
            if state.active_tab == 1
                && state.selected_pid.is_none()
                && state.signal_modal.is_none() =>
        {
            if let Some(idx) = state.process_table_state.selected() {
                if idx < state.dynamic_data.processes.len() {
                    let proc_info = &state.dynamic_data.processes[idx];
                    if let Ok(pid_num) = proc_info.pid.parse::<u32>() {
                        let pid = crate::types::Pid::from(pid_num);
                        state.signal_modal = Some((pid, proc_info.name.clone(), 0));
                    }
                }
            }
        }

        KeyCode::Char('a')
            if state.active_tab == 1
                && state.selected_pid.is_none()
                && state.signal_modal.is_none() =>
        {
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

        KeyCode::Char('i')
            if state.active_tab == 1
                && state.selected_pid.is_none()
                && state.signal_modal.is_none() =>
        {
            if let Some(idx) = state.process_table_state.selected() {
                if let Some(proc_info) = state.dynamic_data.processes.get(idx) {
                    if let Ok(pid_num) = proc_info.pid.parse::<u32>() {
                        let pid = crate::types::Pid::from(pid_num);
                        state.ioprio_modal = Some((pid, proc_info.name.clone(), 3));
                    }
                }
            }
        }

        KeyCode::Char('[') | KeyCode::Char(']')
            if state.active_tab == 1
                && state.selected_pid.is_none()
                && state.signal_modal.is_none() =>
        {
            if let Some(idx) = state.process_table_state.selected() {
                if let Some(proc_info) = state.dynamic_data.processes.get(idx) {
                    if let Ok(pid_num) = proc_info.pid.parse::<u32>() {
                        let current_nice = proc_info.nice;
                        let delta = if key.code == KeyCode::Char('[') {
                            -1
                        } else {
                            1
                        };
                        let new_nice = (current_nice + delta).clamp(-20, 19);

                        match crate::sys::ffi::set_process_nice(
                            crate::types::Pid::from(pid_num),
                            new_nice,
                        ) {
                            Ok(()) => {
                                if let Some(proc_mut) = state.dynamic_data.processes.get_mut(idx) {
                                    proc_mut.nice = new_nice;
                                }
                            }
                            Err(err) => {
                                state.service_status_modal =
                                    Some(("Renice Failed".to_string(), err));
                            }
                        }
                    }
                }
            }
        }

        _ => return None,
    }
    Some(false)
}

pub(crate) fn handle_process_open_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
        KeyCode::Enter if state.active_tab == 1 && state.selected_pid.is_none() => {
            if let Some(selected_index) = state.process_table_state.selected() {
                if let Some(process) = state.dynamic_data.processes.get(selected_index) {
                    if let Ok(pid_val) = process.pid.parse::<u32>() {
                        state.selected_pid = Some(crate::types::Pid::from(pid_val));
                        state.process_detail_subtab = 0;
                        state.process_detail_scroll = 0;
                    }
                }
            }
        }

        KeyCode::Char('c')
            if state.active_tab == 1 && key.modifiers.contains(KeyModifiers::CONTROL) =>
        {
            state.sort_by = ProcessSortBy::Cpu;
            state.sort_ascending = !state.sort_ascending;
        }
        KeyCode::Char('m')
            if state.active_tab == 1 && key.modifiers.contains(KeyModifiers::CONTROL) =>
        {
            state.sort_by = ProcessSortBy::Memory;
            state.sort_ascending = !state.sort_ascending;
        }
        KeyCode::Char('n')
            if state.active_tab == 1 && key.modifiers.contains(KeyModifiers::CONTROL) =>
        {
            state.sort_by = ProcessSortBy::Name;
            state.sort_ascending = !state.sort_ascending;
        }
        KeyCode::Char('g')
            if state.active_tab == 1 && key.modifiers.contains(KeyModifiers::CONTROL) =>
        {
            state.sort_by = ProcessSortBy::General;
            state.sort_ascending = !state.sort_ascending;
        }

        _ => return None,
    }
    Some(false)
}
