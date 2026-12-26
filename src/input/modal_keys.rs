use super::*;

pub(crate) fn handle_palette_modal_key(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> bool {
    if !state.show_command_palette {
        return false;
    }
    let translator = crate::language::Translator::new(state.language);
    let items = crate::palette::filter_palette_items(
        crate::palette::build_palette_items(state, &translator),
        &state.palette_query,
    );
    let count = items.len();
    match key.code {
        KeyCode::Esc => {
            state.show_command_palette = false;
            state.palette_query.clear();
            state.palette_selected_idx = 0;
        }
        KeyCode::Up => {
            if count > 0 {
                state.palette_selected_idx = if state.palette_selected_idx == 0 {
                    count - 1
                } else {
                    state.palette_selected_idx - 1
                };
            }
        }
        KeyCode::Down => {
            if count > 0 {
                state.palette_selected_idx = (state.palette_selected_idx + 1) % count;
            }
        }
        KeyCode::Char('k') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            if count > 0 {
                state.palette_selected_idx = if state.palette_selected_idx == 0 {
                    count - 1
                } else {
                    state.palette_selected_idx - 1
                };
            }
        }
        KeyCode::Char('j') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            if count > 0 {
                state.palette_selected_idx = (state.palette_selected_idx + 1) % count;
            }
        }
        KeyCode::Enter => {
            let sel = state.palette_selected_idx.min(count.saturating_sub(1));
            state.show_command_palette = false;
            state.palette_query.clear();
            state.palette_selected_idx = 0;
            if let Some(item) = items.get(sel) {
                crate::palette::execute_palette_action(state, item.action.clone());
            }
        }
        KeyCode::Backspace => {
            state.palette_query.pop();
            state.palette_selected_idx = 0;
        }
        KeyCode::Char(c)
            if !key.modifiers.contains(KeyModifiers::CONTROL)
                && !key.modifiers.contains(KeyModifiers::ALT) =>
        {
            state.palette_query.push(c);
            state.palette_selected_idx = 0;
        }
        _ => {}
    }
    true
}

pub(crate) fn handle_help_overlay_key(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> bool {
    if !state.show_help_overlay {
        return false;
    }
    let total_lines: usize = state
        .keymap
        .help_sections()
        .iter()
        .map(|(_, rows)| rows.len() + 2)
        .sum();
    let max_scroll = total_lines.saturating_sub(4);
    match key.code {
        KeyCode::Esc
        | KeyCode::Char('q')
        | KeyCode::Char('Q')
        | KeyCode::Char('?')
        | KeyCode::F(1) => {
            state.show_help_overlay = false;
        }
        KeyCode::Down | KeyCode::Char('j') => {
            state.help_scroll = (state.help_scroll + 1).min(max_scroll);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            state.help_scroll = state.help_scroll.saturating_sub(1);
        }
        KeyCode::PageDown => {
            state.help_scroll = (state.help_scroll + 10).min(max_scroll);
        }
        KeyCode::PageUp => {
            state.help_scroll = state.help_scroll.saturating_sub(10);
        }
        KeyCode::Home => {
            state.help_scroll = 0;
        }
        KeyCode::End => {
            state.help_scroll = max_scroll;
        }
        _ => {}
    }
    true
}

pub(crate) fn handle_alerts_modal_key(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> bool {
    if !state.show_alerts_modal {
        return false;
    }
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Char('A') => {
            state.show_alerts_modal = false;
        }
        KeyCode::Down | KeyCode::Char('j') => {
            state.alerts_scroll = state.alerts_scroll.saturating_add(1);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            state.alerts_scroll = state.alerts_scroll.saturating_sub(1);
        }
        KeyCode::PageDown => {
            state.alerts_scroll = state.alerts_scroll.saturating_add(10);
        }
        KeyCode::PageUp => {
            state.alerts_scroll = state.alerts_scroll.saturating_sub(10);
        }
        KeyCode::Home => {
            state.alerts_scroll = 0;
        }
        KeyCode::Char('c') | KeyCode::Char('C') => {
            state.alerts.history.clear();
            state.alerts.oom_kills.clear();
            state.alerts.total_fired = 0;
            state.clear_alerts_requested = true;
            state.alerts_scroll = 0;
        }
        _ => {}
    }
    true
}

pub(crate) fn handle_settings_modal_key(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> bool {
    if state.show_settings_modal {
        match key.code {
            KeyCode::Esc | KeyCode::F(2) | KeyCode::Char('q') | KeyCode::Char('Q') => {
                state.show_settings_modal = false;
                persist_settings(state);
            }
            KeyCode::Up | KeyCode::Char('k') => {
                state.settings_selected_idx = state.settings_selected_idx.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if state.settings_selected_idx < 8 {
                    state.settings_selected_idx += 1;
                }
            }
            KeyCode::Left | KeyCode::Char('h') => {
                modify_setting(state, -1);
                persist_settings(state);
            }
            KeyCode::Right | KeyCode::Char('l') | KeyCode::Enter | KeyCode::Char(' ') => {
                modify_setting(state, 1);
                persist_settings(state);
            }
            _ => {}
        }
        return true;
    }
    false
}

pub(crate) fn handle_edit_key(state: &mut AppState, key: crate::term::event::KeyEvent) -> bool {
    let is_editing =
        state.editing_config.is_some() || state.editing_service.is_some() || state.editing_filter;
    if is_editing {
        match key.code {
            KeyCode::Esc => {
                if state.editing_filter {
                    state.editing_filter = false;
                    state.edit_buffer.clear();
                } else {
                    state.editing_config = None;
                    state.editing_service = None;
                    state.edit_buffer.clear();
                }
            }
            KeyCode::Enter => {
                if state.editing_filter {
                    if state.active_tab == 9 {
                        state.log_filter = state.edit_buffer.clone();
                        state.editing_filter = false;
                        state.edit_buffer.clear();
                        let sys_mgr = system_service::SystemManager::new();
                        let boot_id = state
                            .boots
                            .get(state.current_boot_idx)
                            .map(|b| b.id.as_str());
                        state.logs = sys_mgr.get_logs(1000, Some(&state.log_filter), boot_id);
                        state.logs_table_state.select(Some(0));
                    } else if state.active_tab == 1 {
                        state.filter_text = state.edit_buffer.clone();
                        state.editing_filter = false;
                        state.edit_buffer.clear();
                        state.process_table_state.select(Some(0));
                    } else if state.active_tab == 5 {
                        state.socket_filter = state.edit_buffer.clone();
                        state.editing_filter = false;
                        state.edit_buffer.clear();
                        state.network_socket_scroll = 0;
                    }
                } else if let Some(idx) = state.editing_config {
                    let new_val = state.edit_buffer.clone();
                    if state.config_subtab == 1 {
                        if let Some(item) = state.sysctl_items.get_mut(idx) {
                            item.value = new_val;
                        }
                    } else if let Some(item) = state.config_items.get_mut(idx) {
                        item.value = new_val;
                    }
                    state.editing_config = None;
                    state.edit_buffer.clear();
                } else if state.editing_service.is_some() {
                    state.editing_service = None;
                    state.edit_buffer.clear();
                }
            }
            KeyCode::Backspace => {
                state.edit_buffer.pop();
            }
            KeyCode::Char(c)
                if !key.modifiers.contains(KeyModifiers::CONTROL)
                    && !key.modifiers.contains(KeyModifiers::ALT) =>
            {
                state.edit_buffer.push(c);
            }
            _ => {}
        }
        return true;
    }
    false
}

pub(crate) fn handle_signal_modal_key(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> bool {
    if let Some((pid, _name, ref mut sel_idx)) = state.signal_modal.as_mut() {
        let pid = *pid;
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => {
                if *sel_idx > 0 {
                    *sel_idx -= 1;
                } else {
                    *sel_idx = crate::types::POSIX_SIGNALS.len() - 1;
                }
                return true;
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if *sel_idx < crate::types::POSIX_SIGNALS.len() - 1 {
                    *sel_idx += 1;
                } else {
                    *sel_idx = 0;
                }
                return true;
            }
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('n') | KeyCode::Char('N') => {
                state.signal_modal = None;
                state.batch_signal_pids.clear();
                return true;
            }
            KeyCode::Enter | KeyCode::Char('y') | KeyCode::Char('Y') => {
                let sig = &crate::types::POSIX_SIGNALS[*sel_idx];
                let sig_num = sig.num;
                let sig_name = sig.name.trim();
                let batch = std::mem::take(&mut state.batch_signal_pids);
                state.signal_modal = None;

                if state.dry_run {
                    let count = if batch.is_empty() { 1 } else { batch.len() };
                    let target = if batch.is_empty() {
                        pid.to_string()
                    } else {
                        format!("{} pids", count)
                    };
                    crate::admin::record_audit(
                        "signal",
                        &target,
                        &format!("sig={} ({})", sig_num, sig_name),
                        "simulated",
                        true,
                    );
                    state.service_status_modal = Some((
                        "[DRY-RUN] Signal Preview".to_string(),
                        format!(
                            "Would send {} ({}) to {}.\n\n{}",
                            sig_name,
                            sig_num,
                            target,
                            crate::admin::signal_impact_summary(sig_num, count)
                        ),
                    ));
                    state.selected_pids.clear();
                    return true;
                }

                if batch.is_empty() {
                    match crate::sys::ffi::send_signal(pid, sig_num) {
                        Ok(()) => {
                            crate::admin::record_audit(
                                "signal",
                                &pid.to_string(),
                                &format!("sig={} ({})", sig_num, sig_name),
                                "ok",
                                false,
                            );
                        }
                        Err(err) => {
                            crate::admin::record_audit(
                                "signal",
                                &pid.to_string(),
                                &format!("sig={} ({})", sig_num, sig_name),
                                &err,
                                false,
                            );
                            if !state.has_sudo && crate::admin::is_permission_error(&err) {
                                state.pending_sudo_prompt =
                                    Some(format!("Send {} to PID {}", sig_name, pid));
                            } else {
                                state.service_status_modal =
                                    Some(("Signal Failed".to_string(), err));
                            }
                        }
                    }
                } else {
                    let mut errs = Vec::new();
                    let mut ok_count = 0usize;
                    for target_pid in &batch {
                        match crate::sys::ffi::send_signal(*target_pid, sig_num) {
                            Ok(()) => ok_count += 1,
                            Err(err) => errs.push(format!("PID {}: {}", target_pid, err)),
                        }
                    }
                    crate::admin::record_audit(
                        "signal_batch",
                        &format!("{} pids", batch.len()),
                        &format!("sig={} ok={} err={}", sig_num, ok_count, errs.len()),
                        if errs.is_empty() { "ok" } else { "partial" },
                        false,
                    );
                    state.selected_pids.clear();
                    if !errs.is_empty() {
                        if !state.has_sudo
                            && errs.iter().any(|e| crate::admin::is_permission_error(e))
                        {
                            state.pending_sudo_prompt = Some(format!(
                                "Send {} to {} selected processes",
                                sig_name,
                                batch.len()
                            ));
                        } else {
                            state.service_status_modal =
                                Some(("Batch Signal Errors".to_string(), errs.join("\n")));
                        }
                    }
                }
                return true;
            }
            _ => {
                return true;
            }
        }
    }
    false
}

pub(crate) fn handle_affinity_modal_key(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> bool {
    if let Some((pid, _name, ref mut mask, ref mut cursor)) = state.affinity_modal.as_mut() {
        let pid = *pid;
        let len = mask.len().max(1);
        match key.code {
            KeyCode::Left | KeyCode::Char('h') => {
                *cursor = if *cursor == 0 { len - 1 } else { *cursor - 1 };
                return true;
            }
            KeyCode::Right | KeyCode::Char('l') => {
                *cursor = (*cursor + 1) % len;
                return true;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                *cursor = cursor.saturating_sub(8);
                return true;
            }
            KeyCode::Down | KeyCode::Char('j') => {
                *cursor = (*cursor + 8).min(len - 1);
                return true;
            }
            KeyCode::Char(' ') => {
                if let Some(slot) = mask.get_mut(*cursor) {
                    *slot = !*slot;
                }
                return true;
            }
            KeyCode::Char('a') | KeyCode::Char('A') => {
                let all_on = mask.iter().all(|&b| b);
                for slot in mask.iter_mut() {
                    *slot = !all_on;
                }
                return true;
            }
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') => {
                state.affinity_modal = None;
                return true;
            }
            KeyCode::Enter => {
                let selected_cpus: Vec<usize> = mask
                    .iter()
                    .enumerate()
                    .filter_map(|(i, &on)| if on { Some(i) } else { None })
                    .collect();
                state.affinity_modal = None;
                let cpus_str = selected_cpus
                    .iter()
                    .map(|c| c.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                if state.dry_run {
                    crate::admin::record_audit(
                        "affinity",
                        &pid.to_string(),
                        &format!("cpus={}", cpus_str),
                        "simulated",
                        true,
                    );
                    state.service_status_modal = Some((
                        "[DRY-RUN] CPU Affinity Preview".to_string(),
                        format!("Would pin PID {} to CPU(s): [{}].", pid, cpus_str),
                    ));
                    return true;
                }
                match crate::sys::ffi::set_cpu_affinity(pid, &selected_cpus) {
                    Ok(()) => crate::admin::record_audit(
                        "affinity",
                        &pid.to_string(),
                        &format!("cpus={}", cpus_str),
                        "ok",
                        false,
                    ),
                    Err(err) => {
                        crate::admin::record_audit(
                            "affinity",
                            &pid.to_string(),
                            &format!("cpus={}", cpus_str),
                            &err,
                            false,
                        );
                        if !state.has_sudo && crate::admin::is_permission_error(&err) {
                            state.pending_sudo_prompt =
                                Some(format!("Set CPU affinity for PID {}", pid));
                        } else {
                            state.service_status_modal =
                                Some(("CPU Affinity Failed".to_string(), err));
                        }
                    }
                }
                return true;
            }
            _ => return true,
        }
    }
    false
}

pub(crate) fn handle_ioprio_modal_key(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> bool {
    if let Some((pid, _name, ref mut sel_idx)) = state.ioprio_modal.as_mut() {
        let pid = *pid;
        let count = crate::types::IO_PRIORITY_PRESETS.len();
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => {
                *sel_idx = if *sel_idx == 0 {
                    count - 1
                } else {
                    *sel_idx - 1
                };
                return true;
            }
            KeyCode::Down | KeyCode::Char('j') => {
                *sel_idx = (*sel_idx + 1) % count;
                return true;
            }
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') => {
                state.ioprio_modal = None;
                return true;
            }
            KeyCode::Enter => {
                let preset = &crate::types::IO_PRIORITY_PRESETS[*sel_idx];
                state.ioprio_modal = None;
                let detail = format!("class={} level={}", preset.class, preset.level);
                if state.dry_run {
                    crate::admin::record_audit(
                        "ioprio",
                        &pid.to_string(),
                        &detail,
                        "simulated",
                        true,
                    );
                    state.service_status_modal = Some((
                        "[DRY-RUN] I/O Priority Preview".to_string(),
                        format!(
                            "Would set I/O priority of PID {} to {} ({}).",
                            pid, preset.label, preset.desc
                        ),
                    ));
                    return true;
                }
                match crate::sys::ffi::set_io_priority(pid, preset.class, preset.level) {
                    Ok(()) => {
                        crate::admin::record_audit("ioprio", &pid.to_string(), &detail, "ok", false)
                    }
                    Err(err) => {
                        crate::admin::record_audit(
                            "ioprio",
                            &pid.to_string(),
                            &detail,
                            &err,
                            false,
                        );
                        if !state.has_sudo && crate::admin::is_permission_error(&err) {
                            state.pending_sudo_prompt =
                                Some(format!("Set I/O priority for PID {}", pid));
                        } else {
                            state.service_status_modal =
                                Some(("I/O Priority Failed".to_string(), err));
                        }
                    }
                }
                return true;
            }
            _ => return true,
        }
    }
    false
}

pub(crate) fn handle_sudo_prompt_modal_key(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    state.pending_sudo_prompt.as_ref()?;
    match key.code {
        KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
            if let Some(reason) = state.pending_sudo_prompt.take() {
                crate::admin::record_audit("sudo_reexec", "puls", &reason, "requested", false);
                state.sudo_reexec_requested = true;
            }
            Some(true)
        }
        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc | KeyCode::Char('q') => {
            state.pending_sudo_prompt = None;
            Some(false)
        }
        _ => Some(false),
    }
}

pub(crate) fn handle_bootloader_rollback_modal_key(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> bool {
    if state.pending_bootloader_rollback.is_none() {
        return false;
    }
    match key.code {
        KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
            if let Some(bak) = state.pending_bootloader_rollback.take() {
                match crate::admin::rollback_bootloader_backup(&bak, state.dry_run) {
                    Ok(msg) => {
                        crate::admin::record_audit(
                            "bootloader_rollback",
                            &bak.original_path,
                            &bak.backup_path,
                            if state.dry_run { "simulated" } else { "ok" },
                            state.dry_run,
                        );
                        if !state.dry_run {
                            let sys_mgr = system_service::SystemManager::new();
                            state.config_items = sys_mgr.get_grub_config();
                        }
                        let title = if state.dry_run {
                            "[DRY-RUN] Rollback Preview"
                        } else {
                            "Bootloader Rollback Complete"
                        };
                        state.service_status_modal = Some((title.to_string(), msg));
                    }
                    Err(err) => {
                        crate::admin::record_audit(
                            "bootloader_rollback",
                            &bak.original_path,
                            &bak.backup_path,
                            &err,
                            state.dry_run,
                        );
                        if !state.has_sudo && crate::admin::is_permission_error(&err) {
                            state.pending_sudo_prompt =
                                Some(format!("Roll back {}", bak.original_path));
                        } else {
                            state.service_status_modal = Some(("Rollback Failed".to_string(), err));
                        }
                    }
                }
            }
            true
        }
        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc | KeyCode::Char('q') => {
            state.pending_bootloader_rollback = None;
            true
        }
        _ => true,
    }
}
