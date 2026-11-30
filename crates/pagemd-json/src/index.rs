use std::{borrow::Cow, fmt};

/// Position of a value in document order; the root is `0`.
pub type NodeId = u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Object,
    Array,
    String,
    Number,
    Bool,
    Null,
}

impl Kind {
    pub fn is_container(self) -> bool {
        matches!(self, Kind::Object | Kind::Array)
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::Object => "object",
            Kind::Array => "array",
            Kind::String => "string",
            Kind::Number => "number",
            Kind::Bool => "boolean",
            Kind::Null => "null",
        }
    }
}

const NO_KEY: u32 = u32::MAX;

#[derive(Clone, Copy)]
struct Node {
    start: u64,
    end: u64,
    /// Bytes from the key's opening quote to the value, or [`NO_KEY`].
    key: u32,
    key_len: u32,
    parent: u32,
    /// The first node after this value's subtree.
    next: u32,
    len: u32,
    kind: Kind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Cancelled,
    NotUtf8 {
        offset: u64,
    },
    Invalid {
        message: String,
        offset: u64,
        line: usize,
        column: usize,
    },
    TooLarge,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Cancelled => f.write_str("Loading was cancelled"),
            Error::NotUtf8 { offset } => {
                write!(f, "Not UTF-8 text (byte {offset})")
            }
            Error::Invalid {
                message,
                line,
                column,
                ..
            } => write!(f, "{message} at line {line}, column {column}"),
            Error::TooLarge => {
                f.write_str("The document has more than 4 billion values")
            }
        }
    }
}

impl std::error::Error for Error {}

/// A validated JSON document with one compact entry per value. Strings and
/// numbers stay in the original text and are decoded only when displayed.
pub struct Document {
    text: String,
    nodes: Vec<Node>,
}

/// Bytes between progress callbacks while indexing.
const PROGRESS_STEP: usize = 4 << 20;

impl Document {
    pub fn parse(text: impl Into<String>) -> Result<Self, Error> {
        Self::parse_with_progress(text, |_| true)
    }

    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, Error> {
        Self::from_bytes_with_progress(bytes, |_| true)
    }

    pub fn from_bytes_with_progress(
        bytes: Vec<u8>,
        progress: impl FnMut(u64) -> bool,
    ) -> Result<Self, Error> {
        let text =
            String::from_utf8(bytes).map_err(|error| Error::NotUtf8 {
                offset: error.utf8_error().valid_up_to() as u64,
            })?;
        Self::parse_with_progress(text, progress)
    }

    /// `progress` receives the indexed byte count and returns `false` to cancel.
    pub fn parse_with_progress(
        text: impl Into<String>,
        progress: impl FnMut(u64) -> bool,
    ) -> Result<Self, Error> {
        let text = text.into();
        let nodes = Scanner {
            bytes: text.as_bytes(),
            at: 0,
            nodes: Vec::with_capacity((text.len() / 12).min(1 << 25)),
            reported: 0,
            progress,
        }
        .run()?;
        let mut nodes = nodes;
        nodes.shrink_to_fit();
        Ok(Self { text, nodes })
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn byte_len(&self) -> u64 {
        self.text.len() as u64
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id as usize]
    }

    pub fn kind(&self, id: NodeId) -> Kind {
        self.node(id).kind
    }

    /// Number of direct children of an object or array.
    pub fn len(&self, id: NodeId) -> usize {
        self.node(id).len as usize
    }

    pub fn is_empty(&self, id: NodeId) -> bool {
        self.len(id) == 0
    }

    pub fn parent(&self, id: NodeId) -> Option<NodeId> {
        (id != 0).then(|| self.node(id).parent)
    }

    /// Byte range of the value in [`Self::text`].
    pub fn span(&self, id: NodeId) -> (u64, u64) {
        let node = self.node(id);
        (node.start, node.end)
    }

    pub fn raw(&self, id: NodeId) -> &str {
        let node = self.node(id);
        &self.text[node.start as usize..node.end as usize]
    }

    /// The key exactly as written, including its quotes.
    pub fn raw_key(&self, id: NodeId) -> Option<&str> {
        let node = self.node(id);
        (node.key != NO_KEY).then(|| {
            let start = (node.start - node.key as u64) as usize;
            &self.text[start..start + node.key_len as usize]
        })
    }

    pub fn key(&self, id: NodeId) -> Option<Cow<'_, str>> {
        self.raw_key(id).map(decode_string)
    }

    /// The decoded value of a string node.
    pub fn string(&self, id: NodeId) -> Option<Cow<'_, str>> {
        (self.kind(id) == Kind::String).then(|| decode_string(self.raw(id)))
    }

    pub fn children(&self, id: NodeId) -> Children<'_> {
        let node = self.node(id);
        Children {
            document: self,
            next: id + 1,
            left: node.len,
        }
    }

    /// Position of `id` among its parent's children.
    pub fn index_in_parent(&self, id: NodeId) -> Option<usize> {
        let parent = self.parent(id)?;
        self.children(parent).position(|child| child == id)
    }

    pub fn depth(&self, id: NodeId) -> usize {
        std::iter::successors(self.parent(id), |id| self.parent(*id)).count()
    }

    /// Is `id` inside the subtree of `ancestor` (or the same value)?
    pub fn contains(&self, ancestor: NodeId, id: NodeId) -> bool {
        id >= ancestor && id < self.node(ancestor).next
    }

    /// The JSONPath-like location, for example `$.orders[2]["first name"]`.
    pub fn path(&self, id: NodeId) -> String {
        let mut segments = vec![];
        let mut current = id;
        while let Some(parent) = self.parent(current) {
            segments.push(self.segment(parent, current));
            current = parent;
        }
        let mut path = String::from("$");
        for segment in segments.iter().rev() {
            path.push_str(segment);
        }
        path
    }

    /// One path segment from `parent` to its child `id`.
    pub fn segment(&self, parent: NodeId, id: NodeId) -> String {
        if self.kind(parent) == Kind::Object {
            let key = self.key(id).unwrap_or_default();
            if is_identifier(&key) {
                format!(".{key}")
            } else {
                format!("[{}]", self.raw_key(id).unwrap_or("\"\""))
            }
        } else {
            format!("[{}]", self.index_in_parent(id).unwrap_or_default())
        }
    }

    /// Resolve a path produced by [`Self::path`]; `.key`, `[index]` and
    /// `["key"]` segments are accepted after a leading `$`.
    pub fn resolve(&self, path: &str) -> Option<NodeId> {
        let mut rest = path.trim().strip_prefix('$')?;
        let mut current = 0;
        while !rest.is_empty() {
            if let Some(after) = rest.strip_prefix('.') {
                let end = after.find(['.', '[']).unwrap_or(after.len());
                let key = &after[..end];
                if key.is_empty() {
                    return None;
                }
                current = self.child_by_key(current, key)?;
                rest = &after[end..];
            } else {
                let after = rest.strip_prefix('[')?;
                if after.starts_with('"') {
                    let close = string_end(after.as_bytes(), 0)?;
                    let key = decode_string(&after[..close]);
                    current = self.child_by_key(current, &key)?;
                    rest = after[close..].strip_prefix(']')?;
                } else {
                    let end = after.find(']')?;
                    let index: usize = after[..end].trim().parse().ok()?;
                    if self.kind(current) != Kind::Array {
                        return None;
                    }
                    current = self.children(current).nth(index)?;
                    rest = &after[end + 1..];
                }
            }
        }
        Some(current)
    }

    fn child_by_key(&self, id: NodeId, key: &str) -> Option<NodeId> {
        if self.kind(id) != Kind::Object {
            return None;
        }
        self.children(id)
            .find(|child| self.key(*child).is_some_and(|k| k == key))
    }
}

pub struct Children<'a> {
    document: &'a Document,
    next: NodeId,
    left: u32,
}

impl Iterator for Children<'_> {
    type Item = NodeId;

    fn next(&mut self) -> Option<NodeId> {
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        let id = self.next;
        self.next = self.document.node(id).next;
        Some(id)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.left as usize, Some(self.left as usize))
    }
}

impl ExactSizeIterator for Children<'_> {}

fn is_identifier(key: &str) -> bool {
    let mut chars = key.chars();
    chars
        .next()
        .is_some_and(|c| c.is_alphabetic() || c == '_' || c == '$')
        && chars.all(|c| c.is_alphanumeric() || c == '_' || c == '$')
}

/// Decode a quoted JSON string token. Invalid input is shown as written.
pub(crate) fn decode_string(raw: &str) -> Cow<'_, str> {
    let inner = raw
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(raw);
    if !inner.contains('\\') {
        return Cow::Borrowed(inner);
    }
    serde_json::from_str::<String>(raw)
        .map(Cow::Owned)
        .unwrap_or(Cow::Borrowed(inner))
}

/// Index just past the closing quote of the string starting at `at`.
fn string_end(bytes: &[u8], at: usize) -> Option<usize> {
    let mut i = at + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => return Some(i + 1),
            b'\\' => i += 2,
            _ => i += 1,
        }
    }
    None
}

struct Scanner<'a, F> {
    bytes: &'a [u8],
    at: usize,
    nodes: Vec<Node>,
    reported: usize,
    progress: F,
}

enum Frame {
    Object(u32),
    Array(u32),
}

impl<F: FnMut(u64) -> bool> Scanner<'_, F> {
    fn run(mut self) -> Result<Vec<Node>, Error> {
        if self.bytes.starts_with(b"\xEF\xBB\xBF") {
            self.at = 3;
        }
        let mut stack: Vec<Frame> = vec![];
        let mut key = (u64::MAX, 0);
        self.whitespace();
        loop {
            // One value, with `key` set when it is an object member.
            let parent = match stack.last() {
                Some(Frame::Object(id) | Frame::Array(id)) => *id,
                None => 0,
            };
            if !stack.is_empty() {
                self.nodes[parent as usize].len += 1;
            }
            let id =
                u32::try_from(self.nodes.len()).map_err(|_| Error::TooLarge)?;
            let start = self.at as u64;
            let kind = match self.peek() {
                Some(b'{') => Kind::Object,
                Some(b'[') => Kind::Array,
                Some(b'"') => Kind::String,
                Some(b'-' | b'0'..=b'9') => Kind::Number,
                Some(b't' | b'f') => Kind::Bool,
                Some(b'n') => Kind::Null,
                Some(_) => return Err(self.invalid("Expected a value")),
                None => return Err(self.invalid("Unexpected end of input")),
            };
            let key_delta = if key.0 == u64::MAX {
                NO_KEY
            } else {
                u32::try_from(start - key.0)
                    .ok()
                    .filter(|delta| *delta != NO_KEY)
                    .ok_or_else(|| self.invalid("Too much space after a key"))?
            };
            self.nodes.push(Node {
                start,
                end: start,
                key: key_delta,
                key_len: key.1,
                parent,
                next: id + 1,
                len: 0,
                kind,
            });
            key = (u64::MAX, 0);
            match kind {
                Kind::Object | Kind::Array => {
                    self.at += 1;
                    self.whitespace();
                    let close = if kind == Kind::Object { b'}' } else { b']' };
                    if self.peek() == Some(close) {
                        self.at += 1;
                        self.close(id);
                    } else {
                        stack.push(if kind == Kind::Object {
                            Frame::Object(id)
                        } else {
                            Frame::Array(id)
                        });
                        if kind == Kind::Object {
                            key = self.member_key()?;
                        }
                        continue;
                    }
                }
                Kind::String => {
                    self.string()?;
                    self.close(id);
                }
                Kind::Number => {
                    self.number()?;
                    self.close(id);
                }
                Kind::Bool | Kind::Null => {
                    let word: &[u8] = match self.peek() {
                        Some(b't') => b"true",
                        Some(b'f') => b"false",
                        _ => b"null",
                    };
                    if !self.bytes[self.at..].starts_with(word) {
                        return Err(self.invalid("Expected a value"));
                    }
                    self.at += word.len();
                    self.close(id);
                }
            }
            // After a complete value: separators and closing brackets.
            loop {
                self.whitespace();
                self.report()?;
                let Some(frame) = stack.last() else {
                    if self.at < self.bytes.len() {
                        return Err(self
                            .invalid("Unexpected text after the JSON value"));
                    }
                    return Ok(self.nodes);
                };
                let (id, close, object) = match frame {
                    Frame::Object(id) => (*id, b'}', true),
                    Frame::Array(id) => (*id, b']', false),
                };
                match self.peek() {
                    Some(b',') => {
                        self.at += 1;
                        self.whitespace();
                        if object {
                            key = self.member_key()?;
                        }
                        break;
                    }
                    Some(c) if c == close => {
                        self.at += 1;
                        self.close(id);
                        stack.pop();
                    }
                    Some(_) => {
                        return Err(self.invalid(if object {
                            "Expected ',' or '}'"
                        } else {
                            "Expected ',' or ']'"
                        }))
                    }
                    None => return Err(self.invalid("Unexpected end of input")),
                }
            }
        }
    }

    fn close(&mut self, id: u32) {
        let next = self.nodes.len() as u32;
        let node = &mut self.nodes[id as usize];
        node.end = self.at as u64;
        node.next = next;
    }

    fn report(&mut self) -> Result<(), Error> {
        if self.at - self.reported >= PROGRESS_STEP {
            self.reported = self.at;
            if !(self.progress)(self.at as u64) {
                return Err(Error::Cancelled);
            }
        }
        Ok(())
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn whitespace(&mut self) {
        while let Some(b' ' | b'\n' | b'\r' | b'\t') = self.peek() {
            self.at += 1;
        }
    }

    fn member_key(&mut self) -> Result<(u64, u32), Error> {
        if self.peek() != Some(b'"') {
            return Err(self.invalid("Expected a string key"));
        }
        let start = self.at;
        self.string()?;
        let len = u32::try_from(self.at - start)
            .map_err(|_| self.invalid("Key is too long"))?;
        self.whitespace();
        if self.peek() != Some(b':') {
            return Err(self.invalid("Expected ':'"));
        }
        self.at += 1;
        self.whitespace();
        Ok((start as u64, len))
    }

    fn string(&mut self) -> Result<(), Error> {
        self.at += 1;
        loop {
            let Some(byte) = self.peek() else {
                return Err(self.invalid("Unterminated string"));
            };
            match byte {
                b'"' => {
                    self.at += 1;
                    return Ok(());
                }
                b'\\' => {
                    self.at += 1;
                    match self.peek() {
                        Some(
                            b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r'
                            | b't',
                        ) => self.at += 1,
                        Some(b'u') => {
                            let hex = self.bytes.get(self.at + 1..self.at + 5);
                            if !hex.is_some_and(|hex| {
                                hex.iter().all(u8::is_ascii_hexdigit)
                            }) {
                                return Err(
                                    self.invalid("Invalid unicode escape")
                                );
                            }
                            self.at += 5;
                        }
                        _ => return Err(self.invalid("Invalid escape")),
                    }
                }
                0..=0x1f => {
                    return Err(self.invalid("Control character in string"))
                }
                _ => self.at += 1,
            }
        }
    }

    fn digits(&mut self) -> usize {
        let start = self.at;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.at += 1;
        }
        self.at - start
    }

    fn number(&mut self) -> Result<(), Error> {
        if self.peek() == Some(b'-') {
            self.at += 1;
        }
        match self.peek() {
            Some(b'0') => self.at += 1,
            Some(b'1'..=b'9') => {
                self.digits();
            }
            _ => return Err(self.invalid("Invalid number")),
        }
        if self.peek() == Some(b'.') {
            self.at += 1;
            if self.digits() == 0 {
                return Err(self.invalid("Invalid number"));
            }
        }
        if let Some(b'e' | b'E') = self.peek() {
            self.at += 1;
            if let Some(b'+' | b'-') = self.peek() {
                self.at += 1;
            }
            if self.digits() == 0 {
                return Err(self.invalid("Invalid number"));
            }
        }
        Ok(())
    }

    fn invalid(&self, message: &str) -> Error {
        let before = &self.bytes[..self.at.min(self.bytes.len())];
        let line_start = before
            .iter()
            .rposition(|b| *b == b'\n')
            .map_or(0, |i| i + 1);
        Error::Invalid {
            message: message.into(),
            offset: self.at as u64,
            line: before.iter().filter(|b| **b == b'\n').count() + 1,
            column: String::from_utf8_lossy(&before[line_start..])
                .chars()
                .count()
                + 1,
        }
    }
}
