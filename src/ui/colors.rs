use crate::term::style::Color;

#[derive(Debug, Clone)]
pub struct ColorScheme {
    pub primary: Color,
    pub secondary: Color,
    pub accent: Color,
    pub background: Color,
    pub text: Color,
    pub text_secondary: Color,
    pub success: Color,
    pub warning: Color,
    pub error: Color,
    pub info: Color,
    pub border: Color,
    pub highlight: Color,
}

impl ColorScheme {
    pub fn nord() -> Self {
        Self {
            primary: Color::Cyan,
            secondary: Color::Blue,
            accent: Color::Magenta,
            background: Color::Reset,
            text: Color::White,
            text_secondary: Color::Cyan,
            success: Color::Green,
            warning: Color::Yellow,
            error: Color::Red,
            info: Color::Blue,
            border: Color::White,
            highlight: Color::LightCyan,
        }
    }

    pub fn dark() -> Self {
        Self {
            primary: Color::Cyan,
            secondary: Color::Blue,
            accent: Color::Magenta,
            background: Color::Reset,
            text: Color::White,
            text_secondary: Color::Gray,
            success: Color::Green,
            warning: Color::Yellow,
            error: Color::Red,
            info: Color::Cyan,
            border: Color::DarkGray,
            highlight: Color::Cyan,
        }
    }

    pub fn light() -> Self {
        Self {
            primary: Color::Blue,
            secondary: Color::DarkGray,
            accent: Color::Magenta,
            background: Color::White,
            text: Color::Black,
            text_secondary: Color::DarkGray,
            success: Color::Green,
            warning: Color::Rgb(255, 165, 0),
            error: Color::Red,
            info: Color::Blue,
            border: Color::DarkGray,
            highlight: Color::Blue,
        }
    }

    pub fn dracula() -> Self {
        Self {
            primary: Color::Magenta,
            secondary: Color::Cyan,
            accent: Color::LightMagenta,
            background: Color::Reset,
            text: Color::White,
            text_secondary: Color::Gray,
            success: Color::Green,
            warning: Color::Yellow,
            error: Color::Red,
            info: Color::Cyan,
            border: Color::DarkGray,
            highlight: Color::LightMagenta,
        }
    }

    pub fn solarized() -> Self {
        Self {
            primary: Color::Blue,
            secondary: Color::Cyan,
            accent: Color::Yellow,
            background: Color::Reset,
            text: Color::White,
            text_secondary: Color::DarkGray,
            success: Color::Green,
            warning: Color::Rgb(255, 140, 0),
            error: Color::Red,
            info: Color::Blue,
            border: Color::DarkGray,
            highlight: Color::Cyan,
        }
    }

    pub fn high_contrast() -> Self {
        Self {
            primary: Color::Yellow,
            secondary: Color::White,
            accent: Color::Cyan,
            background: Color::Reset,
            text: Color::White,
            text_secondary: Color::Yellow,
            success: Color::LightGreen,
            warning: Color::LightYellow,
            error: Color::LightRed,
            info: Color::LightCyan,
            border: Color::White,
            highlight: Color::Yellow,
        }
    }

    pub fn monochrome() -> Self {
        Self {
            primary: Color::Reset,
            secondary: Color::Reset,
            accent: Color::Reset,
            background: Color::Reset,
            text: Color::Reset,
            text_secondary: Color::Reset,
            success: Color::Reset,
            warning: Color::Reset,
            error: Color::Reset,
            info: Color::Reset,
            border: Color::Reset,
            highlight: Color::Reset,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CustomTheme {
    pub name: String,
    pub scheme: ColorScheme,
}

pub fn parse_color_value(raw: &str) -> Option<Color> {
    let s = raw.trim().trim_matches('"').trim_matches('\'').trim();
    if let Some(hex) = s.strip_prefix('#') {
        if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            return Some(Color::Rgb(r, g, b));
        }
        return None;
    }
    let lower = s.to_ascii_lowercase();
    if let Some(inner) = lower.strip_prefix("rgb(").and_then(|v| v.strip_suffix(')')) {
        let parts: Vec<&str> = inner.split(',').collect();
        if parts.len() == 3 {
            let r = parts[0].trim().parse::<u8>().ok()?;
            let g = parts[1].trim().parse::<u8>().ok()?;
            let b = parts[2].trim().parse::<u8>().ok()?;
            return Some(Color::Rgb(r, g, b));
        }
        return None;
    }
    match lower.as_str() {
        "reset" | "default" | "none" => Some(Color::Reset),
        "black" => Some(Color::Black),
        "red" => Some(Color::Red),
        "green" => Some(Color::Green),
        "yellow" => Some(Color::Yellow),
        "blue" => Some(Color::Blue),
        "magenta" | "purple" => Some(Color::Magenta),
        "cyan" => Some(Color::Cyan),
        "gray" | "grey" => Some(Color::Gray),
        "darkgray" | "dark_gray" | "darkgrey" | "dark_grey" => Some(Color::DarkGray),
        "lightred" | "light_red" => Some(Color::LightRed),
        "lightgreen" | "light_green" => Some(Color::LightGreen),
        "lightyellow" | "light_yellow" => Some(Color::LightYellow),
        "lightblue" | "light_blue" => Some(Color::Rgb(92, 173, 255)),
        "lightmagenta" | "light_magenta" => Some(Color::LightMagenta),
        "lightcyan" | "light_cyan" => Some(Color::LightCyan),
        "white" => Some(Color::White),
        _ => None,
    }
}

fn strip_inline_theme_comment(val: &str) -> &str {
    let trimmed = val.trim();
    if trimmed.starts_with('"') || trimmed.starts_with('\'') {
        let q = trimmed.chars().next().unwrap_or('"');
        if let Some(end) = trimmed[1..].find(q) {
            return &trimmed[1..1 + end];
        }
    }
    if let Some(pos) = trimmed.find('#') {
        if pos == 0 {
            let after = &trimmed[1..];
            if after.len() >= 6 && after[..6].chars().all(|c| c.is_ascii_hexdigit()) {
                return trimmed;
            }
            return "";
        }
        return trimmed[..pos].trim();
    }
    trimmed
}

pub fn parse_theme_content(content: &str, fallback_name: &str) -> CustomTheme {
    let mut name = fallback_name.to_string();
    let mut scheme = ColorScheme::dark();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.starts_with('#')
            || trimmed.starts_with(';')
            || trimmed.starts_with('[')
        {
            continue;
        }
        let Some((k, v)) = trimmed.split_once('=') else {
            continue;
        };
        let key = k.trim().to_ascii_lowercase();
        let val = strip_inline_theme_comment(v).trim();
        if key == "name" {
            let cleaned = val.trim_matches('"').trim_matches('\'').trim();
            if !cleaned.is_empty() {
                name = cleaned.to_string();
            }
            continue;
        }
        let Some(color) = parse_color_value(val) else {
            continue;
        };
        match key.as_str() {
            "primary" => scheme.primary = color,
            "secondary" => scheme.secondary = color,
            "accent" => scheme.accent = color,
            "background" | "bg" => scheme.background = color,
            "text" | "fg" => scheme.text = color,
            "text_secondary" | "muted" => scheme.text_secondary = color,
            "success" | "ok" => scheme.success = color,
            "warning" | "warn" => scheme.warning = color,
            "error" | "danger" => scheme.error = color,
            "info" => scheme.info = color,
            "border" => scheme.border = color,
            "highlight" => scheme.highlight = color,
            _ => {}
        }
    }
    CustomTheme { name, scheme }
}

pub fn load_custom_themes_from_dir(dir: &std::path::Path) -> Vec<CustomTheme> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase());
        if matches!(ext.as_deref(), Some("toml" | "ini" | "theme")) {
            paths.push(path);
        }
    }
    paths.sort();
    let mut themes = Vec::new();
    for path in paths {
        if let Ok(content) = std::fs::read_to_string(&path) {
            let fallback = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Custom");
            themes.push(parse_theme_content(&content, fallback));
        }
    }
    themes
}

pub fn load_custom_themes() -> Vec<CustomTheme> {
    let dir = crate::config::get_config_dir().join("themes");
    load_custom_themes_from_dir(&dir)
}

pub fn process_status_color(status: &str) -> Color {
    match status.to_lowercase().as_str() {
        "running" | "r" => Color::Green,
        "sleeping" | "s" => Color::Blue,
        "waiting" | "w" => Color::Yellow,
        "zombie" | "z" => Color::Red,
        "stopped" | "t" => Color::Gray,
        "dead" | "x" => Color::DarkGray,
        "idle" | "i" => Color::Cyan,
        _ => Color::White,
    }
}

pub const THEME_COUNT: usize = 6;

pub struct ThemeManager {
    current_theme: ColorScheme,
}

impl ThemeManager {
    pub fn new() -> Self {
        Self {
            current_theme: ColorScheme::nord(),
        }
    }

    pub fn from_index(index: usize) -> Self {
        let theme = match index % THEME_COUNT {
            0 => ColorScheme::nord(),
            1 => ColorScheme::dark(),
            2 => ColorScheme::light(),
            3 => ColorScheme::dracula(),
            4 => ColorScheme::solarized(),
            5 => ColorScheme::high_contrast(),
            _ => ColorScheme::nord(),
        };
        Self {
            current_theme: theme,
        }
    }

    pub fn get_theme(&self) -> &ColorScheme {
        &self.current_theme
    }

    pub fn resolve(index: usize, custom_themes: &[CustomTheme], no_color: bool) -> ColorScheme {
        if no_color {
            return ColorScheme::monochrome();
        }
        let total = THEME_COUNT + custom_themes.len();
        let idx = index % total.max(1);
        if idx < THEME_COUNT {
            Self::from_index(idx).get_theme().clone()
        } else {
            custom_themes[idx - THEME_COUNT].scheme.clone()
        }
    }

    pub fn theme_name_with_custom(index: usize, custom_themes: &[CustomTheme]) -> String {
        let total = THEME_COUNT + custom_themes.len();
        let idx = index % total.max(1);
        if idx < THEME_COUNT {
            Self::theme_name(idx).to_string()
        } else {
            custom_themes[idx - THEME_COUNT].name.clone()
        }
    }

    pub fn theme_name(index: usize) -> &'static str {
        match index % THEME_COUNT {
            0 => "Nord",
            1 => "Dark",
            2 => "Light",
            3 => "Dracula",
            4 => "Solarized",
            5 => "High Contrast",
            _ => "Nord",
        }
    }
}

impl Default for ThemeManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_schemes() {
        let dark = ColorScheme::dark();
        assert_eq!(dark.primary, Color::Cyan);
        assert_eq!(dark.background, Color::Reset);

        let light = ColorScheme::light();
        assert_eq!(light.primary, Color::Blue);
        assert_eq!(light.background, Color::White);
    }

    #[test]
    fn test_process_status_colors() {
        assert_eq!(process_status_color("running"), Color::Green);
        assert_eq!(process_status_color("zombie"), Color::Red);
        assert_eq!(process_status_color("sleeping"), Color::Blue);
    }

    #[test]
    fn test_parse_color_and_custom_theme_dir() {
        assert_eq!(
            parse_color_value("#1a2b3c"),
            Some(Color::Rgb(0x1a, 0x2b, 0x3c))
        );
        assert_eq!(
            parse_color_value("rgb(10, 20, 30)"),
            Some(Color::Rgb(10, 20, 30))
        );
        assert_eq!(parse_color_value("cyan"), Some(Color::Cyan));
        assert_eq!(parse_color_value("reset"), Some(Color::Reset));
        assert!(parse_color_value("invalid_color").is_none());

        let theme = parse_theme_content(
            "name = \"Ocean\"\nprimary = \"#00aaff\"\naccent = rgb(255, 100, 0)\nbackground = reset\nwarning = yellow\n",
            "fallback",
        );
        assert_eq!(theme.name, "Ocean");
        assert_eq!(theme.scheme.primary, Color::Rgb(0, 0xaa, 0xff));
        assert_eq!(theme.scheme.accent, Color::Rgb(255, 100, 0));
        assert_eq!(theme.scheme.background, Color::Reset);
        assert_eq!(theme.scheme.warning, Color::Yellow);

        let dir = std::env::temp_dir().join(format!("puls_themes_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("ocean.toml"), "name = \"Ocean\"\nprimary = cyan\n").unwrap();
        let loaded = load_custom_themes_from_dir(&dir);
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].name, "Ocean");
        assert_eq!(
            ThemeManager::theme_name_with_custom(THEME_COUNT, &loaded),
            "Ocean"
        );
        let mono = ThemeManager::resolve(0, &loaded, true);
        assert_eq!(mono.primary, Color::Reset);
        assert_eq!(mono.text, Color::Reset);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
