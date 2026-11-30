use std::sync::atomic::{AtomicBool, Ordering};

use crate::{Document, Kind, NodeId};

/// Children shown at one tree level before they are grouped into ranges.
pub const GROUP_LIMIT: usize = 100;

/// Range size for `len` children: the smallest power-of-ten multiple of
/// [`GROUP_LIMIT`] that keeps the level at or below [`GROUP_LIMIT`] rows.
/// Larger ranges nest the same way, so every level stays short.
pub fn group_size(len: usize) -> Option<usize> {
    if len <= GROUP_LIMIT {
        return None;
    }
    let mut size = GROUP_LIMIT;
    while len.div_ceil(size) > GROUP_LIMIT {
        size *= 10;
    }
    Some(size)
}

/// Longest scalar text shown inline in a row.
const SCALAR_CHARS: usize = 240;

/// A scalar as written, shortened for one line.
pub fn scalar(document: &Document, id: NodeId) -> String {
    let raw = document.raw(id);
    if raw.len() <= SCALAR_CHARS {
        return raw.into();
    }
    let mut text: String = raw.chars().take(SCALAR_CHARS).collect();
    text.push('…');
    if document.kind(id) == Kind::String {
        text.push('"');
    }
    text
}

/// A one-line preview of a collapsed container, such as
/// `{ id, status, total, … }` or `[ "a", "b", … ]`.
pub fn summary(document: &Document, id: NodeId, budget: usize) -> String {
    let kind = document.kind(id);
    let (open, close) = if kind == Kind::Object {
        ('{', '}')
    } else {
        ('[', ']')
    };
    if document.is_empty(id) {
        return format!("{open}{close}");
    }
    let mut text = format!("{open} ");
    let mut first = true;
    for child in document.children(id) {
        let part = if kind == Kind::Object {
            document.key(child).unwrap_or_default().into_owned()
        } else {
            match document.kind(child) {
                Kind::Object => "{…}".into(),
                Kind::Array => "[…]".into(),
                _ => scalar(document, child),
            }
        };
        let separator = if first { 0 } else { 2 };
        if text.chars().count() + separator + part.chars().count() > budget {
            text.push_str(if first { "…" } else { ", …" });
            break;
        }
        if !first {
            text.push_str(", ");
        }
        text.push_str(&part);
        first = false;
    }
    text.push(' ');
    text.push(close);
    text
}

/// `2,480`
pub fn count(value: usize) -> String {
    let digits = value.to_string();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

/// `3.1M`, `48.2K`, or the exact count below ten thousand.
pub fn compact_count(value: usize) -> String {
    let value_f = value as f64;
    if value < 10_000 {
        count(value)
    } else if value < 1_000_000 {
        format!("{:.1}K", value_f / 1e3)
    } else if value < 1_000_000_000 {
        format!("{:.1}M", value_f / 1e6)
    } else {
        format!("{:.1}B", value_f / 1e9)
    }
}

/// `184.2 MB`
pub fn bytes(value: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut size = value as f64;
    let mut unit = 0;
    while size >= 1024. && unit + 1 < UNITS.len() {
        size /= 1024.;
        unit += 1;
    }
    if unit == 0 {
        format!("{value} B")
    } else {
        format!("{size:.1} {}", UNITS[unit])
    }
}

/// Count label for a container: `4 keys`, `1 item`, `2,480`.
pub fn badge(document: &Document, id: NodeId) -> String {
    let len = document.len(id);
    match document.kind(id) {
        Kind::Object if len == 1 => "1 key".into(),
        Kind::Object => format!("{} keys", count(len)),
        _ => count(len),
    }
}

pub struct Pretty {
    pub text: String,
    pub truncated: bool,
}

/// Indented JSON for `id`, stopping after `max_lines` lines.
pub fn pretty(document: &Document, id: NodeId, max_lines: usize) -> Pretty {
    struct Writer<'a> {
        document: &'a Document,
        text: String,
        lines: usize,
        max_lines: usize,
    }
    impl Writer<'_> {
        fn newline(&mut self, depth: usize) -> bool {
            self.lines += 1;
            if self.lines >= self.max_lines {
                return false;
            }
            self.text.push('\n');
            self.text.extend(std::iter::repeat_n(' ', depth * 2));
            true
        }
        fn value(&mut self, id: NodeId, depth: usize) -> bool {
            let document = self.document;
            let kind = document.kind(id);
            if !kind.is_container() {
                self.text.push_str(&scalar(document, id));
                return true;
            }
            let (open, close) = if kind == Kind::Object {
                ('{', '}')
            } else {
                ('[', ']')
            };
            self.text.push(open);
            if document.is_empty(id) {
                self.text.push(close);
                return true;
            }
            let len = document.len(id);
            for (index, child) in document.children(id).enumerate() {
                if !self.newline(depth + 1) {
                    return false;
                }
                if let Some(key) = document.raw_key(child) {
                    self.text.push_str(key);
                    self.text.push_str(": ");
                }
                if !self.value(child, depth + 1) {
                    return false;
                }
                if index + 1 < len {
                    self.text.push(',');
                }
            }
            if !self.newline(depth) {
                return false;
            }
            self.text.push(close);
            true
        }
    }
    let mut writer = Writer {
        document,
        text: String::new(),
        lines: 0,
        max_lines: max_lines.max(1),
    };
    let complete = writer.value(id, 0);
    let mut text = writer.text;
    if !complete {
        text.push_str("\n…");
    }
    Pretty {
        text,
        truncated: !complete,
    }
}

/// Values whose key or scalar text contains `query` (ASCII case-insensitive),
/// in document order. A query starting with `$` is resolved as a path.
pub fn search(
    document: &Document,
    query: &str,
    limit: usize,
    cancel: &AtomicBool,
) -> Vec<NodeId> {
    let query = query.trim();
    if query.is_empty() {
        return vec![];
    }
    if query.starts_with('$') {
        return document.resolve(query).into_iter().collect();
    }
    let needle = query.to_ascii_lowercase();
    let needle = needle.as_bytes();
    let mut matches = vec![];
    for id in 0..document.node_count() as NodeId {
        if id % 65_536 == 0 && cancel.load(Ordering::Relaxed) {
            break;
        }
        let key = document.raw_key(id).is_some_and(|key| {
            contains(&key.as_bytes()[1..key.len() - 1], needle)
        });
        let value = !document.kind(id).is_container() && {
            let raw = document.raw(id).as_bytes();
            let raw = if document.kind(id) == Kind::String {
                &raw[1..raw.len() - 1]
            } else {
                raw
            };
            contains(raw, needle)
        };
        if key || value {
            matches.push(id);
            if matches.len() >= limit {
                break;
            }
        }
    }
    matches
}

/// ASCII case-insensitive substring search; `needle` must be lowercase.
fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.len() > haystack.len() {
        return false;
    }
    let first = needle[0];
    let upper = first.to_ascii_uppercase();
    (0..=haystack.len() - needle.len()).any(|i| {
        let c = haystack[i];
        (c == first || c == upper)
            && haystack[i..i + needle.len()]
                .iter()
                .zip(needle)
                .all(|(a, b)| a.to_ascii_lowercase() == *b)
    })
}

/// Byte ranges of `query` in `text` (ASCII case-insensitive), for highlights.
pub fn match_ranges(text: &str, query: &str) -> Vec<std::ops::Range<usize>> {
    let query = query.trim();
    if query.is_empty() || query.starts_with('$') {
        return vec![];
    }
    let needle = query.to_ascii_lowercase();
    let lower = text.to_ascii_lowercase();
    let mut ranges = vec![];
    let mut from = 0;
    while let Some(at) = lower[from..].find(&needle) {
        let start = from + at;
        let end = start + needle.len();
        if text.is_char_boundary(start) && text.is_char_boundary(end) {
            ranges.push(start..end);
        }
        from = end;
    }
    ranges
}
