use super::wire;
use crate::live::Debounce;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

const CREATED: u64 = 1;
const CHANGED: u64 = 2;
const DELETED: u64 = 3;
const EVERY_KIND: u64 = 7;

pub struct Watched {
    root: PathBuf,
    registered: Vec<(Value, Vec<Watcher>)>,
    changes: BTreeMap<PathBuf, bool>,
    burst: Debounce,
}

struct Watcher {
    base: Option<PathBuf>,
    glob: Regex,
    kind: u64,
}

impl Watched {
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            registered: Vec::new(),
            changes: BTreeMap::new(),
            burst: Debounce::default(),
        }
    }

    pub fn register(&mut self, params: &Value) {
        let registrations = params["registrations"].as_array().into_iter().flatten();
        for r in registrations.filter(|r| r["method"] == "workspace/didChangeWatchedFiles") {
            let watchers = r["registerOptions"]["watchers"]
                .as_array()
                .into_iter()
                .flatten();
            let watchers = watchers.filter_map(Watcher::of).collect();
            self.registered.retain(|(id, _)| *id != r["id"]);
            self.registered.push((r["id"].clone(), watchers));
        }
    }

    pub fn unregister(&mut self, params: &Value) {
        let named = params
            .get("unregisterations")
            .or_else(|| params.get("unregistrations"));
        for gone in named.and_then(Value::as_array).into_iter().flatten() {
            self.registered.retain(|(id, _)| *id != gone["id"]);
        }
    }

    pub fn heard(&mut self, paths: Vec<PathBuf>, appeared: bool, now: Instant) {
        let in_store = |p: &Path| {
            let below = p.strip_prefix(&self.root).unwrap_or(p);
            (below.components()).any(|c| crate::tree::is_store(c.as_os_str()))
        };
        for path in paths {
            if !in_store(&path) && self.kinds(&path) != 0 {
                *self.changes.entry(path).or_default() |= appeared;
                self.burst.touch(now);
            }
        }
    }

    pub fn due_at(&self) -> Option<Instant> {
        self.burst.at()
    }

    pub fn due(&mut self, now: Instant) -> Option<Value> {
        if !self.burst.due(now) {
            return None;
        }
        let changes: Vec<Value> = std::mem::take(&mut self.changes)
            .into_iter()
            .filter_map(|(path, appeared)| {
                let kind = match (path.exists(), appeared) {
                    (false, _) => DELETED,
                    (true, true) => CREATED,
                    (true, false) => CHANGED,
                };
                let bit = 1 << (kind - 1);
                (self.kinds(&path) & bit != 0)
                    .then(|| json!({ "uri": wire::uri(&path), "type": kind }))
            })
            .collect();
        (!changes.is_empty()).then(|| json!({ "changes": changes }))
    }

    fn kinds(&self, path: &Path) -> u64 {
        (self.registered.iter().flat_map(|(_, w)| w))
            .filter(|w| w.wants(path, &self.root))
            .fold(0, |kinds, w| kinds | w.kind)
    }
}

impl Watcher {
    fn of(watcher: &Value) -> Option<Self> {
        let pattern = &watcher["globPattern"];
        let (base, glob) = match pattern {
            Value::String(glob) => (None, glob.as_str()),
            relative => {
                let base = &relative["baseUri"];
                let base = base.as_str().or_else(|| base["uri"].as_str())?;
                (Some(wire::path(base)?), relative["pattern"].as_str()?)
            }
        };
        Some(Self {
            base,
            glob: glob_regex(glob, Glob::Watch)?,
            kind: watcher["kind"].as_u64().unwrap_or(EVERY_KIND),
        })
    }

    fn wants(&self, path: &Path, root: &Path) -> bool {
        let matches = |p: &Path| self.glob.is_match(&p.to_string_lossy());
        match &self.base {
            Some(base) => path.strip_prefix(base).is_ok_and(matches),
            None => matches(path) || path.strip_prefix(root).is_ok_and(matches),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Glob {
    Watch,
    WithinFolder,
    AcrossFolders,
}

pub fn glob_regex(glob: &str, mode: Glob) -> Option<Regex> {
    let across_folders = mode == Glob::AcrossFolders;
    let star = if across_folders { ".*" } else { "[^/]*" };
    let mut re = String::from("^");
    let mut chars = glob.chars().peekable();
    let mut braces = 0;
    let mut at_segment = true;
    while let Some(c) = chars.next() {
        let mut next_at_segment = c == '/';
        match c {
            '*' if (mode == Glob::Watch || at_segment) && chars.next_if_eq(&'*').is_some() => {
                if chars.next_if_eq(&'/').is_some() {
                    re.push_str("(?:.*/)?");
                    next_at_segment = true;
                } else if mode == Glob::Watch || chars.peek().is_none() {
                    re.push_str(".*");
                } else {
                    re.push_str(star);
                }
            }
            '*' => re.push_str(star),
            '?' => re.push_str(if across_folders { "(?s:.)" } else { "[^/]" }),
            '[' => match char_class(&mut chars, across_folders) {
                Some(class) => re.push_str(&class),
                None => re.push_str(r"\["),
            },
            '{' if mode == Glob::Watch => {
                braces += 1;
                re.push_str("(?:");
            }
            '}' if braces > 0 => {
                braces -= 1;
                re.push(')');
            }
            ',' if braces > 0 => re.push('|'),
            c => re.push_str(&regex::escape(c.encode_utf8(&mut [0; 4]))),
        }
        at_segment = next_at_segment;
    }
    if braces != 0 {
        return None;
    }
    re.push('$');
    Regex::new(&re).ok()
}

fn char_class(
    chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
    across_folders: bool,
) -> Option<String> {
    let mut scan = chars.clone();
    let negated = scan.next_if_eq(&'!').is_some();
    let mut body = String::new();
    let mut first = true;
    while let Some(c) = scan.next() {
        if c == ']' && !first {
            *chars = scan;
            if body.is_empty() {
                return Some(String::from(match (negated, across_folders) {
                    (false, _) => "[a&&b]",
                    (true, true) => "(?s:.)",
                    (true, false) => "[^/]",
                }));
            }
            let class = if negated {
                format!("[^{body}]")
            } else {
                format!("[{body}]")
            };
            return Some(if across_folders {
                class
            } else {
                format!("[[^/]&&{class}]")
            });
        }
        first = false;
        if scan.peek() == Some(&'-') {
            let mut ahead = scan.clone();
            ahead.next();
            if let Some(end) = ahead.next().filter(|&e| e != ']') {
                scan = ahead;
                if c <= end {
                    push_class_char(&mut body, c);
                    body.push('-');
                    push_class_char(&mut body, end);
                }
                continue;
            }
        }
        push_class_char(&mut body, c);
    }
    None
}

fn push_class_char(body: &mut String, c: char) {
    if matches!(c, '\\' | '[' | ']' | '-' | '^' | '&' | '~') {
        body.push('\\');
    }
    body.push(c);
}
