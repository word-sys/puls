use std::collections::HashMap;

use crate::term::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum KeyAction {
    Quit,
    CommandPalette,
    HelpOverlay,
    AlertsPanel,
    Settings,
    Pause,
    ExportSnapshot,
    CycleTheme,
    CycleLanguage,
    ToggleTree,
    ToggleCompact,
    ToggleSystemProcs,
    Filter,
    SaveFilter,
    CycleSavedFilter,
    ProcessKill,
    ProcessAffinity,
    ProcessIoprio,
    ProcessPin,
    ProcessMultiSelect,
    ReniceUp,
    ReniceDown,
    ServicePin,
}

impl KeyAction {
    pub fn config_name(self) -> &'static str {
        match self {
            KeyAction::Quit => "quit",
            KeyAction::CommandPalette => "command_palette",
            KeyAction::HelpOverlay => "help",
            KeyAction::AlertsPanel => "alerts",
            KeyAction::Settings => "settings",
            KeyAction::Pause => "pause",
            KeyAction::ExportSnapshot => "export_snapshot",
            KeyAction::CycleTheme => "cycle_theme",
            KeyAction::CycleLanguage => "cycle_language",
            KeyAction::ToggleTree => "toggle_tree",
            KeyAction::ToggleCompact => "toggle_compact",
            KeyAction::ToggleSystemProcs => "toggle_system_procs",
            KeyAction::Filter => "filter",
            KeyAction::SaveFilter => "save_filter",
            KeyAction::CycleSavedFilter => "cycle_saved_filter",
            KeyAction::ProcessKill => "process_kill",
            KeyAction::ProcessAffinity => "process_affinity",
            KeyAction::ProcessIoprio => "process_ioprio",
            KeyAction::ProcessPin => "process_pin",
            KeyAction::ProcessMultiSelect => "process_multi_select",
            KeyAction::ReniceUp => "renice_up",
            KeyAction::ReniceDown => "renice_down",
            KeyAction::ServicePin => "service_pin",
        }
    }

    pub fn from_config_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "quit" => Some(KeyAction::Quit),
            "command_palette" | "palette" => Some(KeyAction::CommandPalette),
            "help" | "help_overlay" => Some(KeyAction::HelpOverlay),
            "alerts" | "alerts_panel" => Some(KeyAction::AlertsPanel),
            "settings" => Some(KeyAction::Settings),
            "pause" => Some(KeyAction::Pause),
            "export_snapshot" | "export" => Some(KeyAction::ExportSnapshot),
            "cycle_theme" | "theme" => Some(KeyAction::CycleTheme),
            "cycle_language" | "language" => Some(KeyAction::CycleLanguage),
            "toggle_tree" | "tree" => Some(KeyAction::ToggleTree),
            "toggle_compact" | "compact" => Some(KeyAction::ToggleCompact),
            "toggle_system_procs" | "system_procs" => Some(KeyAction::ToggleSystemProcs),
            "filter" => Some(KeyAction::Filter),
            "save_filter" => Some(KeyAction::SaveFilter),
            "cycle_saved_filter" => Some(KeyAction::CycleSavedFilter),
            "process_kill" | "kill" => Some(KeyAction::ProcessKill),
            "process_affinity" | "affinity" => Some(KeyAction::ProcessAffinity),
            "process_ioprio" | "ioprio" => Some(KeyAction::ProcessIoprio),
            "process_pin" | "pin_process" => Some(KeyAction::ProcessPin),
            "process_multi_select" | "multi_select" => Some(KeyAction::ProcessMultiSelect),
            "renice_up" => Some(KeyAction::ReniceUp),
            "renice_down" => Some(KeyAction::ReniceDown),
            "service_pin" | "pin_service" => Some(KeyAction::ServicePin),
            _ => None,
        }
    }

    pub fn all() -> &'static [KeyAction] {
        &[
            KeyAction::Quit,
            KeyAction::CommandPalette,
            KeyAction::HelpOverlay,
            KeyAction::AlertsPanel,
            KeyAction::Settings,
            KeyAction::Pause,
            KeyAction::ExportSnapshot,
            KeyAction::CycleTheme,
            KeyAction::CycleLanguage,
            KeyAction::ToggleTree,
            KeyAction::ToggleCompact,
            KeyAction::ToggleSystemProcs,
            KeyAction::Filter,
            KeyAction::SaveFilter,
            KeyAction::CycleSavedFilter,
            KeyAction::ProcessKill,
            KeyAction::ProcessAffinity,
            KeyAction::ProcessIoprio,
            KeyAction::ProcessPin,
            KeyAction::ProcessMultiSelect,
            KeyAction::ReniceUp,
            KeyAction::ReniceDown,
            KeyAction::ServicePin,
        ]
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct KeyBinding {
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
}

impl KeyBinding {
    pub fn plain(code: KeyCode) -> Self {
        Self {
            code,
            modifiers: KeyModifiers::NONE,
        }
    }

    pub fn ctrl(ch: char) -> Self {
        Self {
            code: KeyCode::Char(ch.to_ascii_lowercase()),
            modifiers: KeyModifiers::CONTROL,
        }
    }

    pub fn matches(&self, key: KeyEvent) -> bool {
        if self.code == key.code && self.modifiers == key.modifiers {
            return true;
        }
        if let (KeyCode::Char(a), KeyCode::Char(b)) = (self.code, key.code) {
            if self.modifiers.contains(KeyModifiers::CONTROL)
                && key.modifiers.contains(KeyModifiers::CONTROL)
            {
                return a.eq_ignore_ascii_case(&b);
            }
        }
        false
    }
}

pub fn parse_key_binding(spec: &str) -> Option<KeyBinding> {
    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return None;
    }

    if trimmed == "+" {
        return Some(KeyBinding::plain(KeyCode::Char('+')));
    }

    let mut ctrl = false;
    let mut alt = false;
    let parts: Vec<&str> = if let Some(prefix) = trimmed.strip_suffix("++") {
        let mut p: Vec<&str> = if prefix.is_empty() {
            Vec::new()
        } else {
            prefix.split('+').collect()
        };
        p.push("+");
        p
    } else {
        trimmed.split('+').collect()
    };

    if parts.is_empty() {
        return None;
    }

    for &mod_part in &parts[..parts.len() - 1] {
        match mod_part.trim().to_ascii_lowercase().as_str() {
            "ctrl" | "control" | "c" => ctrl = true,
            "alt" | "meta" | "m" => alt = true,
            _ => return None,
        }
    }

    let key_part = parts[parts.len() - 1].trim();
    let code = match key_part.to_ascii_lowercase().as_str() {
        "enter" | "return" => KeyCode::Enter,
        "esc" | "escape" => KeyCode::Esc,
        "tab" => KeyCode::Tab,
        "backtab" | "shift-tab" => KeyCode::BackTab,
        "space" => KeyCode::Char(' '),
        "backspace" | "bs" => KeyCode::Backspace,
        "up" => KeyCode::Up,
        "down" => KeyCode::Down,
        "left" => KeyCode::Left,
        "right" => KeyCode::Right,
        "home" => KeyCode::Home,
        "end" => KeyCode::End,
        "pageup" | "pgup" => KeyCode::PageUp,
        "pagedown" | "pgdn" => KeyCode::PageDown,
        s if s.starts_with('f') && s.len() >= 2 && s.len() <= 3 => {
            if let Ok(n) = s[1..].parse::<u8>() {
                if (1..=12).contains(&n) {
                    KeyCode::F(n)
                } else {
                    return None;
                }
            } else {
                return None;
            }
        }
        _ => {
            let mut chars = key_part.chars();
            let ch = chars.next()?;
            if chars.next().is_some() {
                return None;
            }
            if ctrl {
                KeyCode::Char(ch.to_ascii_lowercase())
            } else {
                KeyCode::Char(ch)
            }
        }
    };

    let mut modifiers = KeyModifiers::NONE;
    if ctrl {
        modifiers = KeyModifiers::CONTROL;
    }
    if alt && !ctrl {
        modifiers = KeyModifiers::ALT;
    } else if alt {
        return None;
    }

    Some(KeyBinding { code, modifiers })
}

pub fn format_key_binding(b: &KeyBinding) -> String {
    let mut prefix = String::new();
    if b.modifiers.contains(KeyModifiers::CONTROL) {
        prefix.push_str("Ctrl+");
    }
    if b.modifiers.contains(KeyModifiers::ALT) {
        prefix.push_str("Alt+");
    }
    let key_str = match b.code {
        KeyCode::Enter => "Enter".to_string(),
        KeyCode::Esc => "Esc".to_string(),
        KeyCode::Tab => "Tab".to_string(),
        KeyCode::BackTab => "BackTab".to_string(),
        KeyCode::Backspace => "Backspace".to_string(),
        KeyCode::Up => "Up".to_string(),
        KeyCode::Down => "Down".to_string(),
        KeyCode::Left => "Left".to_string(),
        KeyCode::Right => "Right".to_string(),
        KeyCode::Home => "Home".to_string(),
        KeyCode::End => "End".to_string(),
        KeyCode::PageUp => "PageUp".to_string(),
        KeyCode::PageDown => "PageDown".to_string(),
        KeyCode::F(n) => format!("F{}", n),
        KeyCode::Char(' ') => "Space".to_string(),
        KeyCode::Char(c) if b.modifiers.contains(KeyModifiers::CONTROL) => {
            c.to_ascii_uppercase().to_string()
        }
        KeyCode::Char(c) => c.to_string(),
    };
    format!("{}{}", prefix, key_str)
}

#[derive(Clone, Debug)]
pub struct KeyMap {
    defaults: HashMap<KeyAction, Vec<KeyBinding>>,
    overrides: HashMap<KeyAction, KeyBinding>,
    pub raw_overrides: HashMap<String, String>,
}

impl Default for KeyMap {
    fn default() -> Self {
        let mut defaults = HashMap::new();
        defaults.insert(
            KeyAction::Quit,
            vec![
                KeyBinding::plain(KeyCode::Char('q')),
                KeyBinding::plain(KeyCode::Esc),
            ],
        );
        defaults.insert(
            KeyAction::CommandPalette,
            vec![KeyBinding::plain(KeyCode::Char(':')), KeyBinding::ctrl('p')],
        );
        defaults.insert(
            KeyAction::HelpOverlay,
            vec![
                KeyBinding::plain(KeyCode::Char('?')),
                KeyBinding::plain(KeyCode::F(1)),
            ],
        );
        defaults.insert(
            KeyAction::AlertsPanel,
            vec![KeyBinding::plain(KeyCode::Char('A'))],
        );
        defaults.insert(
            KeyAction::Settings,
            vec![
                KeyBinding::plain(KeyCode::F(2)),
                KeyBinding::plain(KeyCode::Char('S')),
            ],
        );
        defaults.insert(
            KeyAction::Pause,
            vec![KeyBinding::plain(KeyCode::Char('p'))],
        );
        defaults.insert(
            KeyAction::ExportSnapshot,
            vec![KeyBinding::plain(KeyCode::Char('E'))],
        );
        defaults.insert(
            KeyAction::CycleTheme,
            vec![KeyBinding::plain(KeyCode::Char('t'))],
        );
        defaults.insert(
            KeyAction::CycleLanguage,
            vec![KeyBinding::plain(KeyCode::Char('L'))],
        );
        defaults.insert(
            KeyAction::ToggleTree,
            vec![
                KeyBinding::plain(KeyCode::Char('t')),
                KeyBinding::plain(KeyCode::F(5)),
            ],
        );
        defaults.insert(
            KeyAction::ToggleCompact,
            vec![KeyBinding::plain(KeyCode::Char('C'))],
        );
        defaults.insert(KeyAction::ToggleSystemProcs, vec![KeyBinding::ctrl('s')]);
        defaults.insert(
            KeyAction::Filter,
            vec![KeyBinding::plain(KeyCode::Char('/'))],
        );
        defaults.insert(KeyAction::SaveFilter, vec![KeyBinding::ctrl('f')]);
        defaults.insert(
            KeyAction::CycleSavedFilter,
            vec![KeyBinding::plain(KeyCode::Char('\''))],
        );
        defaults.insert(
            KeyAction::ProcessKill,
            vec![
                KeyBinding::plain(KeyCode::Char('k')),
                KeyBinding::plain(KeyCode::F(9)),
            ],
        );
        defaults.insert(
            KeyAction::ProcessAffinity,
            vec![KeyBinding::plain(KeyCode::Char('a'))],
        );
        defaults.insert(
            KeyAction::ProcessIoprio,
            vec![KeyBinding::plain(KeyCode::Char('i'))],
        );
        defaults.insert(
            KeyAction::ProcessPin,
            vec![KeyBinding::plain(KeyCode::Char('f'))],
        );
        defaults.insert(
            KeyAction::ProcessMultiSelect,
            vec![KeyBinding::plain(KeyCode::Char(' '))],
        );
        defaults.insert(
            KeyAction::ReniceUp,
            vec![KeyBinding::plain(KeyCode::Char('['))],
        );
        defaults.insert(
            KeyAction::ReniceDown,
            vec![KeyBinding::plain(KeyCode::Char(']'))],
        );
        defaults.insert(
            KeyAction::ServicePin,
            vec![KeyBinding::plain(KeyCode::Char('f'))],
        );
        Self {
            defaults,
            overrides: HashMap::new(),
            raw_overrides: HashMap::new(),
        }
    }
}

impl KeyMap {
    pub fn apply_overrides(&mut self, map: &HashMap<String, String>) {
        self.overrides.clear();
        self.raw_overrides.clear();
        for (name, spec) in map {
            if let Some(action) = KeyAction::from_config_name(name) {
                if let Some(binding) = parse_key_binding(spec) {
                    self.overrides.insert(action, binding);
                    self.raw_overrides
                        .insert(action.config_name().to_string(), spec.trim().to_string());
                }
            }
        }
    }

    pub fn matches_override(&self, key: KeyEvent) -> Option<KeyAction> {
        for &action in KeyAction::all() {
            if let Some(binding) = self.overrides.get(&action) {
                if binding.matches(key) {
                    return Some(action);
                }
            }
        }
        None
    }

    #[cfg(test)]
    pub fn matches(&self, action: KeyAction, key: KeyEvent) -> bool {
        if let Some(binding) = self.overrides.get(&action) {
            return binding.matches(key);
        }
        self.defaults
            .get(&action)
            .is_some_and(|list| list.iter().any(|b| b.matches(key)))
    }

    pub fn display_keys(&self, action: KeyAction) -> String {
        if let Some(binding) = self.overrides.get(&action) {
            return format_key_binding(binding);
        }
        match self.defaults.get(&action) {
            Some(list) => list
                .iter()
                .map(format_key_binding)
                .collect::<Vec<_>>()
                .join(" / "),
            None => String::new(),
        }
    }

    pub fn help_sections(&self) -> Vec<(&'static str, Vec<(String, &'static str)>)> {
        vec![
            (
                "Global",
                vec![
                    (
                        self.display_keys(KeyAction::CommandPalette),
                        "Open command palette",
                    ),
                    (
                        self.display_keys(KeyAction::HelpOverlay),
                        "Toggle this help overlay",
                    ),
                    (
                        self.display_keys(KeyAction::AlertsPanel),
                        "Open alerts & anomaly history",
                    ),
                    (self.display_keys(KeyAction::Settings), "Open settings"),
                    (
                        self.display_keys(KeyAction::Pause),
                        "Pause / resume updates",
                    ),
                    (
                        self.display_keys(KeyAction::ExportSnapshot),
                        "Export JSON snapshot",
                    ),
                    (
                        self.display_keys(KeyAction::CycleTheme),
                        "Cycle color theme",
                    ),
                    (
                        self.display_keys(KeyAction::CycleLanguage),
                        "Cycle UI language",
                    ),
                    (
                        self.display_keys(KeyAction::ToggleCompact),
                        "Toggle compact layout",
                    ),
                    (
                        self.display_keys(KeyAction::Quit),
                        "Close modal / clear filter / quit",
                    ),
                ],
            ),
            (
                "Navigation",
                vec![
                    ("1-9, 0, -, =, +".to_string(), "Jump directly to tab"),
                    ("Tab / Shift+Tab".to_string(), "Next / previous tab"),
                    ("Up / Down".to_string(), "Move selection or scroll"),
                    ("Left / Right".to_string(), "Switch GPU or subtab"),
                    ("< / >".to_string(), "Step replay frame / log boot"),
                    (
                        "Space / [ ] / n N / m / X".to_string(),
                        "Replay: play/pause, speed, jump alert, mark, CSV",
                    ),
                ],
            ),
            (
                "Processes (Tab 2)",
                vec![
                    ("Enter".to_string(), "Open process inspector"),
                    (
                        self.display_keys(KeyAction::Filter),
                        "Search (name, user:, port:, file:, re:)",
                    ),
                    (
                        self.display_keys(KeyAction::SaveFilter),
                        "Save current filter",
                    ),
                    (
                        self.display_keys(KeyAction::CycleSavedFilter),
                        "Cycle saved filters",
                    ),
                    (
                        self.display_keys(KeyAction::ProcessMultiSelect),
                        "Toggle multi-select row",
                    ),
                    (
                        self.display_keys(KeyAction::ProcessPin),
                        "Pin / unpin process on Dashboard",
                    ),
                    (
                        self.display_keys(KeyAction::ProcessKill),
                        "Send signal (single or batch)",
                    ),
                    (
                        self.display_keys(KeyAction::ProcessAffinity),
                        "Edit CPU affinity mask",
                    ),
                    (
                        self.display_keys(KeyAction::ProcessIoprio),
                        "Set I/O scheduling priority",
                    ),
                    (
                        format!(
                            "{} / {}",
                            self.display_keys(KeyAction::ReniceUp),
                            self.display_keys(KeyAction::ReniceDown)
                        ),
                        "Decrease / increase nice priority",
                    ),
                    (self.display_keys(KeyAction::ToggleTree), "Toggle tree view"),
                    (
                        self.display_keys(KeyAction::ToggleSystemProcs),
                        "Toggle system processes",
                    ),
                    (
                        "Ctrl+C / Ctrl+M / Ctrl+N".to_string(),
                        "Sort CPU / Mem / Name",
                    ),
                ],
            ),
            (
                "Services & Containers",
                vec![
                    (
                        self.display_keys(KeyAction::ServicePin),
                        "Pin / unpin service on Dashboard",
                    ),
                    ("u".to_string(), "Toggle system/user scope (Services)"),
                    ("v".to_string(), "View unit file (Services)"),
                    ("s / r / x / l".to_string(), "Start / Restart / Stop / Logs"),
                ],
            ),
            (
                "Logs & Config",
                vec![
                    ("/".to_string(), "Filter journal logs or sockets"),
                    ("Enter".to_string(), "Inspect log entry / edit config value"),
                    ("u".to_string(), "Review and commit staged config changes"),
                ],
            ),
            (
                "Deep System Coverage",
                vec![
                    ("\\".to_string(), "Open cgroup v2 slices tab"),
                    (
                        "Left / Right".to_string(),
                        "Switch subtabs (Disks/Net/System/Services/Docker/Sensors)",
                    ),
                    (
                        "f".to_string(),
                        "Cycle dmesg level filter (System -> Kernel)",
                    ),
                    (
                        "Up / Down / PgUp / PgDn".to_string(),
                        "Scroll active subtab or cgroups",
                    ),
                ],
            ),
            (
                "Safe Administration",
                vec![
                    (
                        "Ctrl+Z / Z".to_string(),
                        "Undo last sysctl or renice change",
                    ),
                    (
                        "R (Config tab)".to_string(),
                        "Roll back latest bootloader backup",
                    ),
                    (
                        "Settings / --dry-run".to_string(),
                        "Simulate admin actions without changes",
                    ),
                    (
                        "actions.log".to_string(),
                        "Audit log in ~/.local/state/puls/actions.log",
                    ),
                ],
            ),
            (
                "Mouse",
                vec![
                    ("Click tab / header".to_string(), "Switch tab / sort column"),
                    ("Click row".to_string(), "Select row or modal item"),
                    (
                        "Double-click row".to_string(),
                        "Open inspector / details / edit",
                    ),
                    ("Scroll wheel".to_string(), "Scroll list or modal"),
                    ("Click outside modal".to_string(), "Dismiss modal"),
                ],
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_and_format_key_binding() {
        let cases = [
            (
                "Ctrl+P",
                KeyCode::Char('p'),
                KeyModifiers::CONTROL,
                "Ctrl+P",
            ),
            ("Alt+X", KeyCode::Char('X'), KeyModifiers::ALT, "Alt+X"),
            ("F2", KeyCode::F(2), KeyModifiers::NONE, "F2"),
            ("Space", KeyCode::Char(' '), KeyModifiers::NONE, "Space"),
            (":", KeyCode::Char(':'), KeyModifiers::NONE, ":"),
            ("?", KeyCode::Char('?'), KeyModifiers::NONE, "?"),
            ("Esc", KeyCode::Esc, KeyModifiers::NONE, "Esc"),
            ("+", KeyCode::Char('+'), KeyModifiers::NONE, "+"),
        ];
        for (spec, code, mods, formatted) in cases {
            let parsed = parse_key_binding(spec).expect(spec);
            assert_eq!(parsed.code, code, "spec {}", spec);
            assert_eq!(parsed.modifiers, mods, "spec {}", spec);
            assert_eq!(format_key_binding(&parsed), formatted, "spec {}", spec);
        }
        assert!(parse_key_binding("").is_none());
        assert!(parse_key_binding("Ctrl+BogusKey").is_none());
    }

    #[test]
    fn test_keymap_overrides_and_help_sections() {
        let mut km = KeyMap::default();
        let mut ov = HashMap::new();
        ov.insert("command_palette".to_string(), "Ctrl+K".to_string());
        ov.insert("pause".to_string(), "F8".to_string());
        km.apply_overrides(&ov);

        assert_eq!(
            km.matches_override(KeyEvent::new(KeyCode::Char('k'), KeyModifiers::CONTROL)),
            Some(KeyAction::CommandPalette)
        );
        assert_eq!(
            km.matches_override(KeyEvent::new(KeyCode::F(8), KeyModifiers::NONE)),
            Some(KeyAction::Pause)
        );
        assert!(km.matches(
            KeyAction::CommandPalette,
            KeyEvent::new(KeyCode::Char('k'), KeyModifiers::CONTROL)
        ));
        assert!(!km.matches(
            KeyAction::CommandPalette,
            KeyEvent::new(KeyCode::Char(':'), KeyModifiers::NONE)
        ));
        assert_eq!(km.display_keys(KeyAction::CommandPalette), "Ctrl+K");
        let sections = km.help_sections();
        let global = &sections[0].1;
        assert!(global.iter().any(|(k, _)| k == "Ctrl+K"));
        assert!(global.iter().any(|(k, _)| k == "F8"));
    }
}
