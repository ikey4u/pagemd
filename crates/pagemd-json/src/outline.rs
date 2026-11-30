use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use crate::{group_size, Document, Kind, NodeId};

/// An expandable tree entry: a value, or a range of a large container's
/// children (`start..end` by child position).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Entry {
    Node(NodeId),
    Range {
        parent: NodeId,
        start: u32,
        end: u32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label {
    /// The outline's root, shown by its path.
    Root,
    /// An object member; the key is read from the node.
    Key,
    Index(u32),
    Range,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub entry: Entry,
    pub depth: u16,
    pub label: Label,
}

/// Rows expanded beyond this by one "expand a level" step are left collapsed.
const EXPAND_LEVEL_ROWS: usize = 20_000;

/// The visible rows of a [`Document`] for a set of expanded entries.
pub struct Outline {
    root: NodeId,
    expanded: HashSet<Entry>,
    children: HashMap<NodeId, Arc<[NodeId]>>,
    rows: Vec<Row>,
}

impl Outline {
    pub fn new(document: &Document) -> Self {
        let mut outline = Self {
            root: 0,
            expanded: HashSet::new(),
            children: HashMap::new(),
            rows: vec![],
        };
        if document.kind(0).is_container() {
            outline.expanded.insert(Entry::Node(0));
        }
        outline.rebuild(document);
        outline
    }

    pub fn root(&self) -> NodeId {
        self.root
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub fn row_of(&self, entry: Entry) -> Option<usize> {
        self.rows.iter().position(|row| row.entry == entry)
    }

    pub fn is_expanded(&self, entry: Entry) -> bool {
        self.expanded.contains(&entry)
    }

    pub fn is_expandable(document: &Document, entry: Entry) -> bool {
        match entry {
            Entry::Node(id) => {
                document.kind(id).is_container() && !document.is_empty(id)
            }
            Entry::Range { .. } => true,
        }
    }

    /// Expanded values, by path, to restore after the document reloads.
    pub fn expanded_paths(&self, document: &Document) -> Vec<String> {
        self.expanded
            .iter()
            .filter_map(|entry| match entry {
                Entry::Node(id) => Some(document.path(*id)),
                Entry::Range { .. } => None,
            })
            .take(4096)
            .collect()
    }

    pub fn restore(&mut self, document: &Document, paths: &[String]) {
        for path in paths {
            if let Some(id) = document.resolve(path) {
                self.expanded.insert(Entry::Node(id));
            }
        }
        self.rebuild(document);
    }

    /// Direct children by position; cached for expanded containers.
    pub fn child_ids(
        &mut self,
        document: &Document,
        id: NodeId,
    ) -> Arc<[NodeId]> {
        self.children
            .entry(id)
            .or_insert_with(|| document.children(id).collect())
            .clone()
    }

    pub fn set_expanded(
        &mut self,
        document: &Document,
        entry: Entry,
        expanded: bool,
    ) {
        if expanded && !Self::is_expandable(document, entry) {
            return;
        }
        let changed = if expanded {
            self.expanded.insert(entry)
        } else {
            self.expanded.remove(&entry)
        };
        if changed {
            self.rebuild(document);
        }
    }

    pub fn toggle(&mut self, document: &Document, entry: Entry) {
        let expanded = self.is_expanded(entry);
        self.set_expanded(document, entry, !expanded);
    }

    /// Show `id` as the outline root (or the document root again).
    pub fn set_root(&mut self, document: &Document, id: NodeId) {
        self.root = id;
        if document.kind(id).is_container() {
            self.expanded.insert(Entry::Node(id));
        }
        self.rebuild(document);
    }

    /// Expand the ancestors and ranges that contain `id` and return its row.
    pub fn reveal(&mut self, document: &Document, id: NodeId) -> Option<usize> {
        if !document.contains(self.root, id) {
            self.root = 0;
        }
        let mut child = id;
        while let Some(parent) = document.parent(child) {
            if !document.contains(self.root, parent) {
                break;
            }
            self.expanded.insert(Entry::Node(parent));
            let ids = self.child_ids(document, parent);
            if let Ok(index) = ids.binary_search(&child) {
                let (mut start, mut end) = (0, ids.len());
                while let Some(size) = group_size(end - start) {
                    let from = start + (index - start) / size * size;
                    let to = (from + size).min(end);
                    self.expanded.insert(Entry::Range {
                        parent,
                        start: from as u32,
                        end: to as u32,
                    });
                    (start, end) = (from, to);
                }
            }
            child = parent;
        }
        self.rebuild(document);
        self.row_of(Entry::Node(id))
    }

    /// Collapse everything below the root.
    pub fn collapse_all(&mut self, document: &Document) {
        self.expanded.clear();
        self.children.clear();
        if document.kind(self.root).is_container() {
            self.expanded.insert(Entry::Node(self.root));
        }
        self.rebuild(document);
    }

    /// Expand every visible collapsed entry, while the result stays bounded.
    pub fn expand_level(&mut self, document: &Document) {
        let mut total = self.rows.len();
        let collapsed: Vec<Entry> = self
            .rows
            .iter()
            .map(|row| row.entry)
            .filter(|entry| {
                Self::is_expandable(document, *entry)
                    && !self.expanded.contains(entry)
            })
            .collect();
        for entry in collapsed {
            let added = match entry {
                Entry::Node(id) => {
                    let len = document.len(id);
                    group_size(len).map_or(len, |size| len.div_ceil(size))
                }
                Entry::Range { start, end, .. } => {
                    let len = (end - start) as usize;
                    group_size(len).map_or(len, |size| len.div_ceil(size))
                }
            };
            if total + added > EXPAND_LEVEL_ROWS {
                break;
            }
            total += added;
            self.expanded.insert(entry);
        }
        self.rebuild(document);
    }

    pub fn rebuild(&mut self, document: &Document) {
        let mut rows = std::mem::take(&mut self.rows);
        rows.clear();
        self.push_node(document, &mut rows, self.root, 0, Label::Root);
        self.rows = rows;
        let expanded = &self.expanded;
        self.children
            .retain(|id, _| expanded.contains(&Entry::Node(*id)));
    }

    fn push_node(
        &mut self,
        document: &Document,
        rows: &mut Vec<Row>,
        id: NodeId,
        depth: u16,
        label: Label,
    ) {
        rows.push(Row {
            entry: Entry::Node(id),
            depth,
            label,
        });
        if document.kind(id).is_container()
            && self.expanded.contains(&Entry::Node(id))
        {
            let len = document.len(id);
            self.push_children(document, rows, id, 0, len, depth + 1);
        }
    }

    fn push_children(
        &mut self,
        document: &Document,
        rows: &mut Vec<Row>,
        parent: NodeId,
        start: usize,
        end: usize,
        depth: u16,
    ) {
        if let Some(size) = group_size(end - start) {
            for from in (start..end).step_by(size) {
                let to = (from + size).min(end);
                let entry = Entry::Range {
                    parent,
                    start: from as u32,
                    end: to as u32,
                };
                rows.push(Row {
                    entry,
                    depth,
                    label: Label::Range,
                });
                if self.expanded.contains(&entry) {
                    self.push_children(
                        document,
                        rows,
                        parent,
                        from,
                        to,
                        depth + 1,
                    );
                }
            }
            return;
        }
        let ids = self.child_ids(document, parent);
        let object = document.kind(parent) == Kind::Object;
        for (index, child) in ids[start..end].iter().enumerate() {
            let label = if object {
                Label::Key
            } else {
                Label::Index((start + index) as u32)
            };
            self.push_node(document, rows, *child, depth, label);
        }
    }
}
