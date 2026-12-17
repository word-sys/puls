use std::fs;
use std::path::{Path, PathBuf};

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().map(|e| e == "rs").unwrap_or(false) {
            out.push(path);
        }
    }
}

fn has_comment(src: &str) -> Option<usize> {
    let b: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut line = 1;
    while i < b.len() {
        let c = b[i];
        if c == '\n' {
            line += 1;
        }
        if c == '/' && i + 1 < b.len() && (b[i + 1] == '/' || b[i + 1] == '*') {
            return Some(line);
        }
        if c == 'r'
            && i + 1 < b.len()
            && (b[i + 1] == '"' || b[i + 1] == '#')
            && (i == 0 || !(b[i - 1].is_alphanumeric() || b[i - 1] == '_'))
        {
            let mut j = i + 1;
            let mut hashes = 0;
            while j < b.len() && b[j] == '#' {
                hashes += 1;
                j += 1;
            }
            if j < b.len() && b[j] == '"' {
                j += 1;
                loop {
                    if j >= b.len() {
                        return None;
                    }
                    if b[j] == '\n' {
                        line += 1;
                    }
                    if b[j] == '"'
                        && (0..hashes).all(|k| j + 1 + k < b.len() && b[j + 1 + k] == '#')
                    {
                        j += 1 + hashes;
                        break;
                    }
                    j += 1;
                }
                i = j;
                continue;
            }
        }
        if c == '"' {
            i += 1;
            while i < b.len() && b[i] != '"' {
                if b[i] == '\\' {
                    i += 1;
                }
                if i < b.len() && b[i] == '\n' {
                    line += 1;
                }
                i += 1;
            }
            i += 1;
            continue;
        }
        if c == '\'' {
            if i + 2 < b.len() && b[i + 1] != '\\' && b[i + 2] == '\'' {
                i += 3;
                continue;
            }
            if i + 1 < b.len() && b[i + 1] == '\\' {
                let mut j = i + 2;
                while j < b.len() && b[j] != '\'' && j < i + 12 {
                    j += 1;
                }
                if j < b.len() && b[j] == '\'' {
                    i = j + 1;
                    continue;
                }
            }
        }
        i += 1;
    }
    None
}

#[test]
fn source_has_no_comments_or_docstrings() {
    let mut files = Vec::new();
    rust_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    assert!(files.len() > 20);
    let mut offenders = Vec::new();
    for f in files {
        let src = fs::read_to_string(&f).unwrap_or_default();
        if let Some(line) = has_comment(&src) {
            offenders.push(format!("{}:{}", f.display(), line));
        }
    }
    assert!(offenders.is_empty(), "comments found: {:?}", offenders);
}

#[test]
#[allow(clippy::field_reassign_with_default)]
fn rendered_frame_never_forces_black_background() {
    let mut term = crate::term::Terminal::new(Vec::<u8>::new()).unwrap();
    let translator = crate::language::Translator::new(crate::language::Language::English);
    let mut state = crate::types::AppState::default();
    for tab in 0..=12 {
        state.active_tab = tab;
        term.draw(|f| crate::ui::render_ui(f, &mut state, false, &translator))
            .unwrap();
    }
    let out = String::from_utf8_lossy(term.backend_mut()).to_string();
    assert!(!out.contains("\x1b[40m"));
    assert!(!out.contains("\x1b[48;2;0;0;0m"));
}

#[test]
#[allow(clippy::field_reassign_with_default)]
fn transparent_flag_overrides_light_theme_canvas() {
    let mut term = crate::term::Terminal::new(Vec::<u8>::new()).unwrap();
    let translator = crate::language::Translator::new(crate::language::Language::English);
    let mut state = crate::types::AppState::default();
    state.current_theme = 2;
    term.draw(|f| crate::ui::render_ui(f, &mut state, false, &translator))
        .unwrap();
    let solid = String::from_utf8_lossy(term.backend_mut()).to_string();
    term.backend_mut().clear();
    state.transparent_background = true;
    let mut term2 = crate::term::Terminal::new(Vec::<u8>::new()).unwrap();
    term2
        .draw(|f| crate::ui::render_ui(f, &mut state, false, &translator))
        .unwrap();
    let clear = String::from_utf8_lossy(term2.backend_mut()).to_string();
    assert!(solid.contains("\x1b[47m") || solid.contains("\x1b[107m") || solid.contains("48;2"));
    assert!(!clear.contains("\x1b[47m"));
}
