use std::collections::HashSet;

const MAX_REGEX_STATES: usize = 2048;

#[derive(Clone, Debug)]
enum CharMatcher {
    Any,
    Literal(char),
    Class {
        negated: bool,
        items: Vec<ClassItem>,
    },
}

#[derive(Clone, Debug)]
enum ClassItem {
    Single(char),
    Range(char, char),
    Digit,
    Word,
    Space,
}

impl CharMatcher {
    fn matches(&self, ch: char) -> bool {
        let lc = ch.to_ascii_lowercase();
        match self {
            CharMatcher::Any => ch != '\n',
            CharMatcher::Literal(c) => lc == *c,
            CharMatcher::Class { negated, items } => {
                let hit = items.iter().any(|item| match *item {
                    ClassItem::Single(c) => lc == c,
                    ClassItem::Range(a, b) => lc >= a && lc <= b,
                    ClassItem::Digit => ch.is_ascii_digit(),
                    ClassItem::Word => ch.is_ascii_alphanumeric() || ch == '_',
                    ClassItem::Space => ch.is_whitespace(),
                });
                if *negated {
                    !hit
                } else {
                    hit
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
enum Inst {
    Match,
    Char(CharMatcher, usize),
    Split(usize, usize),
    Jump(usize),
    StartAnchor(usize),
    EndAnchor(usize),
}

#[derive(Clone, Debug)]
pub struct SimpleRegex {
    insts: Vec<Inst>,
    start: usize,
}

struct Fragment {
    start: usize,
    outs: Vec<usize>,
}

struct RegexCompiler {
    chars: Vec<char>,
    pos: usize,
    insts: Vec<Inst>,
}

impl RegexCompiler {
    fn new(pattern: &str) -> Self {
        Self {
            chars: pattern.chars().collect(),
            pos: 0,
            insts: Vec::new(),
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn next_char(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        Some(c)
    }

    fn push_inst(&mut self, inst: Inst) -> Result<usize, String> {
        if self.insts.len() >= MAX_REGEX_STATES {
            return Err("regex too complex".to_string());
        }
        let idx = self.insts.len();
        self.insts.push(inst);
        Ok(idx)
    }

    fn patch(&mut self, outs: &[usize], target: usize) {
        for &idx in outs {
            match &mut self.insts[idx] {
                Inst::Char(_, next)
                | Inst::Jump(next)
                | Inst::StartAnchor(next)
                | Inst::EndAnchor(next) => {
                    *next = target;
                }
                Inst::Split(_, second) => {
                    *second = target;
                }
                Inst::Match => {}
            }
        }
    }

    fn parse_concat_seq(&mut self) -> Result<Fragment, String> {
        let mut acc: Option<Fragment> = None;
        while let Some(c) = self.peek() {
            if c == ')' || c == '|' {
                break;
            }
            let next = self.parse_quantified()?;
            acc = match acc {
                None => Some(next),
                Some(mut prev) => {
                    self.patch(&prev.outs, next.start);
                    prev.outs = next.outs;
                    Some(prev)
                }
            };
        }
        match acc {
            Some(f) => Ok(f),
            None => {
                let jmp = self.push_inst(Inst::Jump(0))?;
                Ok(Fragment {
                    start: jmp,
                    outs: vec![jmp],
                })
            }
        }
    }

    fn parse_alt_seq(&mut self) -> Result<Fragment, String> {
        let mut left = self.parse_concat_seq()?;
        while self.peek() == Some('|') {
            self.pos += 1;
            let right = self.parse_concat_seq()?;
            let split = self.push_inst(Inst::Split(left.start, right.start))?;
            left.outs.extend(right.outs);
            left.start = split;
        }
        Ok(left)
    }

    fn parse_quantified(&mut self) -> Result<Fragment, String> {
        let mut atom = self.parse_atom()?;
        while let Some(q) = self.peek() {
            match q {
                '*' => {
                    self.pos += 1;
                    let split = self.push_inst(Inst::Split(atom.start, 0))?;
                    self.patch(&atom.outs, split);
                    atom = Fragment {
                        start: split,
                        outs: vec![split],
                    };
                }
                '+' => {
                    self.pos += 1;
                    let split = self.push_inst(Inst::Split(atom.start, 0))?;
                    self.patch(&atom.outs, split);
                    atom = Fragment {
                        start: atom.start,
                        outs: vec![split],
                    };
                }
                '?' => {
                    self.pos += 1;
                    let split = self.push_inst(Inst::Split(atom.start, 0))?;
                    let mut outs = atom.outs;
                    outs.push(split);
                    atom = Fragment { start: split, outs };
                }
                _ => break,
            }
        }
        Ok(atom)
    }

    fn parse_atom(&mut self) -> Result<Fragment, String> {
        let c = self
            .next_char()
            .ok_or_else(|| "unexpected end".to_string())?;
        match c {
            '(' => {
                let inner = self.parse_alt_seq()?;
                if self.next_char() != Some(')') {
                    return Err("unclosed group".to_string());
                }
                Ok(inner)
            }
            '^' => {
                let idx = self.push_inst(Inst::StartAnchor(0))?;
                Ok(Fragment {
                    start: idx,
                    outs: vec![idx],
                })
            }
            '$' => {
                let idx = self.push_inst(Inst::EndAnchor(0))?;
                Ok(Fragment {
                    start: idx,
                    outs: vec![idx],
                })
            }
            '.' => {
                let idx = self.push_inst(Inst::Char(CharMatcher::Any, 0))?;
                Ok(Fragment {
                    start: idx,
                    outs: vec![idx],
                })
            }
            '[' => {
                let matcher = self.parse_char_class()?;
                let idx = self.push_inst(Inst::Char(matcher, 0))?;
                Ok(Fragment {
                    start: idx,
                    outs: vec![idx],
                })
            }
            '\\' => {
                let esc = self
                    .next_char()
                    .ok_or_else(|| "trailing backslash".to_string())?;
                let matcher = match esc {
                    'd' => CharMatcher::Class {
                        negated: false,
                        items: vec![ClassItem::Digit],
                    },
                    'D' => CharMatcher::Class {
                        negated: true,
                        items: vec![ClassItem::Digit],
                    },
                    'w' => CharMatcher::Class {
                        negated: false,
                        items: vec![ClassItem::Word],
                    },
                    'W' => CharMatcher::Class {
                        negated: true,
                        items: vec![ClassItem::Word],
                    },
                    's' => CharMatcher::Class {
                        negated: false,
                        items: vec![ClassItem::Space],
                    },
                    'S' => CharMatcher::Class {
                        negated: true,
                        items: vec![ClassItem::Space],
                    },
                    other => CharMatcher::Literal(other.to_ascii_lowercase()),
                };
                let idx = self.push_inst(Inst::Char(matcher, 0))?;
                Ok(Fragment {
                    start: idx,
                    outs: vec![idx],
                })
            }
            '*' | '+' | '?' => Err("unexpected quantifier".to_string()),
            other => {
                let idx = self.push_inst(Inst::Char(
                    CharMatcher::Literal(other.to_ascii_lowercase()),
                    0,
                ))?;
                Ok(Fragment {
                    start: idx,
                    outs: vec![idx],
                })
            }
        }
    }

    fn parse_char_class(&mut self) -> Result<CharMatcher, String> {
        let mut negated = false;
        if self.peek() == Some('^') {
            negated = true;
            self.pos += 1;
        }
        let mut items = Vec::new();
        while let Some(c) = self.next_char() {
            if c == ']' && !items.is_empty() {
                return Ok(CharMatcher::Class { negated, items });
            }
            let item = if c == '\\' {
                let esc = self
                    .next_char()
                    .ok_or_else(|| "unclosed escape in class".to_string())?;
                match esc {
                    'd' => {
                        items.push(ClassItem::Digit);
                        continue;
                    }
                    'w' => {
                        items.push(ClassItem::Word);
                        continue;
                    }
                    's' => {
                        items.push(ClassItem::Space);
                        continue;
                    }
                    other => other.to_ascii_lowercase(),
                }
            } else {
                c.to_ascii_lowercase()
            };
            if self.peek() == Some('-') && self.chars.get(self.pos + 1).copied() != Some(']') {
                self.pos += 1;
                let end_raw = self
                    .next_char()
                    .ok_or_else(|| "unclosed range".to_string())?;
                let end_ch = if end_raw == '\\' {
                    self.next_char()
                        .ok_or_else(|| "unclosed escape in range".to_string())?
                        .to_ascii_lowercase()
                } else {
                    end_raw.to_ascii_lowercase()
                };
                items.push(ClassItem::Range(item, end_ch));
            } else {
                items.push(ClassItem::Single(item));
            }
        }
        Err("unclosed character class".to_string())
    }
}

impl SimpleRegex {
    pub fn compile(pattern: &str) -> Result<Self, String> {
        let mut compiler = RegexCompiler::new(pattern);
        let frag = compiler.parse_alt_seq()?;
        if compiler.pos != compiler.chars.len() {
            return Err("unexpected closing parenthesis".to_string());
        }
        let match_idx = compiler.push_inst(Inst::Match)?;
        compiler.patch(&frag.outs, match_idx);
        Ok(Self {
            insts: compiler.insts,
            start: frag.start,
        })
    }

    pub fn is_match(&self, text: &str) -> bool {
        let chars: Vec<char> = text.chars().collect();
        let len = chars.len();
        let mut current = Vec::with_capacity(self.insts.len().min(64));
        let mut next = Vec::with_capacity(self.insts.len().min(64));
        let mut seen = vec![usize::MAX; self.insts.len()];

        for pos in 0..=len {
            current.clear();
            let stamp = pos.wrapping_mul(2).wrapping_add(1);
            self.add_state(self.start, pos, len, stamp, &mut seen, &mut current);
            let mut active = current.clone();
            let mut scan = pos;
            loop {
                for &pc in &active {
                    if matches!(self.insts[pc], Inst::Match) {
                        return true;
                    }
                }
                if scan >= len {
                    break;
                }
                let ch = chars[scan];
                next.clear();
                let next_stamp = (scan + 1).wrapping_mul(2);
                for &pc in &active {
                    if let Inst::Char(ref matcher, target) = self.insts[pc] {
                        if matcher.matches(ch) {
                            self.add_state(target, scan + 1, len, next_stamp, &mut seen, &mut next);
                        }
                    }
                }
                if next.is_empty() {
                    break;
                }
                std::mem::swap(&mut active, &mut next);
                scan += 1;
            }
        }
        false
    }

    fn add_state(
        &self,
        pc: usize,
        pos: usize,
        len: usize,
        stamp: usize,
        seen: &mut [usize],
        out: &mut Vec<usize>,
    ) {
        if pc >= self.insts.len() || seen[pc] == stamp {
            return;
        }
        seen[pc] = stamp;
        match self.insts[pc] {
            Inst::Jump(target) => self.add_state(target, pos, len, stamp, seen, out),
            Inst::Split(a, b) => {
                self.add_state(a, pos, len, stamp, seen, out);
                self.add_state(b, pos, len, stamp, seen, out);
            }
            Inst::StartAnchor(target) => {
                if pos == 0 {
                    self.add_state(target, pos, len, stamp, seen, out);
                }
            }
            Inst::EndAnchor(target) => {
                if pos == len {
                    self.add_state(target, pos, len, stamp, seen, out);
                }
            }
            Inst::Char(_, _) | Inst::Match => out.push(pc),
        }
    }
}

#[derive(Clone, Debug)]
enum FilterToken {
    Text(String),
    UserSub(String),
    UserRegex(SimpleRegex),
    Port(u16),
    OpenFile(String),
    Regex(SimpleRegex),
    Invalid,
}

#[derive(Clone, Debug, Default)]
pub struct ProcessFilterQuery {
    tokens: Vec<FilterToken>,
    needs_sockets: bool,
    needs_open_files: bool,
}

fn split_query_tokens(raw: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    for ch in raw.chars() {
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            } else {
                cur.push(ch);
            }
        } else if ch == '"' || ch == '\'' {
            quote = Some(ch);
        } else if ch.is_whitespace() {
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(ch);
        }
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    tokens
}

impl ProcessFilterQuery {
    pub fn parse(raw: &str) -> Self {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Self::default();
        }
        let mut query = Self::default();
        for tok in split_query_tokens(trimmed) {
            if let Some(rest) = tok.strip_prefix("user:").or_else(|| tok.strip_prefix("u:")) {
                if let Some(pat) = rest
                    .strip_prefix("re:")
                    .or_else(|| rest.strip_prefix('/').and_then(|s| s.strip_suffix('/')))
                {
                    match SimpleRegex::compile(pat) {
                        Ok(re) => query.tokens.push(FilterToken::UserRegex(re)),
                        Err(_) => query.tokens.push(FilterToken::Invalid),
                    }
                } else {
                    query
                        .tokens
                        .push(FilterToken::UserSub(rest.to_ascii_lowercase()));
                }
            } else if let Some(rest) = tok.strip_prefix("port:") {
                match rest.parse::<u16>() {
                    Ok(port) => {
                        query.needs_sockets = true;
                        query.tokens.push(FilterToken::Port(port));
                    }
                    Err(_) => query.tokens.push(FilterToken::Invalid),
                }
            } else if let Some(rest) = tok.strip_prefix("file:") {
                let needle = rest.to_ascii_lowercase();
                if !needle.is_empty() {
                    query.needs_open_files = true;
                    query.tokens.push(FilterToken::OpenFile(needle));
                }
            } else if let Some(pat) = tok
                .strip_prefix("re:")
                .or_else(|| tok.strip_prefix('/').and_then(|s| s.strip_suffix('/')))
            {
                match SimpleRegex::compile(pat) {
                    Ok(re) => query.tokens.push(FilterToken::Regex(re)),
                    Err(_) => query.tokens.push(FilterToken::Invalid),
                }
            } else {
                query
                    .tokens
                    .push(FilterToken::Text(tok.to_ascii_lowercase()));
            }
        }
        query
    }

    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }

    pub fn needs_sockets(&self) -> bool {
        self.needs_sockets
    }

    #[cfg(test)]
    pub fn needs_open_files(&self) -> bool {
        self.needs_open_files
    }

    pub fn matches(
        &self,
        pid: u32,
        comm: &str,
        user: &str,
        cgroup: Option<&str>,
        port_pids: Option<&HashSet<u32>>,
        file_matcher: &mut dyn FnMut(u32, &str) -> bool,
    ) -> bool {
        if self.tokens.is_empty() {
            return true;
        }
        let comm_lower = comm.to_ascii_lowercase();
        let user_lower = user.to_ascii_lowercase();
        let cgroup_lower = cgroup.map(|s| s.to_ascii_lowercase());
        let pid_str = pid.to_string();

        for token in &self.tokens {
            let ok = match token {
                FilterToken::Text(needle) => {
                    comm_lower.contains(needle)
                        || pid_str.contains(needle)
                        || cgroup_lower.as_deref().is_some_and(|c| c.contains(needle))
                }
                FilterToken::UserSub(needle) => user_lower.contains(needle),
                FilterToken::UserRegex(re) => re.is_match(user),
                FilterToken::Port(port) => {
                    let _ = port;
                    port_pids.is_some_and(|set| set.contains(&pid))
                }
                FilterToken::OpenFile(needle) => file_matcher(pid, needle),
                FilterToken::Regex(re) => {
                    re.is_match(comm) || re.is_match(user) || cgroup.is_some_and(|c| re.is_match(c))
                }
                FilterToken::Invalid => false,
            };
            if !ok {
                return false;
            }
        }
        true
    }

    #[cfg(test)]
    pub fn port_filter_value(&self) -> Option<u16> {
        self.tokens.iter().find_map(|t| match t {
            FilterToken::Port(p) => Some(*p),
            _ => None,
        })
    }

    pub fn all_ports(&self) -> Vec<u16> {
        self.tokens
            .iter()
            .filter_map(|t| match t {
                FilterToken::Port(p) => Some(*p),
                _ => None,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_regex_features() {
        let re = SimpleRegex::compile("^fire(fox|bird)-[0-9]+$").unwrap();
        assert!(re.is_match("firefox-123"));
        assert!(re.is_match("FIREBIRD-9"));
        assert!(!re.is_match("firefox-"));
        assert!(!re.is_match("xfirefox-1"));

        let re2 = SimpleRegex::compile(r"worker_\d+\s+[^a-z]").unwrap();
        assert!(re2.is_match("worker_42 9"));
        assert!(!re2.is_match("worker_42 a"));

        let re3 = SimpleRegex::compile("a?b+c*").unwrap();
        assert!(re3.is_match("ab"));
        assert!(re3.is_match("bbbccc"));
        assert!(!re3.is_match("ac"));

        assert!(SimpleRegex::compile("(unclosed").is_err());
        assert!(SimpleRegex::compile("[unclosed").is_err());
    }

    #[test]
    fn test_structured_process_filter_query() {
        let q = ProcessFilterQuery::parse("user:root /ssh(d)?/ port:22 file:auth.log");
        assert!(q.needs_sockets());
        assert!(q.needs_open_files());
        assert_eq!(q.port_filter_value(), Some(22));
        assert_eq!(q.all_ports(), vec![22]);

        let mut port_pids = HashSet::new();
        port_pids.insert(101);
        let mut fm = |pid: u32, needle: &str| pid == 101 && needle == "auth.log";

        assert!(q.matches(
            101,
            "sshd",
            "root",
            Some("ssh.service"),
            Some(&port_pids),
            &mut fm
        ));
        assert!(!q.matches(
            101,
            "sshd",
            "alice",
            Some("ssh.service"),
            Some(&port_pids),
            &mut fm
        ));
        assert!(!q.matches(
            202,
            "sshd",
            "root",
            Some("ssh.service"),
            Some(&port_pids),
            &mut fm
        ));

        let plain = ProcessFilterQuery::parse("chrom");
        assert!(!plain.needs_sockets());
        assert!(!plain.needs_open_files());
        assert!(plain.matches(50, "chromium", "bob", None, None, &mut fm));

        let invalid = ProcessFilterQuery::parse("re:(broken");
        assert!(!invalid.matches(50, "anything", "root", None, None, &mut fm));
    }
}
