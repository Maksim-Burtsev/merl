use serde_json::Value;
use std::fmt::Write;
use std::io::{BufRead, Read};
use std::path::{Path, PathBuf};

pub fn read(input: &mut impl BufRead) -> Option<Value> {
    loop {
        let mut length = None;
        loop {
            let mut line = Vec::new();
            if input.read_until(b'\n', &mut line).ok()? == 0 {
                return None;
            }
            let line = String::from_utf8_lossy(&line);
            let line = line.trim();
            if line.is_empty() && length.is_some() {
                break;
            }
            if let Some(n) = line
                .to_ascii_lowercase()
                .rsplit_once("content-length:")
                .and_then(|(_, n)| n.trim().parse::<usize>().ok())
            {
                length = Some(n);
            }
        }
        let length = length.unwrap_or_default();
        isize::try_from(length).ok()?;
        let mut body = Vec::new();
        input
            .by_ref()
            .take(u64::try_from(length).ok()?)
            .read_to_end(&mut body)
            .ok()?;
        if body.len() < length {
            return None;
        }
        if let Ok(message) = serde_json::from_slice(&body) {
            return Some(message);
        }
    }
}

pub fn frame(message: &Value) -> Vec<u8> {
    let body = message.to_string();
    let mut out = format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes();
    out.extend_from_slice(body.as_bytes());
    out
}

pub fn uri(path: &Path) -> String {
    let mut out = String::from("file://");
    for &b in path.as_os_str().as_encoded_bytes() {
        if b.is_ascii_alphanumeric() || b"/-._~".contains(&b) {
            out.push(char::from(b));
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

pub fn path(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let bytes = crate::search::percent_decoded_bytes(rest);
    String::from_utf8(bytes).ok().map(PathBuf::from)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    Utf16,
}

impl Encoding {
    pub fn of(capabilities: &Value) -> Self {
        if capabilities["positionEncoding"] == "utf-8" {
            Self::Utf8
        } else {
            Self::Utf16
        }
    }

    pub fn units(self, before: &str) -> usize {
        match self {
            Self::Utf8 => before.len(),
            Self::Utf16 => before.encode_utf16().count(),
        }
    }

    pub fn byte_col(self, line: &str, units: usize) -> usize {
        if self == Self::Utf8 {
            return floor_boundary(line, units);
        }
        let mut seen = 0;
        for (at, c) in line.char_indices() {
            if seen >= units {
                return at;
            }
            seen += c.len_utf16();
        }
        line.len()
    }
}

pub fn nth_line(text: &str, n: usize) -> &str {
    let line = text.split('\n').nth(n).unwrap_or_default();
    line.strip_suffix('\r').unwrap_or(line)
}

pub fn before(line: &str, col: usize) -> &str {
    line.get(..floor_boundary(line, col)).unwrap_or_default()
}

fn floor_boundary(line: &str, col: usize) -> usize {
    (0..=col.min(line.len()))
        .rev()
        .find(|&at| line.is_char_boundary(at))
        .unwrap_or_default()
}
