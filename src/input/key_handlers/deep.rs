use super::*;

pub(crate) fn handle_deep_keys(
    state: &mut AppState,
    key: crate::term::event::KeyEvent,
) -> Option<bool> {
    match key.code {
        KeyCode::Left if state.active_tab == 4 => {
            state.disks_subtab = (state.disks_subtab + 2) % 3;
            state.disks_detail_scroll = 0;
        }
        KeyCode::Right if state.active_tab == 4 => {
            state.disks_subtab = (state.disks_subtab + 1) % 3;
            state.disks_detail_scroll = 0;
        }
        KeyCode::Down if state.active_tab == 4 && state.disks_subtab != 0 => {
            state.disks_detail_scroll = state.disks_detail_scroll.saturating_add(1);
        }
        KeyCode::Up if state.active_tab == 4 && state.disks_subtab != 0 => {
            state.disks_detail_scroll = state.disks_detail_scroll.saturating_sub(1);
        }
        KeyCode::PageDown if state.active_tab == 4 && state.disks_subtab != 0 => {
            state.disks_detail_scroll = state.disks_detail_scroll.saturating_add(10);
        }
        KeyCode::PageUp if state.active_tab == 4 && state.disks_subtab != 0 => {
            state.disks_detail_scroll = state.disks_detail_scroll.saturating_sub(10);
        }

        KeyCode::Left if state.active_tab == 7 => {
            state.system_subtab = (state.system_subtab + 2) % 3;
            state.system_detail_scroll = 0;
        }
        KeyCode::Right if state.active_tab == 7 => {
            state.system_subtab = (state.system_subtab + 1) % 3;
            state.system_detail_scroll = 0;
        }
        KeyCode::Char('f') if state.active_tab == 7 && state.system_subtab == 1 => {
            state.dmesg_level_filter = (state.dmesg_level_filter + 1) % 4;
            state.system_detail_scroll = 0;
        }
        KeyCode::Down if state.active_tab == 7 && state.system_subtab != 0 => {
            state.system_detail_scroll = state.system_detail_scroll.saturating_add(1);
        }
        KeyCode::Up if state.active_tab == 7 && state.system_subtab != 0 => {
            state.system_detail_scroll = state.system_detail_scroll.saturating_sub(1);
        }
        KeyCode::PageDown if state.active_tab == 7 && state.system_subtab != 0 => {
            state.system_detail_scroll = state.system_detail_scroll.saturating_add(10);
        }
        KeyCode::PageUp if state.active_tab == 7 && state.system_subtab != 0 => {
            state.system_detail_scroll = state.system_detail_scroll.saturating_sub(10);
        }

        KeyCode::Left
            if state.active_tab == 11
                && state.pending_container_action.is_none()
                && state.viewing_container_logs.is_none() =>
        {
            state.containers_subtab = (state.containers_subtab + 2) % 3;
            state.containers_detail_scroll = 0;
        }
        KeyCode::Right
            if state.active_tab == 11
                && state.pending_container_action.is_none()
                && state.viewing_container_logs.is_none() =>
        {
            state.containers_subtab = (state.containers_subtab + 1) % 3;
            state.containers_detail_scroll = 0;
        }

        KeyCode::Left if state.active_tab == 12 => {
            state.sensors_subtab = (state.sensors_subtab + 1) % 2;
            state.sensors_detail_scroll = 0;
        }
        KeyCode::Right if state.active_tab == 12 => {
            state.sensors_subtab = (state.sensors_subtab + 1) % 2;
            state.sensors_detail_scroll = 0;
        }
        KeyCode::Down if state.active_tab == 12 && state.sensors_subtab == 1 => {
            state.sensors_detail_scroll = state.sensors_detail_scroll.saturating_add(1);
        }
        KeyCode::Up if state.active_tab == 12 && state.sensors_subtab == 1 => {
            state.sensors_detail_scroll = state.sensors_detail_scroll.saturating_sub(1);
        }
        KeyCode::PageDown if state.active_tab == 12 && state.sensors_subtab == 1 => {
            state.sensors_detail_scroll = state.sensors_detail_scroll.saturating_add(10);
        }
        KeyCode::PageUp if state.active_tab == 12 && state.sensors_subtab == 1 => {
            state.sensors_detail_scroll = state.sensors_detail_scroll.saturating_sub(10);
        }

        KeyCode::Down if state.active_tab == 13 => {
            let max_s = state.dynamic_data.deep.cgroups.len().saturating_sub(1);
            state.cgroups_scroll = (state.cgroups_scroll + 1).min(max_s);
        }
        KeyCode::Up if state.active_tab == 13 => {
            state.cgroups_scroll = state.cgroups_scroll.saturating_sub(1);
        }
        KeyCode::PageDown if state.active_tab == 13 => {
            let max_s = state.dynamic_data.deep.cgroups.len().saturating_sub(1);
            state.cgroups_scroll = (state.cgroups_scroll + 15).min(max_s);
        }
        KeyCode::PageUp if state.active_tab == 13 => {
            state.cgroups_scroll = state.cgroups_scroll.saturating_sub(15);
        }
        KeyCode::Home if state.active_tab == 13 => {
            state.cgroups_scroll = 0;
        }
        KeyCode::End if state.active_tab == 13 => {
            state.cgroups_scroll = state.dynamic_data.deep.cgroups.len().saturating_sub(1);
        }

        _ => return None,
    }
    Some(false)
}
