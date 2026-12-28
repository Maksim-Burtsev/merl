use std::cell::Cell;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use anyhow::{Context, Result};
use ratatui::style::Style;
use syntect::highlighting::{HighlightIterator, HighlightState, Highlighter};
use syntect::parsing::{ParseState, ScopeStack, SyntaxReference, SyntaxSet};

use crate::theme::Theme;
use crate::treesitter;

pub const TAB: &str = "    ";
const CHECKPOINT: usize = 64;
const BOM: &[u8] = b"\xEF\xBB\xBF";
const NUL_SNIFF_BYTES: usize = 8 * 1024;
const BINARY: &str = "binary file";
const MAX_HL_LINES: usize = 30_000;
const MAX_HL_BYTES: usize = 4 * 1024 * 1024;
const MAX_SHOWN_BYTES: usize = 20_000;
thread_local! {
    static REACHED: Cell<Option<Reach>> = const { Cell::new(None) };
}
pub const PARSE_STEP: Duration = Duration::from_micros(500);
pub const PARSE_IDLE_STEP: Duration = Duration::from_millis(3);

pub(crate) fn syntaxes() -> &'static SyntaxSet {
    static SET: OnceLock<SyntaxSet> = OnceLock::new();
    SET.get_or_init(two_face::syntax::extra_newlines)
}

pub type Spans = Vec<(Style, Range<usize>)>;

#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is an independent fact about the file or its highlight"
)]
pub struct Buffer {
    pub path: Option<PathBuf>,
    pub lines: Vec<String>,
    pub readonly: Option<&'static str>,
    bom: bool,
    crlf: bool,
    trailing_newline: bool,
    pub tabs: bool,
    pub disk_hash: u64,
    pub hl: Vec<Spans>,
    syntax: Option<&'static SyntaxReference>,
    state_after_hl: Option<(ParseState, HighlightState)>,
    state_before_every_checkpoint: Vec<(ParseState, HighlightState)>,
    ts: Option<treesitter::Parsed>,
    ts_stale: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is an independent fact about the file's bytes"
)]
pub struct Format {
    bom: bool,
    crlf: bool,
    trailing_newline: bool,
    tabs: bool,
    pub readonly: Option<&'static str>,
}

pub struct FileText {
    path: PathBuf,
    lines: Vec<String>,
    pub format: Format,
    syntax: Option<&'static SyntaxReference>,
    disk_hash: u64,
}

impl FileText {
    pub fn of(path: PathBuf, bytes: &[u8]) -> Self {
        if bytes[..bytes.len().min(NUL_SNIFF_BYTES)].contains(&0) {
            return Self {
                path,
                lines: vec![String::new()],
                format: Format {
                    bom: false,
                    crlf: false,
                    trailing_newline: true,
                    tabs: false,
                    readonly: Some(BINARY),
                },
                syntax: None,
                disk_hash: 0,
            };
        }
        let text = String::from_utf8_lossy(bytes.strip_prefix(BOM).unwrap_or(bytes));
        let lossy = matches!(text, std::borrow::Cow::Owned(_));
        let mut lines: Vec<String> = text
            .split('\n')
            .map(|l| l.trim_end_matches('\r').to_owned())
            .collect();
        if lines.len() > 1 && lines.last().is_some_and(String::is_empty) {
            lines.pop();
        }
        if lines.is_empty() {
            lines.push(String::new());
        }
        let syntax = (lines.len() <= MAX_HL_LINES && bytes.len() <= MAX_HL_BYTES)
            .then(|| syntax_for(&path, &text));
        let mut format = Format {
            bom: bytes.starts_with(BOM),
            crlf: text.contains("\r\n"),
            trailing_newline: text.ends_with('\n'),
            tabs: lines.iter().any(|l| l.starts_with('\t')),
            readonly: None,
        };
        format.readonly = if lossy {
            Some("not UTF-8")
        } else if format.bytes_of(&lines) != bytes {
            Some("mixed line endings")
        } else {
            None
        };
        Self {
            path,
            lines,
            format,
            syntax,
            disk_hash: hash(bytes),
        }
    }
}

impl Format {
    fn bytes_of(&self, lines: &[String]) -> Vec<u8> {
        let nl = if self.crlf { "\r\n" } else { "\n" };
        let mut out = if self.bom { BOM.to_vec() } else { Vec::new() };
        out.extend_from_slice(lines.join(nl).as_bytes());
        if self.trailing_newline {
            out.extend_from_slice(nl.as_bytes());
        }
        out
    }
}

impl Buffer {
    pub fn empty() -> Self {
        Self::new(None, vec![String::new()], None)
    }

    pub fn read_only_view(path: PathBuf, lines: Vec<String>) -> Self {
        let mut b = Self::new(Some(path), lines, None);
        b.readonly = Some("a view for d");
        b
    }

    pub fn binary(&self) -> bool {
        self.readonly == Some(BINARY)
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn language(&self) -> Option<&str> {
        self.syntax.map(|s| s.name.as_str())
    }

    pub fn load(path: &Path) -> Result<Self> {
        let bytes = read_file(path).with_context(|| format!("{}", path.display()))?;
        Ok(Self::from_bytes(path.to_path_buf(), &bytes))
    }

    pub fn from_bytes(path: PathBuf, bytes: &[u8]) -> Self {
        Self::of(FileText::of(path, bytes))
    }

    pub fn of(text: FileText) -> Self {
        let mut b = Self::new(Some(text.path), text.lines, text.syntax);
        b.set_format(text.format);
        b.disk_hash = text.disk_hash;
        b.start_tree_sitter();
        b
    }

    #[cfg(test)]
    pub fn tree(&self) -> Option<&tree_sitter::Tree> {
        self.ts.as_ref()?.tree()
    }

    #[cfg(test)]
    pub fn sexp(&self) -> String {
        self.ts
            .as_ref()
            .map(treesitter::Parsed::sexp)
            .unwrap_or_default()
    }

    #[cfg(test)]
    pub fn shape(&self) -> treesitter::Shape {
        self.ts
            .as_ref()
            .map(treesitter::Parsed::shape)
            .unwrap_or_default()
    }

    #[cfg(test)]
    pub fn own(&self) -> (treesitter::Shape, String) {
        self.ts
            .as_ref()
            .map(treesitter::Parsed::own)
            .unwrap_or_default()
    }

    #[cfg(test)]
    pub fn groups(&self) -> Vec<treesitter::GroupShape> {
        self.ts
            .as_ref()
            .map(treesitter::Parsed::groups)
            .unwrap_or_default()
    }

    #[cfg(test)]
    pub fn root_bytes(&self) -> Option<Range<usize>> {
        self.ts.as_ref().and_then(treesitter::Parsed::root_bytes)
    }

    #[cfg(test)]
    pub(crate) fn without_tree_sitter(&mut self) {
        self.ts = None;
        self.clear_hl();
    }

    fn start_tree_sitter(&mut self) {
        self.ts = self
            .syntax
            .and_then(|s| treesitter::for_syntax(&s.name, self.path.as_deref(), &self.lines))
            .and_then(|lang| treesitter::Parsed::new(lang, &self.lines));
        self.clear_hl();
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        self.format().bytes_of(&self.lines)
    }

    pub fn format(&self) -> Format {
        Format {
            bom: self.bom,
            crlf: self.crlf,
            trailing_newline: self.trailing_newline,
            tabs: self.tabs,
            readonly: self.readonly,
        }
    }

    pub fn set_format(&mut self, f: Format) {
        (self.bom, self.crlf, self.trailing_newline) = (f.bom, f.crlf, f.trailing_newline);
        (self.tabs, self.readonly) = (f.tabs, f.readonly);
    }

    pub fn edited(&mut self, l: usize) {
        if self.ts.is_some() {
            self.ts_stale = true;
            self.hl.truncate(l);
            return;
        }
        let n = l / CHECKPOINT;
        if self.hl.len() <= n * CHECKPOINT {
            return;
        }
        self.hl.truncate(n * CHECKPOINT);
        self.state_before_every_checkpoint.truncate(n + 1);
        self.state_after_hl = self.state_before_every_checkpoint.last().cloned();
    }

    fn new(
        path: Option<PathBuf>,
        lines: Vec<String>,
        syntax: Option<&'static SyntaxReference>,
    ) -> Self {
        Self {
            path,
            lines,
            readonly: None,
            bom: false,
            crlf: false,
            trailing_newline: true,
            tabs: false,
            disk_hash: 0,
            hl: Vec::new(),
            syntax,
            state_after_hl: None,
            state_before_every_checkpoint: Vec::new(),
            ts: None,
            ts_stale: false,
        }
    }

    pub(crate) fn block(token: &str, mut lines: Vec<String>) -> Self {
        let bytes: usize = lines.iter().map(String::len).sum();
        let fits = lines.len() <= MAX_HL_LINES && bytes <= MAX_HL_BYTES;
        let syntax = fits.then(|| syntax_for_info(token, true)).flatten();
        if lines.is_empty() {
            lines.push(String::new());
        }
        let mut b = Self::new(None, lines, syntax);
        if fits {
            b.start_block_tree_sitter(token);
        }
        b
    }

    fn start_block_tree_sitter(&mut self, token: &str) {
        self.ts = treesitter::resolve_by_extension(token)
            .and_then(|lang| treesitter::Parsed::new(lang, &self.lines));
        self.clear_hl();
    }

    pub fn shown(&self, l: usize) -> &str {
        shown_str(&self.lines[l])
    }

    pub fn clips(line: &str) -> bool {
        line.len() > shown_bytes(line)
    }

    pub fn too_long(line: &str) -> bool {
        line.len() > MAX_SHOWN_BYTES
    }

    pub fn clear_hl(&mut self) {
        self.hl.clear();
        self.state_before_every_checkpoint.clear();
        self.state_after_hl = None;
    }

    pub fn trees_around(
        &mut self,
        from: tree_sitter::Point,
        to: tree_sitter::Point,
    ) -> Vec<tree_sitter::Tree> {
        match &mut self.ts {
            Some(ts) if !self.ts_stale => ts.trees_around(from, to),
            _ => Vec::new(),
        }
    }

    pub fn parsing(&self) -> bool {
        self.ts_stale || self.ts.as_ref().is_some_and(treesitter::Parsed::parsing)
    }

    pub fn parse_more(&mut self, budget: Option<Duration>) -> bool {
        let Some(ts) = &mut self.ts else { return false };
        if std::mem::take(&mut self.ts_stale) {
            ts.edit(&self.lines);
        }
        let Some(from) = ts.parse(budget) else {
            return false;
        };
        self.hl.truncate(from);
        true
    }

    pub fn highlight_to(&mut self, last: usize, theme: &Theme) {
        self.parse_more(Some(PARSE_STEP));
        self.paint_to(last, theme);
    }

    pub(crate) fn paint_to(&mut self, last: usize, theme: &Theme) {
        let last = last.min(self.lines.len().saturating_sub(1));
        if let Some(ts) = &mut self.ts {
            if !ts.has_tree() {
                return;
            }
            if self.hl.len() <= last {
                let mut styles = treesitter::Styles::new(theme);
                let from = self.hl.len();
                self.hl
                    .extend(ts.spans(&self.lines, from, last, &mut styles));
            }
            return;
        }
        let Some(syntax) = self.syntax else { return };
        if self.hl.len() > last {
            return;
        }
        let highlighter = Highlighter::new(&theme.syntect);
        let state = self.state_after_hl.get_or_insert_with(|| {
            (
                ParseState::new(syntax),
                HighlightState::new(&highlighter, ScopeStack::new()),
            )
        });
        while self.hl.len() <= last {
            if self.hl.len().is_multiple_of(CHECKPOINT)
                && self.state_before_every_checkpoint.len() == self.hl.len() / CHECKPOINT
            {
                self.state_before_every_checkpoint.push(state.clone());
            }
            let spans = line_spans(state, &self.lines[self.hl.len()], &highlighter);
            self.hl.push(spans);
        }
    }
}

fn line_spans(
    state: &mut (ParseState, HighlightState),
    raw: &str,
    highlighter: &Highlighter,
) -> Spans {
    if Buffer::too_long(raw) {
        return Vec::new();
    }
    let line = format!("{raw}\n");
    let ops = state.0.parse_line(&line, syntaxes()).unwrap_or_default();
    let mut spans = Vec::new();
    let mut at = 0usize;
    for (style, text) in HighlightIterator::new(&mut state.1, &ops, &line, highlighter) {
        let start = at;
        at += text.len();
        let end = at.min(raw.len());
        if start < end {
            spans.push((crate::theme::style(style), start..end));
        }
    }
    spans
}

pub fn read_file(path: &Path) -> Result<Vec<u8>> {
    if crate::real::device_or_pipe(path) {
        anyhow::bail!("not a regular file");
    }
    Ok(std::fs::read(path)?)
}

pub fn hash(bytes: &[u8]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut h);
    h.finish()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Reach {
    addr: usize,
    len: usize,
    cut: usize,
}

fn shown_bytes(line: &str) -> usize {
    REACHED
        .get()
        .filter(|r| (r.addr, r.len) == (line.as_ptr().addr(), line.len()))
        .map_or(MAX_SHOWN_BYTES, |r| r.cut)
}

pub fn reach(line: &str, col: usize) -> bool {
    let past = Buffer::clips(line) && col >= shown_str(line).len();
    if past {
        REACHED.set(Some(Reach {
            addr: line.as_ptr().addr(),
            len: line.len(),
            cut: col.saturating_add(MAX_SHOWN_BYTES),
        }));
    }
    past
}

pub fn reached() -> Option<Reach> {
    REACHED.get()
}

pub fn restore_reach(r: Option<Reach>) -> bool {
    REACHED.replace(r) != r
}

pub(crate) fn shown_str(s: &str) -> &str {
    s.get(..floor_char_boundary(s, shown_bytes(s)))
        .unwrap_or_default()
}

fn floor_char_boundary(s: &str, max: usize) -> usize {
    if s.len() <= max {
        return s.len();
    }
    let mut i = max;
    while !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

fn syntax_for(path: &Path, text: &str) -> &'static SyntaxReference {
    let set = syntaxes();
    let found = by_name(path, text)
        .or_else(|| set.find_syntax_by_first_line(text.lines().next().unwrap_or_default()))
        .unwrap_or_else(|| set.find_syntax_plain_text());
    with_bash(found)
}

const BLOCK_NAMES: &[(&str, &str)] = &[
    ("shell", "Bourne Again Shell (bash)"),
    ("console", "Bourne Again Shell (bash)"),
    ("objc", "Objective-C"),
];

pub(crate) fn syntax_for_info(word: &str, block_names: bool) -> Option<&'static SyntaxReference> {
    let set = syntaxes();
    let mut word = word;
    for _ in 0..2 {
        match word.split_once(':') {
            Some((n, rest)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => {
                word = rest;
            }
            _ => break,
        }
    }
    let file = word.rsplit('/').next().unwrap_or(word);
    let key = file.rsplit_once('.').map_or(file, |(_, ext)| ext);
    if key.is_empty() {
        return None;
    }
    let found = BLOCK_NAMES
        .iter()
        .filter(|_| block_names)
        .find(|(name, _)| name.eq_ignore_ascii_case(key))
        .map(|(_, grammar)| *grammar)
        .or_else(|| known_file(file))
        .or_else(|| known_file(&format!("block.{key}")))
        .and_then(|grammar| set.find_syntax_by_name(grammar))
        .or_else(|| set.find_syntax_by_token(key))?;
    Some(with_bash(found))
}

pub(crate) fn by_name(path: &Path, text: &str) -> Option<&'static SyntaxReference> {
    let set = syntaxes();
    let matlab = path.extension().is_some_and(|e| e == "m") && !crate::search::objc_m(text);
    known_name(path)
        .or_else(|| matlab.then_some("MATLAB"))
        .and_then(|name| set.find_syntax_by_name(name))
        .or_else(|| set.find_syntax_for_file(path).ok().flatten())
}

fn with_bash(found: &'static SyntaxReference) -> &'static SyntaxReference {
    match found.name.as_str() {
        "Dockerfile" => syntaxes()
            .find_syntax_by_name("Dockerfile (with bash)")
            .unwrap_or(found),
        _ => found,
    }
}

pub(crate) const BASH_FILES: &[&str] = &[
    ".bashrc",
    "bashrc",
    "bash.bashrc",
    ".bash_profile",
    ".bash-profile",
    ".bash_login",
    ".bash_logout",
    ".bash-logout",
    ".bash_aliases",
    ".bash-aliases",
    ".profile",
];

fn known_name(path: &Path) -> Option<&'static str> {
    let name = path.file_name()?.to_str()?;
    known_file(name).or_else(|| {
        BASH_FILES
            .contains(&name)
            .then_some("Bourne Again Shell (bash)")
    })
}

fn known_file(name: &str) -> Option<&'static str> {
    let ext = name.rsplit_once('.').map_or("", |(_, ext)| ext);
    Some(match (name, ext) {
        (_, "dockerignore") | ("CODEOWNERS", _) => "Git Ignore",
        ("Containerfile", _) => "Dockerfile",
        _ if name.starts_with("Dockerfile.") || name.starts_with("Containerfile.") => "Dockerfile",
        (_, "jsonc") => "JSON",
        (_, "psql" | "pgsql" | "mysql") => "SQL",
        (_, "rbi") | ("Dangerfile", _) => "Ruby",
        (_, "h") => "C++",
        (".npmrc", _) | (_, "service" | "timer" | "socket") => "INI",
        ("Procfile" | "yarn.lock", _) => "YAML",
        ("WORKSPACE" | "WORKSPACE.bzlmod" | "Tiltfile" | "BUILD" | "BUCK", _)
        | (_, "star" | "starlark" | "sky" | "ipd" | "bxl" | "BUILD") => "Python",
        (_, "mdx") => "Markdown",
        (_, "nginx") => "nginx",
        (_, "astro") => "TypeScriptReact",
        (_, "mill") => "Scala",
        (_, "fs") => "F#",
        (".Rprofile", _) => "R",
        (_, "bb") => "Clojure",
        (_, "asd") | (".emacs", _) => "Lisp",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load(bytes: &[u8]) -> Buffer {
        Buffer::from_bytes(PathBuf::from("x"), bytes)
    }

    #[test]
    fn a_code_block_is_highlighted_as_a_file_of_its_language() {
        let theme = crate::theme::load(crate::theme::DEFAULT).unwrap();
        let text = "FROM alpine\nRUN echo \"hi\" && ls $HOME\n";
        let mut file = Buffer::from_bytes(PathBuf::from("Dockerfile"), text.as_bytes());
        file.highlight_to(1, &theme);
        let lines: Vec<String> = text.lines().map(String::from).collect();
        let mut block = Buffer::block("dockerfile", lines);
        block.highlight_to(1, &theme);
        assert_eq!(block.hl, file.hl);
        assert!(block.hl[1].len() > 10, "the shell after RUN is scoped");
        let name = |token: &str| Buffer::block(token, vec![]).syntax.map(|s| s.name.as_str());
        assert_eq!(name("rs"), Some("Rust"));
        assert_eq!(name("rust"), Some("Rust"));
        assert_eq!(name("shell"), Some("Bourne Again Shell (bash)"));
        assert_eq!(name("no-such-language"), None);
        assert_eq!(name(""), None);
    }

    #[test]
    fn a_code_block_is_named_by_its_info_string() {
        let name = |token: &str| Buffer::block(token, vec![]).syntax.map(|s| s.name.as_str());
        assert_eq!(name("12:15:src/main.rs"), Some("Rust"));
        assert_eq!(name("src/main.rs"), Some("Rust"));
        assert_eq!(name("12:15:Dockerfile"), Some("Dockerfile (with bash)"));
        assert_eq!(name("Containerfile"), Some("Dockerfile (with bash)"));
        assert_eq!(name("console"), Some("Bourne Again Shell (bash)"));
        assert_eq!(name("objc"), Some("Objective-C"));
        for plain in ["", "日本語", "a/../b", "12:15:", ":::"] {
            assert_eq!(name(plain), None, "{plain:?}");
        }
        for file in ["x.shell", "x.console", "x.objc"] {
            let b = Buffer::from_bytes(PathBuf::from(file), b"echo hi\n");
            assert_eq!(
                b.syntax.map(|s| s.name.as_str()),
                Some("Plain Text"),
                "the names blocks use change nothing for files: {file}"
            );
        }
    }

    #[test]
    fn a_code_block_past_the_limits_is_plain() {
        let many = vec!["x".to_owned(); MAX_HL_LINES + 1];
        assert!(Buffer::block("rust", many).syntax.is_none());
        let big = vec!["x".repeat(MAX_HL_BYTES + 1)];
        assert!(Buffer::block("rust", big).syntax.is_none());
        assert!(Buffer::block("rust", vec!["x".into()]).syntax.is_some());
    }

    #[test]
    fn a_code_block_grammar_is_never_read_from_a_file() {
        struct Gone(PathBuf);
        impl Drop for Gone {
            fn drop(&mut self) {
                drop(std::fs::remove_file(&self.0));
            }
        }
        let token = format!("zz{}", std::process::id());
        let stray = PathBuf::from(format!("block.{token}"));
        std::fs::write(&stray, "#!/bin/bash\n").unwrap();
        let _gone = Gone(stray);
        assert!(
            Buffer::block(&token, vec!["echo hi".into()])
                .syntax
                .is_none()
        );
    }

    #[test]
    fn a_code_block_line_too_long_to_show_is_not_parsed() {
        let theme = crate::theme::load(crate::theme::DEFAULT).unwrap();
        let huge = format!("{{\"a\": \"{}\"}}", "x".repeat(1 << 20));
        let mut block = Buffer::block("json", vec![huge, "{\"b\": 1}".to_owned()]);
        block.highlight_to(1, &theme);
        assert_eq!(block.hl[0], [] as [(Style, Range<usize>); 0]);
        assert!(
            !block.hl[1].is_empty(),
            "the lines below keep their colours"
        );
    }

    #[test]
    fn lua_highlights_with_every_shipped_theme() {
        let src =
            "-- doc\nlocal M = {}\n\nfunction M.setup(opts)\n  return opts\nend\n\nreturn M\n";
        for name in crate::theme::names() {
            let theme = crate::theme::load(name).unwrap();
            let mut b = Buffer::from_bytes(PathBuf::from("init.lua"), src.as_bytes());
            assert_eq!(b.syntax.map(|s| s.name.as_str()), Some("Lua"), "{name}");
            b.highlight_to(3, &theme);
            let colours: std::collections::HashSet<_> =
                b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
            assert!(
                colours.len() > 1,
                "init.lua {name}: everything is one colour"
            );
        }
    }

    #[test]
    fn markdown_highlights_with_every_shipped_theme() {
        let src = "# Notes\n\nSee the [README](../README.md#languages) and `src/main.rs`.\n";
        for file in ["notes.md", "notes.markdown", "page.mdx"] {
            for name in crate::theme::names_colouring_every_language() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(
                    b.syntax.map(|s| s.name.as_str()),
                    Some("Markdown"),
                    "{file} {name}"
                );
                b.parse_more(None);
                b.highlight_to(3, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn elixir_highlights_with_every_shipped_theme() {
        let src =
            "# doc\ndefmodule Ledger do\n  @timeout 5_000\n\n  def parse(raw), do: raw\nend\n";
        for file in ["ledger.ex", "mix.exs"] {
            for name in crate::theme::names() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(
                    b.syntax.map(|s| s.name.as_str()),
                    Some("Elixir"),
                    "{file} {name}"
                );
                b.highlight_to(3, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn erlang_highlights_with_every_shipped_theme() {
        let src = "% doc\n-module(ledger).\n\nparse(Raw) -> {ok, Raw}.\n";
        for file in ["ledger.erl", "ledger.hrl", "ledger.escript"] {
            for name in crate::theme::names() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(
                    b.syntax.map(|s| s.name.as_str()),
                    Some("Erlang"),
                    "{file} {name}"
                );
                b.highlight_to(3, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn zig_highlights_with_every_shipped_theme() {
        let src =
            "// doc\nconst std = @import(\"std\");\n\npub fn main() !void {\n    _ = std;\n}\n";
        for file in ["ledger.zig", "build.zig.zon"] {
            for name in crate::theme::names() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(
                    b.syntax.map(|s| s.name.as_str()),
                    Some("Zig"),
                    "{file} {name}"
                );
                b.highlight_to(3, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn a_dot_m_is_coloured_as_matlab_or_objective_c_by_its_text() {
        for (file, text, lang) in [
            ("setup.m", "% VL_SETUP\nfunction p = setup()\n", "MATLAB"),
            (
                "Shop.m",
                "#import \"Shop.h\"\n@implementation Shop\n@end\n",
                "Objective-C",
            ),
            ("only_c.m", "#include <stdio.h>\nint x;\n", "Objective-C"),
            ("empty.m", "", "Objective-C"),
        ] {
            let b = Buffer::from_bytes(PathBuf::from("/nowhere").join(file), text.as_bytes());
            assert_eq!(b.syntax.map(|s| s.name.as_str()), Some(lang), "{file}");
        }
    }

    #[test]
    fn c_and_cpp_highlight_with_every_shipped_theme() {
        let src = "// doc\n#include <stdio.h>\n\nstruct invoice { int total; };\n\nint main(void) {\n    return 0;\n}\n";
        for (file, lang) in [
            ("invoice.c", "C"),
            ("ledger.cc", "C++"),
            ("ledger.cpp", "C++"),
            ("ledger.cxx", "C++"),
            ("ledger.hpp", "C++"),
            ("ledger.hh", "C++"),
            ("ledger.hxx", "C++"),
            ("invoice.h", "C++"),
            ("Invoice.m", "Objective-C"),
            ("Invoice.mm", "Objective-C++"),
        ] {
            for name in crate::theme::names() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(
                    b.syntax.map(|s| s.name.as_str()),
                    Some(lang),
                    "{file} {name}"
                );
                b.highlight_to(3, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn keeps_tabs_and_round_trips_line_endings() {
        let b = load(b"a\tb\r\nc\n");
        assert_eq!(b.lines, vec!["a\tb", "c"]);
        assert_eq!(b.to_bytes(), b"a\tb\r\nc\r\n");
        assert_eq!(load(b"x").to_bytes(), b"x");
        assert_eq!(load(b"").to_bytes(), b"");
        assert_eq!(load(b"\n").to_bytes(), b"\n");
        assert!(load(b"\tx\n").tabs);
        assert!(!load(b"    x\n").tabs);
    }

    #[test]
    fn mixed_line_endings_are_read_only() {
        for mixed in ["a\r\nb\n", "x\r", "a\r\r\n"] {
            assert_eq!(
                load(mixed.as_bytes()).readonly,
                Some("mixed line endings"),
                "{mixed:?}"
            );
        }
        for clean in ["a\r\nb\r\n", "a\nb\n", "a\nb", "", "\n"] {
            assert_eq!(load(clean.as_bytes()).readonly, None, "{clean:?}");
        }
    }

    #[test]
    fn edits_re_highlight_from_the_last_checkpoint() {
        let theme = crate::theme::load("tokyonight-moon").unwrap();
        let src = "x = 1\n".repeat(200);
        let mut b = Buffer::from_bytes(PathBuf::from("a.py"), src.as_bytes());
        b.without_tree_sitter();
        b.highlight_to(199, &theme);
        assert_eq!(b.state_before_every_checkpoint.len(), 4);
        b.lines[150] = "# comment".into();
        b.edited(150);
        assert_eq!(b.hl.len(), 128);
        assert_eq!(b.state_before_every_checkpoint.len(), 3);
        b.highlight_to(199, &theme);
        assert_eq!(b.hl.len(), 200);
        assert_ne!(b.hl[150][0].0.fg, b.hl[151][0].0.fg);
        b.edited(5000);
        assert_eq!(
            b.hl.len(),
            200,
            "editing below the highlighted prefix forgets nothing"
        );
    }

    #[test]
    fn empty_file_has_one_line() {
        assert_eq!(load(b"").lines, vec![""]);
        assert_eq!(load(b"\n").lines, vec![""]);
    }

    #[test]
    fn binary_has_no_text() {
        let b = load(b"ELF\0\x01\x02");
        assert_eq!(b.lines, vec![""]);
        assert!(b.syntax.is_none());
        assert!(b.binary());
        assert_eq!(b.readonly, Some("binary file"));
        assert!(!load(b"").binary());
    }

    #[test]
    fn invalid_utf8_is_lossy() {
        let b = load(b"a\xffb");
        assert_eq!(b.lines, vec!["a\u{fffd}b"]);
        assert_eq!(b.readonly, Some("not UTF-8"));
    }

    #[test]
    fn huge_files_are_not_highlighted() {
        let text = "x\n".repeat(MAX_HL_LINES + 1);
        let mut b = Buffer::from_bytes(PathBuf::from("big.rs"), text.as_bytes());
        assert!(b.syntax.is_none());
        b.highlight_to(10, &crate::theme::load("tokyonight-moon").unwrap());
        assert_eq!(b.hl, [] as [Vec<(Style, Range<usize>)>; 0]);
    }

    #[test]
    fn clearing_the_highlighting_repaints_in_another_theme() {
        let (dark, light) = (
            crate::theme::load("tokyonight-moon").unwrap(),
            crate::theme::load("ayu-light").unwrap(),
        );
        let src = b"// hi\nfn main() {}\n";
        let painted = |theme| {
            let mut b = Buffer::from_bytes(PathBuf::from("a.rs"), src);
            b.highlight_to(1, theme);
            b.hl
        };
        assert_ne!(painted(&dark), painted(&light));
        let mut b = Buffer::from_bytes(PathBuf::from("a.rs"), src);
        b.highlight_to(1, &dark);
        b.clear_hl();
        b.highlight_to(1, &light);
        assert_eq!(b.hl, painted(&light));
    }

    #[test]
    fn highlights_a_prefix_with_in_range_spans() {
        let theme = crate::theme::load("tokyonight-moon").unwrap();
        let src = "// hi\nfn main() {\n    let s = \"x\";\n}\n";
        let mut b = Buffer::from_bytes(PathBuf::from("a.rs"), src.as_bytes());
        b.highlight_to(1, &theme);
        assert_eq!(b.hl.len(), 2, "only the requested prefix is parsed");
        b.highlight_to(3, &theme);
        assert_eq!(b.hl.len(), 4);
        for (line, spans) in b.lines.iter().zip(&b.hl) {
            assert!(!spans.is_empty() || line.is_empty());
            assert!(spans.iter().all(|(_, r)| r.end <= line.len()), "{line:?}");
        }
        assert_ne!(
            b.hl[0][0].0.fg, b.hl[1][0].0.fg,
            "a comment and a keyword end up the same colour"
        );
    }

    #[test]
    fn rust_highlights_with_every_shipped_theme() {
        let src = "/// doc\npub struct Order { n: u32 }\nfn main() { let s = \"x\"; }\n";
        for name in crate::theme::names() {
            let theme = crate::theme::load(name).unwrap();
            let mut b = Buffer::from_bytes(PathBuf::from("a.rs"), src.as_bytes());
            assert_eq!(b.syntax.map(|s| s.name.as_str()), Some("Rust"), "{name}");
            b.highlight_to(2, &theme);
            let colours: std::collections::HashSet<_> =
                b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
            assert!(colours.len() > 1, "{name}: everything is one colour");
        }
    }

    #[test]
    fn sql_highlights_with_every_shipped_theme() {
        let src =
            "-- doc\nCREATE TABLE public.orders (id serial);\nSELECT 'x' FROM public.orders;\n";
        for file in ["a.sql", "b.psql", "c.pgsql", "d.mysql", "e.ddl", "f.dml"] {
            for name in crate::theme::names() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(
                    b.syntax.map(|s| s.name.as_str()),
                    Some("SQL"),
                    "{file} {name}"
                );
                b.highlight_to(2, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn web_highlights_with_every_shipped_theme() {
        let sheet = "/* doc */\n.btn-primary:hover {\n  color: var(--brand, #000);\n}\n";
        let html = "<!-- doc -->\n<button class=\"btn\" id=\"main\">OK</button>\n";
        let files = [
            ("a.css", "CSS", sheet),
            ("b.scss", "SCSS", sheet),
            ("c.sass", "Sass", "// doc\n.btn\n  color: $brand\n"),
            ("d.less", "Less", sheet),
            ("e.html", "HTML", html),
            ("f.htm", "HTML", html),
        ];
        for (file, syntax, src) in files {
            for name in crate::theme::names() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(
                    b.syntax.map(|s| s.name.as_str()),
                    Some(syntax),
                    "{file} {name}"
                );
                b.highlight_to(2, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn graphql_highlights_with_every_shipped_theme() {
        let src = "# doc\ntype User {\n  email: String! @deprecated(reason: \"x\")\n}\n";
        for file in ["a.graphql", "b.graphqls", "c.gql"] {
            for name in crate::theme::names() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(
                    b.syntax.map(|s| s.name.as_str()),
                    Some("GraphQL"),
                    "{file} {name}"
                );
                b.highlight_to(3, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn proto_highlights_with_every_shipped_theme() {
        let src = "// doc\nsyntax = \"proto3\";\nmessage User {\n  string id = 1;\n}\n";
        for name in crate::theme::names() {
            let theme = crate::theme::load(name).unwrap();
            let mut b = Buffer::from_bytes(PathBuf::from("user.proto"), src.as_bytes());
            assert_eq!(
                b.syntax.map(|s| s.name.as_str()),
                Some("Protocol Buffer"),
                "{name}"
            );
            b.highlight_to(4, &theme);
            let colours: std::collections::HashSet<_> =
                b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
            assert!(colours.len() > 1, "{name}: everything is one colour");
        }
    }

    #[test]
    fn ts_and_js_highlight_with_every_shipped_theme() {
        let src = "// doc\nexport class Order { n = 1 }\nfunction main() { const s = \"x\"; }\n";
        for (file, lang) in [
            ("a.ts", "TypeScript"),
            ("b.tsx", "TypeScriptReact"),
            ("c.js", "JavaScript (Babel)"),
        ] {
            for name in crate::theme::names() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(
                    b.syntax.map(|s| s.name.as_str()),
                    Some(lang),
                    "{file} {name}"
                );
                b.highlight_to(2, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn components_highlight_with_every_shipped_theme() {
        for (file, lang, src) in [
            (
                "A.vue",
                "Vue Component",
                "<script setup lang=\"ts\">\nconst n = 1\n</script>\n<template><p>{{ n }}</p></template>\n",
            ),
            (
                "B.svelte",
                "Svelte",
                "<script lang=\"ts\">\nlet n = 1\n</script>\n<p class=\"a\">{n}</p>\n",
            ),
            (
                "C.astro",
                "TypeScriptReact",
                "---\nimport Card from \"./Card.astro\";\nconst title = \"x\";\n---\n<h1>{title}</h1>\n",
            ),
        ] {
            for name in crate::theme::names_colouring_every_language() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(
                    b.syntax.map(|s| s.name.as_str()),
                    Some(lang),
                    "{file} {name}"
                );
                b.highlight_to(4, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn jvm_languages_highlight_with_every_shipped_theme() {
        for (file, lang, src) in [
            (
                "Invoice.java",
                "Java",
                "// doc\npublic final class Invoice {\n    private int n = 1;\n}\n",
            ),
            (
                "app.kt",
                "Kotlin",
                "// doc\ndata class Order(val id: String)\nfun main() { val s = \"x\" }\n",
            ),
            (
                "build.gradle.kts",
                "Kotlin",
                "// doc\nplugins { kotlin(\"jvm\") version \"2.0.0\" }\n",
            ),
            (
                "Ledger.scala",
                "Scala",
                "// doc\nobject Ledger:\n  def total(xs: List[Long]): Long = xs.sum\n",
            ),
            ("build.sbt", "Scala", "// doc\nlazy val core = project\n"),
            ("run.sc", "Scala", "// doc\nval limit = 10\n"),
            (
                "build.mill",
                "Scala",
                "// doc\nobject core extends ScalaModule\n",
            ),
            (
                "Ledger.groovy",
                "Groovy",
                "// doc\nclass Ledger {\n    def total(xs) { xs.sum() }\n}\n",
            ),
            ("run.gvy", "Groovy", "// doc\ndef limit = 10\n"),
            (
                "build.gradle",
                "Groovy",
                "// doc\ntask docs(type: Copy) { from 'docs' }\n",
            ),
            ("Jenkinsfile", "Groovy", "// doc\nnode { sh 'make' }\n"),
            (
                "release.jenkinsfile",
                "Groovy",
                "// doc\nnode { sh 'make' }\n",
            ),
        ] {
            for name in crate::theme::names() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(
                    b.syntax.map(|s| s.name.as_str()),
                    Some(lang),
                    "{file} {name}"
                );
                b.highlight_to(1, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn csharp_highlights_with_every_shipped_theme() {
        let src = "// doc\npublic sealed class Invoice\n{\n    private const int Limit = 10;\n}\n";
        for file in ["Invoice.cs", "build.csx"] {
            for name in crate::theme::names() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(
                    b.syntax.map(|s| s.name.as_str()),
                    Some("C#"),
                    "{file} {name}"
                );
                b.highlight_to(3, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn swift_highlights_with_every_shipped_theme() {
        let src = "// doc\npublic final class Session {\n    private let queue = \"main\"\n}\n";
        for name in crate::theme::names() {
            let theme = crate::theme::load(name).unwrap();
            let mut b = Buffer::from_bytes(PathBuf::from("Session.swift"), src.as_bytes());
            assert_eq!(b.syntax.map(|s| s.name.as_str()), Some("Swift"), "{name}");
            b.highlight_to(2, &theme);
            let colours: std::collections::HashSet<_> =
                b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
            assert!(colours.len() > 1, "{name}: everything is one colour");
        }
    }

    #[test]
    fn php_highlights_with_every_shipped_theme() {
        let src = "<?php\n\nfinal class Invoice\n{\n    public const LIMIT = 10;\n}\n";
        for file in ["Invoice.php", "show.phtml"] {
            for name in crate::theme::names_colouring_every_language() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(
                    b.syntax.map(|s| s.name.as_str()),
                    Some("PHP"),
                    "{file} {name}"
                );
                b.highlight_to(4, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn ruby_highlights_with_every_shipped_theme() {
        let src = "# doc\nclass Invoice\n  def total\n    @rows.sum\n  end\nend\n";
        for file in [
            "invoice.rb",
            "Rakefile",
            "Gemfile",
            "config.ru",
            "merl.gemspec",
            "tasks.rake",
            "Vagrantfile",
            "invoice.rbi",
            "Dangerfile",
        ] {
            for name in crate::theme::names() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(
                    b.syntax.map(|s| s.name.as_str()),
                    Some("Ruby"),
                    "{file} {name}"
                );
                b.highlight_to(2, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn shell_highlights_with_every_shipped_theme() {
        let src = "#!/usr/bin/env bash\n# doc\nbuild() { echo \"$ROOT\"; }\n";
        for file in [
            "a.sh", "b.bash", "c.zsh", "d.ksh", ".bashrc", ".zshrc", ".profile", "install",
        ] {
            for name in crate::theme::names() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(
                    b.syntax.map(|s| s.name.as_str()),
                    Some("Bourne Again Shell (bash)"),
                    "{file} {name}"
                );
                b.highlight_to(2, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn a_bash_startup_file_without_a_shebang_is_coloured_as_a_bash_script() {
        let theme = crate::theme::load(crate::theme::DEFAULT).unwrap();
        let painted = |file: &str| {
            let src = b"export EDITOR=merl\nmkd() {\n  mkdir -p \"$1\"\n}\n";
            let mut b = Buffer::from_bytes(PathBuf::from(file), src);
            b.parse_more(None);
            b.paint_to(usize::MAX, &theme);
            (b.language().map(String::from), b.sexp(), b.hl)
        };
        let script = painted("a.sh");
        assert_eq!(script.0.as_deref(), Some("Bourne Again Shell (bash)"));
        assert!(script.1.contains("(function_definition "), "{}", script.1);
        for file in [
            ".bashrc",
            "bashrc",
            "/etc/bashrc",
            "bash.bashrc",
            "/etc/bash.bashrc",
            ".bash_profile",
            ".bash-profile",
            ".bash_login",
            ".bash_logout",
            ".bash-logout",
            ".bash_aliases",
            ".bash-aliases",
            ".profile",
        ] {
            assert_eq!(painted(file), script, "{file}");
        }
        for file in [".bash_history", ".bash-history", ".bash-login", "my.bashrc"] {
            assert_eq!(painted(file).0.as_deref(), Some("Plain Text"), "{file}");
        }
        assert!(Buffer::block("bashrc", vec![]).syntax.is_none());
    }

    #[test]
    fn dart_highlights_with_every_shipped_theme() {
        let src = "/// doc\nclass Cart {\n  int total = 0;\n  String label() => '$total';\n}\n";
        for name in crate::theme::names() {
            let theme = crate::theme::load(name).unwrap();
            let mut b = Buffer::from_bytes(PathBuf::from("cart.dart"), src.as_bytes());
            assert_eq!(b.syntax.map(|s| s.name.as_str()), Some("Dart"), "{name}");
            b.highlight_to(4, &theme);
            let colours: std::collections::HashSet<_> =
                b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
            assert!(colours.len() > 1, "{name}: everything is one colour");
        }
    }

    #[test]
    fn powershell_highlights_with_every_shipped_theme() {
        let src = "# doc\nfunction Get-ShopUser {\n    param([string]$Id)\n    \"user $Id\"\n}\n";
        for file in ["a.ps1", "b.psm1", "c.psd1"] {
            for name in crate::theme::names() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(
                    b.syntax.map(|s| s.name.as_str()),
                    Some("PowerShell"),
                    "{file} {name}"
                );
                b.highlight_to(4, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn cmake_highlights_with_every_shipped_theme() {
        let src = "# doc\nfunction(shop_add_library name)\n  add_library(${name} STATIC)\nendfunction()\n";
        for file in ["CMakeLists.txt", "cmake/Shop.cmake"] {
            for name in crate::theme::names() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(
                    b.syntax.map(|s| s.name.as_str()),
                    Some("CMake"),
                    "{file} {name}"
                );
                b.parse_more(None);
                b.highlight_to(4, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn julia_highlights_with_every_shipped_theme() {
        let src = "# doc\nfunction total(xs)\n    m = \"shop\"\n    sum(xs)\nend\n";
        for name in crate::theme::names() {
            let theme = crate::theme::load(name).unwrap();
            let mut b = Buffer::from_bytes(PathBuf::from("src/money.jl"), src.as_bytes());
            assert_eq!(b.syntax.map(|s| s.name.as_str()), Some("Julia"), "{name}");
            b.highlight_to(5, &theme);
            let colours: std::collections::HashSet<_> =
                b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
            assert!(colours.len() > 1, "{name}: everything is one colour");
        }
    }

    #[test]
    fn lisp_highlights_with_every_shipped_theme() {
        let cases = [
            (
                "src/shop/money.clj",
                "Clojure",
                "(ns shop.money)\n(defn f [x] \"doc\" x)\n",
            ),
            ("bb.bb", "Clojure", "(ns tasks)\n(defn f [x] \"doc\" x)\n"),
            ("shop.el", "Lisp", "; doc\n(defun f (x) \"doc\" x)\n"),
            (".emacs", "Lisp", "; doc\n(defun f (x) \"doc\" x)\n"),
            ("shop.scm", "Lisp", "; doc\n(define (f x) \"doc\" x)\n"),
            (
                "shop.rkt",
                "Racket",
                "#lang racket\n(define (f x) \"doc\" x)\n",
            ),
            ("shop.lisp", "Lisp", "; doc\n(defun f (x) \"doc\" x)\n"),
            (
                "shop.asd",
                "Lisp",
                "; doc\n(defsystem \"shop\" :depends-on ())\n",
            ),
        ];
        for (file, syntax, src) in cases {
            for name in crate::theme::names_colouring_every_language() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(b.syntax.map(|s| s.name.as_str()), Some(syntax), "{file}");
                b.highlight_to(2, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn nix_highlights_with_every_shipped_theme() {
        let src = "# doc\n{ pkgs, ... }:\nlet\n  name = \"shop\";\nin pkgs.hello\n";
        for name in crate::theme::names() {
            let theme = crate::theme::load(name).unwrap();
            let mut b = Buffer::from_bytes(PathBuf::from("hosts/web.nix"), src.as_bytes());
            assert_eq!(b.syntax.map(|s| s.name.as_str()), Some("Nix"), "{name}");
            b.highlight_to(5, &theme);
            let colours: std::collections::HashSet<_> =
                b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
            assert!(colours.len() > 1, "{name}: everything is one colour");
        }
    }

    #[test]
    fn haskell_highlights_with_every_shipped_theme() {
        let src = "-- | doc\nmodule Shop.Money where\n\nformatPrice :: Money -> String\nformatPrice (Money c) = show c\n";
        for name in crate::theme::names() {
            let theme = crate::theme::load(name).unwrap();
            let mut b = Buffer::from_bytes(PathBuf::from("src/Shop/Money.hs"), src.as_bytes());
            assert_eq!(b.syntax.map(|s| s.name.as_str()), Some("Haskell"), "{name}");
            b.highlight_to(5, &theme);
            let colours: std::collections::HashSet<_> =
                b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
            assert!(colours.len() > 1, "{name}: everything is one colour");
        }
    }

    #[test]
    fn ocaml_highlights_with_every_shipped_theme() {
        let src = "(* doc *)\ntype t = { cents : int }\nlet format_price { cents } =\n  Printf.sprintf \"%d\" cents\n";
        for file in ["lib/money.ml", "lib/money.mli"] {
            for name in crate::theme::names() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(
                    b.syntax.map(|s| s.name.as_str()),
                    Some("OCaml"),
                    "{file} {name}"
                );
                b.highlight_to(4, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn fsharp_highlights_with_every_shipped_theme() {
        let src =
            "// doc\nmodule Shop.Money\n\nlet formatPrice (m: Money) = sprintf \"%d\" m.Cents\n";
        for file in ["src/Money.fs", "src/Money.fsi", "build.fsx"] {
            for name in crate::theme::names() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(
                    b.syntax.map(|s| s.name.as_str()),
                    Some("F#"),
                    "{file} {name}"
                );
                b.highlight_to(4, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn r_highlights_with_every_shipped_theme() {
        let src =
            "# doc\nformat_price <- function(cents) {\n  sprintf(\"$%.2f\", cents / 100)\n}\n";
        for file in ["R/money.R", "R/money.r", ".Rprofile"] {
            for name in crate::theme::names() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(
                    b.syntax.map(|s| s.name.as_str()),
                    Some("R"),
                    "{file} {name}"
                );
                b.highlight_to(4, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn perl_highlights_with_every_shipped_theme() {
        let src = "package Shop::Order;\n# doc\nsub total {\n    my $self = shift;\n    return $self->{total} // 0;\n}\n";
        for path in ["lib/Shop/Order.pm", "bin/report.pl", "t/order.t"] {
            for name in crate::theme::names() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(path), src.as_bytes());
                assert_eq!(b.syntax.map(|s| s.name.as_str()), Some("Perl"), "{path}");
                b.highlight_to(6, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{name}: everything is one colour");
            }
        }
    }

    #[test]
    fn gdscript_highlights_with_every_shipped_theme() {
        let src = "## doc\nclass_name Player\nsignal died\nfunc hit(amount: int) -> void:\n\tprint(\"ouch\")\n";
        for name in crate::theme::names() {
            let theme = crate::theme::load(name).unwrap();
            let mut b = Buffer::from_bytes(PathBuf::from("actors/player.gd"), src.as_bytes());
            assert_eq!(
                b.syntax.map(|s| s.name.as_str()),
                Some("GDScript (Godot Engine)"),
                "{name}"
            );
            b.highlight_to(5, &theme);
            let colours: std::collections::HashSet<_> =
                b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
            assert!(colours.len() > 1, "{name}: everything is one colour");
        }
    }

    #[test]
    fn solidity_highlights_with_every_shipped_theme() {
        let src = "// doc\ncontract Shop {\n    uint256 public total = 1;\n    function mint() external {}\n}\n";
        for name in crate::theme::names() {
            let theme = crate::theme::load(name).unwrap();
            let mut b = Buffer::from_bytes(PathBuf::from("contracts/Shop.sol"), src.as_bytes());
            assert_eq!(
                b.syntax.map(|s| s.name.as_str()),
                Some("Solidity"),
                "{name}"
            );
            b.highlight_to(5, &theme);
            let colours: std::collections::HashSet<_> =
                b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
            assert!(colours.len() > 1, "{name}: everything is one colour");
        }
    }

    #[test]
    fn starlark_highlights_as_python_with_every_shipped_theme() {
        let src =
            "# doc\nload(\"//tools:defs.bzl\", \"shop_binary\")\n\ndef shop(name):\n    pass\n";
        for file in [
            "BUILD",
            "api/BUILD.bazel",
            "tools/defs.bzl",
            "x.star",
            "BUCK",
        ] {
            for name in crate::theme::names() {
                let theme = crate::theme::load(name).unwrap();
                let mut b = Buffer::from_bytes(PathBuf::from(file), src.as_bytes());
                assert_eq!(b.syntax.map(|s| s.name.as_str()), Some("Python"), "{file}");
                b.highlight_to(5, &theme);
                let colours: std::collections::HashSet<_> =
                    b.hl.iter().flatten().map(|(s, _)| s.fg).collect();
                assert!(colours.len() > 1, "{file} {name}: everything is one colour");
            }
        }
    }

    #[test]
    fn highlighting_stops_past_30_000_lines_or_4_mib() {
        let lines = |n: usize, len: usize| vec!["x".repeat(len); n];
        assert!(Buffer::block("rust", lines(30_000, 1)).syntax.is_some());
        assert!(Buffer::block("rust", lines(30_001, 1)).syntax.is_none());
        assert!(Buffer::block("rust", lines(4, 1 << 20)).syntax.is_some());
        let over = [lines(4, 1 << 20), lines(1, 1)].concat();
        assert!(Buffer::block("rust", over).syntax.is_none());
    }

    #[test]
    fn a_line_is_shown_up_to_20_000_bytes() {
        assert_eq!(load("x".repeat(20_000).as_bytes()).shown(0).len(), 20_000);
        assert_eq!(load("x".repeat(20_001).as_bytes()).shown(0).len(), 20_000);
        assert!(!Buffer::clips(&"x".repeat(20_000)));
        assert!(Buffer::clips(&"x".repeat(20_001)));
    }

    #[test]
    fn shown_clips_a_huge_line_on_a_char_boundary() {
        let text = "漢".repeat(MAX_SHOWN_BYTES / 3 + 1);
        let b = load(text.as_bytes());
        assert_eq!(b.shown(0).len(), MAX_SHOWN_BYTES / 3 * 3);
        assert_eq!(load(b"short").shown(0), "short");
    }

    #[test]
    fn a_line_longer_than_shown_is_not_parsed_and_the_lines_below_keep_their_colours() {
        let theme = crate::theme::load(crate::theme::DEFAULT).unwrap();
        let long = "a(b);".repeat(MAX_SHOWN_BYTES);
        let mut b = Buffer::from_bytes(
            PathBuf::from("app.min.js"),
            format!("const one = \"x\";\n{long}\nconst two = \"y\";\n").as_bytes(),
        );
        b.without_tree_sitter();
        b.highlight_to(2, &theme);
        assert_eq!(b.hl[1], Vec::new(), "the long line went to syntect");

        let mut short = Buffer::from_bytes(
            PathBuf::from("app.min.js"),
            b"const one = \"x\";\nconst two = \"y\";\n",
        );
        short.without_tree_sitter();
        short.highlight_to(1, &theme);
        assert_eq!(
            b.hl[2], short.hl[1],
            "the state carried on, so the last line is coloured as if the long line were not there"
        );
        let colours: std::collections::HashSet<_> = b.hl[2].iter().map(|(s, _)| s.fg).collect();
        assert!(colours.len() > 1, "the last line lost its colours");
    }

    #[test]
    fn a_bom_is_kept_apart_from_the_text_and_written_back_first() {
        let b = load(b"\xEF\xBB\xBFx\r\ny\r\n");
        assert_eq!(b.lines, vec!["x", "y"]);
        assert_eq!(b.readonly, None);
        assert_eq!(b.to_bytes(), b"\xEF\xBB\xBFx\r\ny\r\n");
        let b = Buffer::from_bytes(
            PathBuf::from("script"),
            b"\xEF\xBB\xBF#!/usr/bin/env python3\n",
        );
        assert_eq!(b.syntax.unwrap().name, "Python");
    }

    #[test]
    fn first_line_picks_the_syntax_when_the_name_cannot() {
        let b = Buffer::from_bytes(PathBuf::from("script"), b"#!/usr/bin/env python3\nx = 1\n");
        assert_eq!(b.syntax.unwrap().name, "Python");
    }

    #[test]
    fn infra_files_get_their_grammar() {
        for (name, syntax) in [
            (".dockerignore", "Git Ignore"),
            ("app.Dockerfile.dockerignore", "Git Ignore"),
            ("CODEOWNERS", "Git Ignore"),
            ("Dockerfile", "Dockerfile (with bash)"),
            ("Dockerfile.prod", "Dockerfile (with bash)"),
            ("prod.Dockerfile", "Dockerfile (with bash)"),
            ("api.dockerfile", "Dockerfile (with bash)"),
            ("Containerfile", "Dockerfile (with bash)"),
            ("Containerfile.dev", "Dockerfile (with bash)"),
            ("tsconfig.jsonc", "JSON"),
            (".npmrc", "INI"),
            ("merl.service", "INI"),
            ("merl.timer", "INI"),
            ("merl.socket", "INI"),
            ("Procfile", "YAML"),
            ("yarn.lock", "YAML"),
            ("WORKSPACE", "Python"),
            ("Tiltfile", "Python"),
            ("BUILD", "Python"),
            ("BUCK", "Python"),
            ("rules.star", "Python"),
            ("docker-compose.yml", "YAML"),
            ("Makefile", "Makefile"),
            ("common.mk", "Makefile"),
            ("main.tf", "Terraform"),
            ("prod.tfvars", "Terraform"),
            ("nginx.conf", "nginx"),
            (".env", "DotENV"),
            (".env.local", "DotENV"),
            (".editorconfig", "INI"),
            ("go.sum", "Gosum"),
            ("poetry.lock", "TOML"),
            ("Jenkinsfile", "Groovy"),
        ] {
            let b = Buffer::from_bytes(PathBuf::from(name), b"x\n");
            assert_eq!(b.syntax.unwrap().name, syntax, "{name}");
        }
        let b = Buffer::from_bytes(PathBuf::from("image"), b"FROM rust:1.80\n");
        assert_eq!(
            b.syntax.unwrap().name,
            "Dockerfile (with bash)",
            "the first line still finds a Dockerfile, and it gets the bash variant too"
        );
    }
}
