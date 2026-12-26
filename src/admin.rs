use crate::types::{AppState, Pid};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UndoEntry {
    Renice {
        pid: Pid,
        name: String,
        old_nice: i32,
        new_nice: i32,
    },
    ReniceBatch {
        entries: Vec<(Pid, String, i32, i32)>,
    },
    Sysctl {
        changes: Vec<(String, String, String)>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BootloaderBackup {
    pub original_path: String,
    pub backup_path: String,
    pub timestamp: String,
}

pub fn get_audit_log_path() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_STATE_HOME") {
        let trimmed = xdg.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed).join("puls").join("actions.log");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let trimmed = home.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed)
                .join(".local")
                .join("state")
                .join("puls")
                .join("actions.log");
        }
    }
    PathBuf::from("/tmp/puls-actions.log")
}

fn sanitize_audit_field(s: &str) -> String {
    s.replace(['\r', '\n', '\t'], " ").trim().to_string()
}

pub fn format_audit_line(
    action: &str,
    target: &str,
    detail: &str,
    outcome: &str,
    dry_run: bool,
) -> String {
    let ts = crate::utils::current_formatted_time("%Y-%m-%d %H:%M:%S");
    let mode = if dry_run { "DRY-RUN" } else { "LIVE" };
    let uid = crate::utils::get_current_uid();
    format!(
        "[{}] [{}] uid={} action={} target={} outcome={} detail={}\n",
        ts,
        mode,
        uid,
        sanitize_audit_field(action),
        sanitize_audit_field(target),
        sanitize_audit_field(outcome),
        sanitize_audit_field(detail)
    )
}

pub fn record_audit_to(
    path: &Path,
    action: &str,
    target: &str,
    detail: &str,
    outcome: &str,
    dry_run: bool,
) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed creating audit dir {}: {}", parent.display(), e))?;
        }
    }
    let line = format_audit_line(action, target, detail, outcome, dry_run);
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| format!("Failed opening audit log {}: {}", path.display(), e))?;
    file.write_all(line.as_bytes())
        .map_err(|e| format!("Failed writing audit log {}: {}", path.display(), e))
}

pub fn record_audit(action: &str, target: &str, detail: &str, outcome: &str, dry_run: bool) {
    let path = get_audit_log_path();
    if let Err(e) = record_audit_to(&path, action, target, detail, outcome, dry_run) {
        crate::puls_warn!("{}", e);
    }
}

pub fn signal_impact_summary(sig_num: i32, target_count: usize) -> String {
    let count_str = if target_count > 1 {
        format!("{} processes", target_count)
    } else {
        "1 process".to_string()
    };
    let effect = match sig_num {
        9 => "Forces immediate termination; unsaved state and locks cannot be cleaned up",
        15 => "Requests graceful shutdown; process can flush state before exiting",
        1 => "Requests reload or hangup; daemons typically reread config",
        2 => "Interrupts foreground execution (equivalent to Ctrl+C)",
        19 => "Freezes execution immediately until SIGCONT is received",
        18 => "Resumes a stopped process",
        _ => "Delivers a POSIX signal to the selected target(s)",
    };
    format!("Affects {}: {}.", count_str, effect)
}

pub fn service_impact_summary(action: &str, service_name: &str, user_scope: bool) -> String {
    let scope = if user_scope {
        "user session"
    } else {
        "system-wide"
    };
    match action.to_lowercase().as_str() {
        "start" => format!("Starts {} service '{}' immediately.", scope, service_name),
        "stop" => format!(
            "Stops {} service '{}'; dependent units or connections may drop.",
            scope, service_name
        ),
        "restart" => format!(
            "Restarts {} service '{}'; brief downtime and dropped connections possible.",
            scope, service_name
        ),
        "enable" => format!(
            "Enables {} service '{}' to start automatically on boot/login.",
            scope, service_name
        ),
        "disable" => format!(
            "Disables {} service '{}' from starting automatically on boot/login.",
            scope, service_name
        ),
        _ => format!("Runs '{}' on {} service '{}'.", action, scope, service_name),
    }
}

pub fn container_impact_summary(action: &str, name: &str, id: &str) -> String {
    let short_id = if id.len() > 12 { &id[..12] } else { id };
    match action.to_lowercase().as_str() {
        "start" => format!("Starts container '{}' ({}).", name, short_id),
        "stop" => format!(
            "Stops container '{}' ({}); active workloads and sockets will terminate.",
            name, short_id
        ),
        "restart" => format!(
            "Restarts container '{}' ({}); ephemeral in-memory state will reset.",
            name, short_id
        ),
        "pause" => format!(
            "Freezes all processes inside container '{}' ({}).",
            name, short_id
        ),
        "unpause" => format!(
            "Resumes all processes inside container '{}' ({}).",
            name, short_id
        ),
        _ => format!("Runs '{}' on container '{}' ({}).", action, name, short_id),
    }
}

pub fn config_commit_impact_summary(boot_count: usize, sysctl_count: usize) -> String {
    match (boot_count, sysctl_count) {
        (b, s) if b > 0 && s > 0 => format!(
            "Backs up and updates {} bootloader/system setting(s) (boot-critical) and {} live kernel sysctl parameter(s).",
            b, s
        ),
        (b, 0) => format!(
            "Backs up bootloader config and updates {} boot/system setting(s). Misconfiguration can affect boot.",
            b
        ),
        (0, s) => format!(
            "Applies {} live kernel sysctl value(s) immediately and persists /etc/sysctl.d/99-puls.conf (undoable with Z/Ctrl+Z).",
            s
        ),
        _ => "No staged changes to commit.".to_string(),
    }
}

pub fn bootloader_rollback_impact_summary(backup: &BootloaderBackup) -> String {
    let regen = if backup.original_path == "/etc/default/grub" {
        " and regenerates GRUB config"
    } else {
        ""
    };
    format!(
        "Atomically restores '{}' from backup '{}'{}. Verify before rebooting.",
        backup.original_path, backup.backup_path, regen
    )
}

pub fn is_permission_error(err: &str) -> bool {
    let lower = err.to_ascii_lowercase();
    lower.contains("operation not permitted")
        || lower.contains("permission denied")
        || lower.contains("insufficient privileges")
        || lower.contains("root required")
        || lower.contains("eperm")
        || lower.contains("eacces")
}

pub fn push_undo(stack: &mut Vec<UndoEntry>, entry: UndoEntry) {
    stack.push(entry);
    if stack.len() > 100 {
        let excess = stack.len() - 100;
        stack.drain(0..excess);
    }
}

pub fn perform_undo(state: &mut AppState) {
    let Some(entry) = state.undo_stack.pop() else {
        state.service_status_modal = Some((
            "Undo".to_string(),
            "Nothing to undo in this session (supports sysctl and renice changes).".to_string(),
        ));
        return;
    };

    match entry {
        UndoEntry::Renice {
            pid,
            name,
            old_nice,
            new_nice,
        } => {
            let detail = format!("{} -> {}", new_nice, old_nice);
            if state.dry_run {
                record_audit(
                    "undo_renice",
                    &format!("{} ({})", name, pid),
                    &detail,
                    "simulated",
                    true,
                );
                state.service_status_modal = Some((
                    "[DRY-RUN] Undo Renice".to_string(),
                    format!(
                        "Would restore nice priority of {} (PID {}) from {} back to {}.",
                        name, pid, new_nice, old_nice
                    ),
                ));
                return;
            }
            match crate::sys::ffi::set_process_nice(pid, old_nice) {
                Ok(()) => {
                    let pid_str = pid.to_string();
                    if let Some(p) = state
                        .dynamic_data
                        .processes
                        .iter_mut()
                        .find(|p| p.pid == pid_str)
                    {
                        p.nice = old_nice;
                    }
                    record_audit(
                        "undo_renice",
                        &format!("{} ({})", name, pid),
                        &detail,
                        "ok",
                        false,
                    );
                    state.service_status_modal = Some((
                        "Undo Complete".to_string(),
                        format!(
                            "Restored nice priority of {} (PID {}) from {} back to {}.",
                            name, pid, new_nice, old_nice
                        ),
                    ));
                }
                Err(err) => {
                    record_audit(
                        "undo_renice",
                        &format!("{} ({})", name, pid),
                        &detail,
                        &err,
                        false,
                    );
                    if !state.has_sudo && is_permission_error(&err) {
                        state.pending_sudo_prompt = Some(format!(
                            "Undo renice on {} (PID {}) back to {}",
                            name, pid, old_nice
                        ));
                    } else {
                        state.service_status_modal = Some(("Undo Renice Failed".to_string(), err));
                    }
                }
            }
        }
        UndoEntry::ReniceBatch { entries } => {
            let detail = format!("{} processes", entries.len());
            if state.dry_run {
                let preview: Vec<String> = entries
                    .iter()
                    .map(|(pid, name, old_n, new_n)| {
                        format!("  - {} (PID {}): {} -> {}", name, pid, new_n, old_n)
                    })
                    .collect();
                record_audit("undo_renice_batch", "batch", &detail, "simulated", true);
                state.service_status_modal = Some((
                    "[DRY-RUN] Undo Batch Renice".to_string(),
                    format!("Would restore nice values:\n{}", preview.join("\n")),
                ));
                return;
            }
            let mut errs = Vec::new();
            let mut restored = 0usize;
            for (pid, name, old_nice, _new_nice) in &entries {
                match crate::sys::ffi::set_process_nice(*pid, *old_nice) {
                    Ok(()) => {
                        restored += 1;
                        let pid_str = pid.to_string();
                        if let Some(p) = state
                            .dynamic_data
                            .processes
                            .iter_mut()
                            .find(|p| p.pid == pid_str)
                        {
                            p.nice = *old_nice;
                        }
                    }
                    Err(e) => errs.push(format!("{} ({}): {}", name, pid, e)),
                }
            }
            let outcome = if errs.is_empty() {
                "ok".to_string()
            } else {
                format!("partial ({} errors)", errs.len())
            };
            record_audit("undo_renice_batch", "batch", &detail, &outcome, false);
            if errs.is_empty() {
                state.service_status_modal = Some((
                    "Undo Complete".to_string(),
                    format!("Restored nice priority for {} process(es).", restored),
                ));
            } else if !state.has_sudo && errs.iter().any(|e| is_permission_error(e)) {
                state.pending_sudo_prompt =
                    Some("Undo batch renice on protected processes".to_string());
            } else {
                state.service_status_modal =
                    Some(("Undo Batch Renice Errors".to_string(), errs.join("\n")));
            }
        }
        UndoEntry::Sysctl { changes } => {
            let pairs: Vec<(String, String)> = changes
                .iter()
                .map(|(k, old_v, _)| (k.clone(), old_v.clone()))
                .collect();
            let detail = changes
                .iter()
                .map(|(k, old_v, new_v)| format!("{}: {} -> {}", k, new_v, old_v))
                .collect::<Vec<_>>()
                .join("; ");
            if state.dry_run {
                record_audit("undo_sysctl", "sysctl", &detail, "simulated", true);
                state.service_status_modal = Some((
                    "[DRY-RUN] Undo sysctl".to_string(),
                    format!(
                        "Would restore {} sysctl parameter(s):\n{}",
                        changes.len(),
                        detail
                    ),
                ));
                return;
            }
            let sys_mgr = crate::system_service::SystemManager::new();
            match sys_mgr.apply_sysctl_changes(&pairs) {
                Ok(msg) => {
                    for (k, old_v, _) in &changes {
                        if let Some(item) = state.sysctl_items.iter_mut().find(|i| &i.key == k) {
                            item.value = old_v.clone();
                            item.original_value = old_v.clone();
                        }
                    }
                    record_audit("undo_sysctl", "sysctl", &detail, "ok", false);
                    state.service_status_modal = Some(("Undo sysctl Complete".to_string(), msg));
                }
                Err(err) => {
                    record_audit("undo_sysctl", "sysctl", &detail, &err, false);
                    if !state.has_sudo && is_permission_error(&err) {
                        state.pending_sudo_prompt = Some("Undo kernel sysctl changes".to_string());
                    } else {
                        state.service_status_modal = Some(("Undo sysctl Failed".to_string(), err));
                    }
                }
            }
        }
    }
}

pub fn backup_file_before_commit(
    target: &Path,
    backup_dir: Option<&Path>,
) -> Result<BootloaderBackup, String> {
    let timestamp = crate::utils::current_formatted_time("%Y%m%d_%H%M%S");
    let backup_path = match backup_dir {
        Some(dir) => {
            fs::create_dir_all(dir)
                .map_err(|e| format!("Failed creating backup dir {}: {}", dir.display(), e))?;
            let fname = target
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("bootloader");
            dir.join(format!("{}.bak.{}", fname, timestamp))
        }
        None => PathBuf::from(format!("{}.bak.{}", target.display(), timestamp)),
    };
    fs::copy(target, &backup_path).map_err(|e| {
        format!(
            "Failed to back up {} to {}: {}",
            target.display(),
            backup_path.display(),
            e
        )
    })?;
    Ok(BootloaderBackup {
        original_path: target.to_string_lossy().to_string(),
        backup_path: backup_path.to_string_lossy().to_string(),
        timestamp,
    })
}

pub fn find_latest_bootloader_backups() -> Vec<BootloaderBackup> {
    let candidates = [
        "/etc/default/grub",
        "/etc/kernel/cmdline",
        "/boot/loader/loader.conf",
        "/boot/efi/loader/loader.conf",
        "/efi/loader/loader.conf",
    ];
    let mut found = Vec::new();
    for orig in candidates {
        let orig_path = Path::new(orig);
        let Some(parent) = orig_path.parent() else {
            continue;
        };
        let Some(fname) = orig_path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let prefix = format!("{}.bak.", fname);
        let Ok(entries) = fs::read_dir(parent) else {
            continue;
        };
        for entry in entries.flatten() {
            let entry_name = entry.file_name().to_string_lossy().to_string();
            if let Some(ts) = entry_name.strip_prefix(&prefix) {
                found.push(BootloaderBackup {
                    original_path: orig.to_string(),
                    backup_path: entry.path().to_string_lossy().to_string(),
                    timestamp: ts.to_string(),
                });
            }
        }
    }
    found.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    found
}

pub fn rollback_bootloader_backup(
    backup: &BootloaderBackup,
    dry_run: bool,
) -> Result<String, String> {
    if dry_run {
        return Ok(format!(
            "[DRY-RUN] Would restore '{}' from '{}' (no files modified).",
            backup.original_path, backup.backup_path
        ));
    }
    let bytes = fs::read(&backup.backup_path)
        .map_err(|e| format!("Failed reading backup {}: {}", backup.backup_path, e))?;
    crate::sys::ffi::atomic_write_file(Path::new(&backup.original_path), &bytes)
        .map_err(|e| format!("Failed restoring {}: {}", backup.original_path, e))?;
    let mut msg = format!(
        "[+] Restored '{}' from '{}'.\n",
        backup.original_path, backup.backup_path
    );
    if backup.original_path == "/etc/default/grub" {
        if let Ok(out) = Command::new("update-grub").output() {
            msg.push_str(&format!(
                "[+] update-grub exit {}: {}\n",
                out.status,
                String::from_utf8_lossy(&out.stdout).trim()
            ));
        } else if let Ok(out) = Command::new("grub-mkconfig")
            .args(["-o", "/boot/grub/grub.cfg"])
            .output()
        {
            msg.push_str(&format!("[+] grub-mkconfig exit {}\n", out.status));
        } else if let Ok(out) = Command::new("grub2-mkconfig")
            .args(["-o", "/boot/grub2/grub.cfg"])
            .output()
        {
            msg.push_str(&format!("[+] grub2-mkconfig exit {}\n", out.status));
        }
    }
    Ok(msg)
}

pub fn build_sudo_reexec_args(exe: &Path, args: &[String]) -> (String, Vec<String>) {
    let mut full = Vec::with_capacity(args.len() + 1);
    full.push(exe.to_string_lossy().to_string());
    full.extend(args.iter().cloned());
    ("sudo".to_string(), full)
}

pub fn reexec_with_sudo() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("current_exe failed: {}", e))?;
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (bin, full_args) = build_sudo_reexec_args(&exe, &args);
    let err = Command::new(bin).args(full_args).exec();
    Err(format!("sudo exec failed: {}", err))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audit_log_write_and_sanitization() {
        let dir = std::env::temp_dir().join(format!("puls_audit_test_{}", std::process::id()));
        let log_path = dir.join("actions.log");
        let _ = fs::remove_dir_all(&dir);

        record_audit_to(&log_path, "kill\nline", "pid\t42", "sig=15\r\n", "ok", true).unwrap();
        record_audit_to(&log_path, "renice", "pid 7", "0 -> 5", "ok", false).unwrap();

        let content = fs::read_to_string(&log_path).unwrap();
        let lines: Vec<&str> = content.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("[DRY-RUN]"));
        assert!(lines[0].contains("uid="));
        assert!(lines[0].contains("action=kill line"));
        assert!(lines[0].contains("target=pid 42"));
        assert!(lines[1].contains("[LIVE]"));
        assert!(lines[1].contains("action=renice"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_bootloader_backup_and_rollback_dry_run_and_live() {
        let dir = std::env::temp_dir().join(format!("puls_boot_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let cfg = dir.join("loader.conf");
        fs::write(&cfg, "timeout 3\n").unwrap();

        let bak = backup_file_before_commit(&cfg, Some(&dir)).unwrap();
        assert!(Path::new(&bak.backup_path).exists());

        fs::write(&cfg, "timeout 99\n").unwrap();
        let dry_msg = rollback_bootloader_backup(&bak, true).unwrap();
        assert!(dry_msg.contains("[DRY-RUN]"));
        assert_eq!(fs::read_to_string(&cfg).unwrap(), "timeout 99\n");

        let live_msg = rollback_bootloader_backup(&bak, false).unwrap();
        assert!(live_msg.contains("Restored"));
        assert_eq!(fs::read_to_string(&cfg).unwrap(), "timeout 3\n");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_undo_stack_renice_and_sysctl_dry_run() {
        let mut state = AppState {
            dry_run: true,
            ..Default::default()
        };
        push_undo(
            &mut state.undo_stack,
            UndoEntry::Renice {
                pid: Pid::from(123u32),
                name: "demo".to_string(),
                old_nice: 0,
                new_nice: 5,
            },
        );
        perform_undo(&mut state);
        assert!(state.undo_stack.is_empty());
        let (title, body) = state.service_status_modal.as_ref().unwrap();
        assert!(title.contains("[DRY-RUN]"));
        assert!(body.contains("back to 0"));

        push_undo(
            &mut state.undo_stack,
            UndoEntry::Sysctl {
                changes: vec![(
                    "vm.swappiness".to_string(),
                    "60".to_string(),
                    "10".to_string(),
                )],
            },
        );
        perform_undo(&mut state);
        assert!(state.undo_stack.is_empty());
        let (title, body) = state.service_status_modal.as_ref().unwrap();
        assert!(title.contains("[DRY-RUN]"));
        assert!(body.contains("vm.swappiness"));

        perform_undo(&mut state);
        assert!(state
            .service_status_modal
            .as_ref()
            .unwrap()
            .1
            .contains("Nothing to undo"));
    }

    #[test]
    fn test_impact_summaries_and_sudo_args() {
        assert!(signal_impact_summary(9, 2).contains("2 processes"));
        assert!(service_impact_summary("stop", "sshd", false).contains("system-wide"));
        assert!(
            container_impact_summary("restart", "web", "abcdef123456789").contains("abcdef123456")
        );
        assert!(config_commit_impact_summary(1, 2).contains("bootloader"));
        let bak = BootloaderBackup {
            original_path: "/etc/default/grub".to_string(),
            backup_path: "/etc/default/grub.bak.1".to_string(),
            timestamp: "1".to_string(),
        };
        assert!(bootloader_rollback_impact_summary(&bak).contains("GRUB"));
        assert!(is_permission_error("Operation not permitted"));
        assert!(is_permission_error(
            "Insufficient privileges (root required)"
        ));
        assert!(!is_permission_error("No such process"));

        let (bin, args) = build_sudo_reexec_args(
            Path::new("/usr/bin/puls"),
            &["--refresh".to_string(), "500".to_string()],
        );
        assert_eq!(bin, "sudo");
        assert_eq!(args, vec!["/usr/bin/puls", "--refresh", "500"]);
    }
}
