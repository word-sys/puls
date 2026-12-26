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
        KeyCode::Char(' ')
            if state.active_tab == 1
                && state.selected_pid.is_none()
                && state.signal_modal.is_none() =>
        {
            toggle_process_multi_select(state);
        }

        KeyCode::Char('f')
            if state.active_tab == 1
                && state.selected_pid.is_none()
                && state.signal_modal.is_none() =>
        {
            if let Some(idx) = state.process_table_state.selected() {
                if let Some(proc_info) = state.dynamic_data.processes.get(idx) {
                    let name = proc_info.name.clone();
                    if let Some(pos) = state.pinned_processes.iter().position(|n| n == &name) {
                        state.pinned_processes.remove(pos);
                    } else {
                        state.pinned_processes.push(name);
                    }
                    persist_settings(state);
                }
            }
        }

        KeyCode::Char('k') | KeyCode::Char('K') | KeyCode::F(9)
            if state.active_tab == 1
                && state.selected_pid.is_none()
                && state.signal_modal.is_none() =>
        {
            open_process_signal_modal(state);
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
            let delta = if key.code == KeyCode::Char('[') {
                -1
            } else {
                1
            };
            apply_renice_delta(state, delta);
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

pub(crate) fn toggle_process_multi_select(state: &mut AppState) {
    if let Some(idx) = state.process_table_state.selected() {
        if let Some(proc_info) = state.dynamic_data.processes.get(idx) {
            if let Ok(pid_num) = proc_info.pid.parse::<u32>() {
                let pid = crate::types::Pid::from(pid_num);
                if !state.selected_pids.remove(&pid) {
                    state.selected_pids.insert(pid);
                }
            }
        }
        handle_process_navigation(state, true);
    }
}

pub(crate) fn open_process_signal_modal(state: &mut AppState) {
    if !state.selected_pids.is_empty() {
        let pids: Vec<crate::types::Pid> = state.selected_pids.iter().copied().collect();
        let first = pids[0];
        let label = format!("{} selected processes", pids.len());
        state.batch_signal_pids = pids;
        state.signal_modal = Some((first, label, 0));
        return;
    }
    if let Some(idx) = state.process_table_state.selected() {
        if idx < state.dynamic_data.processes.len() {
            let proc_info = &state.dynamic_data.processes[idx];
            if let Ok(pid_num) = proc_info.pid.parse::<u32>() {
                let pid = crate::types::Pid::from(pid_num);
                state.batch_signal_pids.clear();
                state.signal_modal = Some((pid, proc_info.name.clone(), 0));
            }
        }
    }
}

pub(crate) fn apply_renice_delta(state: &mut AppState, delta: i32) {
    if !state.selected_pids.is_empty() {
        let targets: Vec<crate::types::Pid> = state.selected_pids.iter().copied().collect();
        if state.dry_run {
            let count = targets.len();
            crate::admin::record_audit(
                "renice_batch",
                &format!("{} pids", count),
                &format!("delta={:+}", delta),
                "simulated",
                true,
            );
            state.service_status_modal = Some((
                "[DRY-RUN] Batch Renice Preview".to_string(),
                format!(
                    "Would adjust nice priority by {:+} for {} selected process(es).",
                    delta, count
                ),
            ));
            return;
        }
        let mut errs = Vec::new();
        let mut undo_entries = Vec::new();
        for pid in targets {
            let pid_str = pid.to_string();
            if let Some(proc_mut) = state
                .dynamic_data
                .processes
                .iter_mut()
                .find(|p| p.pid == pid_str)
            {
                let old_nice = proc_mut.nice;
                let new_nice = (old_nice + delta).clamp(-20, 19);
                let name = proc_mut.name.clone();
                match crate::sys::ffi::set_process_nice(pid, new_nice) {
                    Ok(()) => {
                        proc_mut.nice = new_nice;
                        undo_entries.push((pid, name, old_nice, new_nice));
                    }
                    Err(err) => errs.push(format!("PID {}: {}", pid, err)),
                }
            }
        }
        if !undo_entries.is_empty() {
            crate::admin::push_undo(
                &mut state.undo_stack,
                crate::admin::UndoEntry::ReniceBatch {
                    entries: undo_entries,
                },
            );
        }
        crate::admin::record_audit(
            "renice_batch",
            "selected",
            &format!("delta={:+} err={}", delta, errs.len()),
            if errs.is_empty() { "ok" } else { "partial" },
            false,
        );
        if !errs.is_empty() {
            if !state.has_sudo && errs.iter().any(|e| crate::admin::is_permission_error(e)) {
                state.pending_sudo_prompt =
                    Some("Adjust nice priority on selected processes".to_string());
            } else {
                state.service_status_modal =
                    Some(("Batch Renice Errors".to_string(), errs.join("\n")));
            }
        }
        return;
    }
    if let Some(idx) = state.process_table_state.selected() {
        if let Some(proc_info) = state.dynamic_data.processes.get(idx) {
            if let Ok(pid_num) = proc_info.pid.parse::<u32>() {
                let pid = crate::types::Pid::from(pid_num);
                let name = proc_info.name.clone();
                let old_nice = proc_info.nice;
                let new_nice = (old_nice + delta).clamp(-20, 19);
                let detail = format!("{} -> {}", old_nice, new_nice);
                if state.dry_run {
                    crate::admin::record_audit(
                        "renice",
                        &format!("{} ({})", name, pid),
                        &detail,
                        "simulated",
                        true,
                    );
                    state.service_status_modal = Some((
                        "[DRY-RUN] Renice Preview".to_string(),
                        format!(
                            "Would change nice priority of {} (PID {}) from {} to {}.",
                            name, pid, old_nice, new_nice
                        ),
                    ));
                    return;
                }
                match crate::sys::ffi::set_process_nice(pid, new_nice) {
                    Ok(()) => {
                        if let Some(proc_mut) = state.dynamic_data.processes.get_mut(idx) {
                            proc_mut.nice = new_nice;
                        }
                        crate::admin::push_undo(
                            &mut state.undo_stack,
                            crate::admin::UndoEntry::Renice {
                                pid,
                                name: name.clone(),
                                old_nice,
                                new_nice,
                            },
                        );
                        crate::admin::record_audit(
                            "renice",
                            &format!("{} ({})", name, pid),
                            &detail,
                            "ok",
                            false,
                        );
                    }
                    Err(err) => {
                        crate::admin::record_audit(
                            "renice",
                            &format!("{} ({})", name, pid),
                            &detail,
                            &err,
                            false,
                        );
                        if !state.has_sudo && crate::admin::is_permission_error(&err) {
                            state.pending_sudo_prompt = Some(format!(
                                "Change nice priority of {} (PID {}) to {}",
                                name, pid, new_nice
                            ));
                        } else {
                            state.service_status_modal = Some(("Renice Failed".to_string(), err));
                        }
                    }
                }
            }
        }
    }
}
