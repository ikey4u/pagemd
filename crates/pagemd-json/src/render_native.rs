// Native JSON tree view, included by `pagemd-gpui` so this crate stays free
// of GPUI. Loading, indexing and search run on background threads.
use std::{
    hash::{Hash as _, Hasher as _},
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use gpui_kit::{
    assets::IconName as Lucide,
    base::TestSupportExt as _,
    component::{
        ActiveTheme as _, Icon, Sizable as _, StyledExt as _, h_flex,
        input::{Input, InputEvent, InputState},
        menu::{ContextMenuExt as _, PopupMenu, PopupMenuItem},
        scroll::{Scrollbar, ScrollbarAxis},
        tooltip::Tooltip,
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use pagemd_json::{Document, Entry, Kind, Label, NodeId, Outline, Progress};

const ROW_HEIGHT: f32 = 22.;
const INDENT: f32 = 16.;
const MATCH_LIMIT: usize = 100_000;
const PREVIEW_LINES: usize = 400;
const SUMMARY_CHARS: usize = 72;
const INSPECTOR_WIDTH: f32 = 320.;
const INSPECTOR_MIN: f32 = 220.;
/// The width of an overlay scrollbar, kept clear at the end of scrolled rows.
const SCROLLBAR_ROOM: f32 = 16.;
/// The preview's least height when a short inspector squeezes its facts.
const PREVIEW_MIN: f32 = 96.;
/// Room kept for the tree when the inspector is widened.
const TREE_MIN: f32 = 240.;

/// An inspector resize in progress: the pointer and width where it began.
#[derive(Clone, Copy)]
struct Resize {
    x: f32,
    width: f32,
}

enum Source {
    Path(PathBuf),
    Text(String),
}

enum Phase {
    Empty,
    Loading(Arc<Progress>),
    Ready(Box<Ready>),
    Failed(SharedString),
}

struct Ready {
    document: Arc<Document>,
    outline: Outline,
    selected: Entry,
    preview: Option<(Entry, SharedString)>,
    elapsed: Duration,
}

#[derive(Default)]
struct Search {
    query: String,
    matches: Arc<Vec<NodeId>>,
    current: Option<usize>,
    running: bool,
    cancel: Arc<AtomicBool>,
    _task: Option<Task<()>>,
}

/// Expanded values and the selection, carried across a reload.
struct Restore {
    expanded: Vec<String>,
    selected: Option<String>,
    root: Option<String>,
}

/// A navigable tree for one JSON document of any size.
pub struct JsonView {
    focus: FocusHandle,
    phase: Phase,
    title: Option<SharedString>,
    toolbar: bool,
    search_open: bool,
    header: Option<Entity<JsonHeader>>,
    inspector: bool,
    inspector_width: f32,
    resizing: Option<Resize>,
    /// The width shared by the tree and the inspector, from the last paint.
    body_width: f32,
    search_input: Entity<InputState>,
    search: Search,
    scroll: UniformListScrollHandle,
    preview_scroll: ScrollHandle,
    facts_scroll: ScrollHandle,
    generation: u64,
    source_key: Option<u64>,
    restore: Option<Restore>,
    _load: Vec<Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl JsonView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Key, value or $.path")
                .clean_on_escape()
        });
        let subscription = cx.subscribe_in(
            &search_input,
            window,
            |this, _, event: &InputEvent, window, cx| match event {
                InputEvent::Change => this.schedule_search(cx),
                InputEvent::PressEnter { shift, .. } => {
                    let query = this.search_input.read(cx).value().to_string();
                    if query.trim() != this.search.query || this.search.running
                    {
                        this.run_search(query, cx);
                    } else {
                        this.step_match(if *shift { -1 } else { 1 }, cx);
                    }
                    let _ = window;
                }
                // An empty search collapses back to its button.
                InputEvent::Blur
                    if this.search_input.read(cx).value().is_empty() =>
                {
                    this.search_open = false;
                    cx.notify();
                }
                _ => {}
            },
        );
        Self {
            focus: cx.focus_handle(),
            phase: Phase::Empty,
            title: None,
            toolbar: true,
            search_open: false,
            header: None,
            inspector: true,
            inspector_width: INSPECTOR_WIDTH,
            resizing: None,
            body_width: 0.,
            search_input,
            search: Search::default(),
            scroll: UniformListScrollHandle::new(),
            preview_scroll: ScrollHandle::new(),
            facts_scroll: ScrollHandle::new(),
            generation: 0,
            source_key: None,
            restore: None,
            _load: vec![],
            _subscriptions: vec![subscription],
        }
    }

    /// A file name shown in the toolbar; hosts with their own header omit it.
    pub fn set_title(
        &mut self,
        title: Option<impl Into<SharedString>>,
        cx: &mut Context<Self>,
    ) {
        self.title = title.map(Into::into);
        cx.notify();
    }

    /// Hide the built-in toolbar when the host shows [`Self::header`] and its
    /// own [`Self::expand_level`] and [`Self::collapse_all`] controls.
    pub fn set_toolbar(&mut self, show: bool, cx: &mut Context<Self>) {
        self.toolbar = show;
        cx.notify();
    }

    /// The path and search controls, for a host's own header row.
    pub fn header(this: &Entity<Self>, cx: &mut App) -> Entity<JsonHeader> {
        if let Some(header) = this.read(cx).header.clone() {
            return header;
        }
        let header = cx.new(|cx| JsonHeader {
            view: this.downgrade(),
            _observe: cx.observe(this, |_, _, cx| cx.notify()),
        });
        this.update(cx, |view, _| view.header = Some(header.clone()));
        header
    }

    pub fn search_open(&self) -> bool {
        self.search_open
    }

    /// Expand the search box and focus it.
    pub fn open_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search_open = true;
        self.search_input
            .update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    /// Clear the query and collapse the search box to its button.
    pub fn close_search(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.search_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.run_search(String::new(), cx);
        self.search_open = false;
        window.focus(&self.focus, cx);
        cx.notify();
    }

    pub fn set_inspector(&mut self, open: bool, cx: &mut Context<Self>) {
        self.inspector = open;
        self.resizing = None;
        cx.notify();
    }

    pub fn inspector_open(&self) -> bool {
        self.inspector
    }

    /// Read and index a local file in the background.
    pub fn load_path(
        &mut self,
        path: impl Into<PathBuf>,
        cx: &mut Context<Self>,
    ) {
        let path = path.into();
        self.source_key = None;
        self.start(Source::Path(path), cx);
    }

    /// Index text, such as an editor's contents. Unchanged text is kept.
    pub fn set_text(
        &mut self,
        text: impl Into<String>,
        cx: &mut Context<Self>,
    ) {
        let text = text.into();
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        text.hash(&mut hasher);
        let key = hasher.finish();
        if self.source_key == Some(key)
            && matches!(self.phase, Phase::Ready(_) | Phase::Loading(_))
        {
            return;
        }
        self.source_key = Some(key);
        self.start(Source::Text(text), cx);
    }

    pub fn is_loading(&self) -> bool {
        matches!(self.phase, Phase::Loading(_))
    }

    pub fn error(&self) -> Option<SharedString> {
        match &self.phase {
            Phase::Failed(error) => Some(error.clone()),
            _ => None,
        }
    }

    pub fn document(&self) -> Option<Arc<Document>> {
        match &self.phase {
            Phase::Ready(ready) => Some(ready.document.clone()),
            _ => None,
        }
    }

    /// Path of the selected value, such as `$.orders[2]`.
    pub fn selected_path(&self) -> Option<String> {
        match &self.phase {
            Phase::Ready(ready) => match ready.selected {
                Entry::Node(id) => Some(ready.document.path(id)),
                Entry::Range { parent, .. } => {
                    Some(ready.document.path(parent))
                }
            },
            _ => None,
        }
    }

    /// Reveal and select the value at `path`.
    pub fn select_path(&mut self, path: &str, cx: &mut Context<Self>) -> bool {
        let Phase::Ready(ready) = &self.phase else {
            return false;
        };
        let Some(id) = ready.document.resolve(path) else {
            return false;
        };
        self.reveal(id, cx);
        true
    }

    /// Search keys and values (or resolve a `$.path`) and reveal the first match.
    pub fn search(
        &mut self,
        query: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.search_open = true;
        self.search_input.update(cx, |input, cx| {
            input.set_value(query.to_owned(), window, cx)
        });
        self.run_search(query.to_owned(), cx);
    }

    /// Stop a running load; the view shows the cancellation.
    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        if let Phase::Loading(progress) = &self.phase {
            progress.cancel.store(true, Ordering::Relaxed);
        }
        cx.notify();
    }

    fn start(&mut self, source: Source, cx: &mut Context<Self>) {
        self.generation += 1;
        let generation = self.generation;
        match &self.phase {
            Phase::Loading(progress) => {
                progress.cancel.store(true, Ordering::Relaxed)
            }
            Phase::Ready(ready) => {
                let document = &ready.document;
                self.restore = Some(Restore {
                    expanded: ready.outline.expanded_paths(document),
                    selected: match ready.selected {
                        Entry::Node(id) => Some(document.path(id)),
                        Entry::Range { parent, .. } => {
                            Some(document.path(parent))
                        }
                    },
                    root: Some(document.path(ready.outline.root())),
                });
            }
            Phase::Empty | Phase::Failed(_) => {}
        }
        self.search.cancel.store(true, Ordering::Relaxed);
        self.search.running = false;
        let progress = Arc::new(Progress::default());
        self.phase = Phase::Loading(progress.clone());
        let work = cx.background_spawn({
            let progress = progress.clone();
            async move {
                let started = Instant::now();
                let result = match source {
                    Source::Path(path) => {
                        pagemd_json::load_file(&path, &progress)
                    }
                    Source::Text(text) => {
                        pagemd_json::index_bytes(text.into_bytes(), &progress)
                    }
                };
                (result, started.elapsed())
            }
        });
        let finish = cx.spawn(async move |this, cx| {
            let (result, elapsed) = work.await;
            let _ = this.update(cx, |this, cx| {
                if this.generation == generation {
                    this.finish(result, elapsed, cx);
                }
            });
        });
        let ticker = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;
                let loading = this
                    .update(cx, |this, cx| {
                        let loading =
                            this.generation == generation && this.is_loading();
                        if loading {
                            cx.notify();
                        }
                        loading
                    })
                    .unwrap_or(false);
                if !loading {
                    break;
                }
            }
        });
        self._load = vec![finish, ticker];
        cx.notify();
    }

    fn finish(
        &mut self,
        result: Result<Document, String>,
        elapsed: Duration,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok(document) => {
                let document = Arc::new(document);
                let mut outline = Outline::new(&document);
                let mut selected = Entry::Node(0);
                if let Some(restore) = self.restore.take() {
                    outline.restore(&document, &restore.expanded);
                    if let Some(root) =
                        restore.root.and_then(|path| document.resolve(&path))
                    {
                        outline.set_root(&document, root);
                        selected = Entry::Node(root);
                    }
                    if let Some(id) = restore
                        .selected
                        .and_then(|path| document.resolve(&path))
                    {
                        outline.reveal(&document, id);
                        selected = Entry::Node(id);
                    }
                }
                self.phase = Phase::Ready(Box::new(Ready {
                    document,
                    outline,
                    selected,
                    preview: None,
                    elapsed,
                }));
                if let Some(row) = self
                    .ready()
                    .and_then(|ready| ready.outline.row_of(ready.selected))
                {
                    self.scroll.scroll_to_item(row, ScrollStrategy::Center);
                }
                let query = self.search_input.read(cx).value().to_string();
                if !query.trim().is_empty() {
                    self.run_search(query, cx);
                }
            }
            Err(error) => {
                self.restore = None;
                self.phase = Phase::Failed(error.into());
            }
        }
        cx.notify();
    }

    fn ready(&self) -> Option<&Ready> {
        match &self.phase {
            Phase::Ready(ready) => Some(ready),
            _ => None,
        }
    }

    fn ready_mut(&mut self) -> Option<&mut Ready> {
        match &mut self.phase {
            Phase::Ready(ready) => Some(ready),
            _ => None,
        }
    }

    fn select(&mut self, entry: Entry, scroll: bool, cx: &mut Context<Self>) {
        let Some(ready) = self.ready_mut() else {
            return;
        };
        ready.selected = entry;
        let row = ready.outline.row_of(entry);
        if let (true, Some(row)) = (scroll, row) {
            self.scroll.scroll_to_item(row, ScrollStrategy::Nearest);
        }
        cx.notify();
    }

    fn reveal(&mut self, id: NodeId, cx: &mut Context<Self>) {
        let Some(ready) = self.ready_mut() else {
            return;
        };
        let document = ready.document.clone();
        let row = ready.outline.reveal(&document, id);
        ready.selected = Entry::Node(id);
        if let Some(row) = row {
            self.scroll.scroll_to_item(row, ScrollStrategy::Center);
        }
        cx.notify();
    }

    fn toggle(&mut self, entry: Entry, cx: &mut Context<Self>) {
        let Some(ready) = self.ready_mut() else {
            return;
        };
        let document = ready.document.clone();
        ready.outline.toggle(&document, entry);
        if ready.outline.row_of(ready.selected).is_none() {
            ready.selected = entry;
        }
        cx.notify();
    }

    fn set_expanded(
        &mut self,
        entry: Entry,
        expanded: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(ready) = self.ready_mut() else {
            return;
        };
        let document = ready.document.clone();
        ready.outline.set_expanded(&document, entry, expanded);
        cx.notify();
    }

    /// Expand every row one level deeper, within a bounded row count.
    pub fn expand_level(&mut self, cx: &mut Context<Self>) {
        let Some(ready) = self.ready_mut() else {
            return;
        };
        let document = ready.document.clone();
        ready.outline.expand_level(&document);
        cx.notify();
    }

    pub fn collapse_all(&mut self, cx: &mut Context<Self>) {
        let Some(ready) = self.ready_mut() else {
            return;
        };
        let document = ready.document.clone();
        ready.outline.collapse_all(&document);
        ready.selected = Entry::Node(ready.outline.root());
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }

    fn open_as_root(&mut self, id: NodeId, cx: &mut Context<Self>) {
        let Some(ready) = self.ready_mut() else {
            return;
        };
        let document = ready.document.clone();
        ready.outline.set_root(&document, id);
        ready.selected = Entry::Node(id);
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }

    fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let Some(ready) = self.ready() else { return };
        let rows = ready.outline.rows();
        let Some(current) = ready.outline.row_of(ready.selected) else {
            return;
        };
        let target = (current as isize + delta)
            .clamp(0, rows.len() as isize - 1) as usize;
        let entry = rows[target].entry;
        self.select(entry, true, cx);
    }

    fn select_parent(&mut self, cx: &mut Context<Self>) {
        let Some(ready) = self.ready() else { return };
        let rows = ready.outline.rows();
        let Some(current) = ready.outline.row_of(ready.selected) else {
            return;
        };
        let depth = rows[current].depth;
        if let Some(parent) =
            rows[..current].iter().rev().find(|row| row.depth < depth)
        {
            let entry = parent.entry;
            self.select(entry, true, cx);
        }
    }

    fn key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keystroke = &event.keystroke;
        let command =
            keystroke.modifiers.platform || keystroke.modifiers.control;
        if (command && keystroke.key == "f") || keystroke.key == "/" {
            self.open_search(window, cx);
            cx.stop_propagation();
            return;
        }
        let Some(ready) = self.ready() else { return };
        let selected = ready.selected;
        let expandable = Outline::is_expandable(&ready.document, selected);
        let expanded = ready.outline.is_expanded(selected);
        match keystroke.key.as_str() {
            "down" => self.move_selection(1, cx),
            "up" => self.move_selection(-1, cx),
            "pagedown" => self.move_selection(20, cx),
            "pageup" => self.move_selection(-20, cx),
            "home" => self.move_selection(isize::MIN / 2, cx),
            "end" => self.move_selection(isize::MAX / 2, cx),
            "right" if expandable && !expanded => {
                self.set_expanded(selected, true, cx)
            }
            "right" => self.move_selection(1, cx),
            "left" if expanded => self.set_expanded(selected, false, cx),
            "left" => self.select_parent(cx),
            "enter" | "space" if expandable => self.toggle(selected, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn schedule_search(&mut self, cx: &mut Context<Self>) {
        let query = self.search_input.read(cx).value().to_string();
        self.search.cancel.store(true, Ordering::Relaxed);
        self.search._task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(180))
                .await;
            let _ = this.update(cx, |this, cx| this.run_search(query, cx));
        }));
    }

    fn run_search(&mut self, query: String, cx: &mut Context<Self>) {
        self.search.cancel.store(true, Ordering::Relaxed);
        let query = query.trim().to_owned();
        self.search.query = query.clone();
        self.search.matches = Arc::default();
        self.search.current = None;
        let Some(document) = self.ready().map(|ready| ready.document.clone())
        else {
            self.search.running = false;
            cx.notify();
            return;
        };
        if query.is_empty() {
            self.search.running = false;
            self.search._task = None;
            cx.notify();
            return;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        self.search.cancel = cancel.clone();
        self.search.running = true;
        let work = cx.background_spawn({
            let query = query.clone();
            async move {
                pagemd_json::search(&document, &query, MATCH_LIMIT, &cancel)
            }
        });
        self.search._task = Some(cx.spawn(async move |this, cx| {
            let matches = work.await;
            let _ = this.update(cx, |this, cx| {
                if this.search.query != query {
                    return;
                }
                this.search.running = false;
                this.search.matches = Arc::new(matches);
                if !this.search.matches.is_empty() {
                    this.show_match(0, cx);
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn show_match(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(id) = self.search.matches.get(index).copied() else {
            return;
        };
        self.search.current = Some(index);
        self.reveal(id, cx);
    }

    fn step_match(&mut self, delta: isize, cx: &mut Context<Self>) {
        let len = self.search.matches.len();
        if len == 0 {
            return;
        }
        let current = self.search.current.map_or(-1, |c| c as isize);
        let next = (current + delta).rem_euclid(len as isize) as usize;
        self.show_match(next, cx);
    }

    fn copy(text: String, cx: &mut App) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
    }
}

struct Palette {
    string: Hsla,
    number: Hsla,
    literal: Hsla,
    muted: Hsla,
    faint: Hsla,
    accent: Hsla,
    mark: Hsla,
    current: Hsla,
    guide: Hsla,
}

fn palette(cx: &App) -> Palette {
    let theme = cx.theme();
    let dark = theme.is_dark();
    let color = |light: u32, dark_value: u32| -> Hsla {
        rgb(if dark { dark_value } else { light }).into()
    };
    Palette {
        string: color(0x1a7f37, 0x7ee787),
        number: color(0x0b5cad, 0x79c0ff),
        literal: color(0x8250df, 0xd2a8ff),
        muted: theme.muted_foreground,
        faint: theme.muted_foreground.opacity(0.6),
        accent: theme.primary,
        mark: color(0xfde68a, 0x6b5a1d),
        current: color(0xf59e0b, 0xb7791f),
        guide: theme.border.opacity(0.7),
    }
}

fn icon_button(
    id: impl Into<ElementId>,
    icon: Lucide,
    tip: &'static str,
    enabled: bool,
    active: bool,
    cx: &App,
) -> Stateful<Div> {
    let theme = cx.theme();
    let (fg, muted, hover) =
        (theme.foreground, theme.muted_foreground, theme.secondary);
    div()
        .id(id)
        .size(px(24.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .text_color(if !enabled {
            muted.opacity(0.4)
        } else if active {
            theme.primary
        } else {
            muted
        })
        .when(enabled, |this| {
            this.cursor_pointer()
                .hover(move |style| style.bg(hover).text_color(fg))
        })
        .child(Icon::new(icon).small())
        .tooltip(move |window, cx| Tooltip::new(tip).build(window, cx))
}

fn highlighted(
    text: String,
    query: &str,
    color: Option<Hsla>,
    mark: Hsla,
) -> StyledText {
    let ranges = pagemd_json::match_ranges(&text, query);
    let style = HighlightStyle {
        background_color: Some(mark),
        ..Default::default()
    };
    let mut highlights: Vec<_> =
        ranges.into_iter().map(|range| (range, style)).collect();
    if let Some(color) = color {
        let base = HighlightStyle {
            color: Some(color),
            ..Default::default()
        };
        let mut runs = vec![];
        let mut at = 0;
        for (range, mut style) in highlights.drain(..) {
            if range.start > at {
                runs.push((at..range.start, base));
            }
            style.color = Some(color);
            at = range.end;
            runs.push((range, style));
        }
        if at < text.len() {
            runs.push((at..text.len(), base));
        }
        highlights = runs;
    }
    StyledText::new(text).with_highlights(highlights)
}

impl JsonView {
    fn render_row(
        &self,
        index: usize,
        ready: &Ready,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let document = &ready.document;
        let row = ready.outline.rows()[index];
        let entry = row.entry;
        let selected = entry == ready.selected;
        let expandable = Outline::is_expandable(document, entry);
        let expanded = ready.outline.is_expanded(entry);
        let query = self.search.query.as_str();
        let current = self
            .search
            .current
            .and_then(|i| self.search.matches.get(i))
            .is_some_and(|id| entry == Entry::Node(*id));
        let mark = if current {
            palette.current
        } else {
            palette.mark
        };
        let theme = cx.theme();
        let mut line = h_flex()
            .id(("json-row", index))
            .test_support()
            .relative()
            .h(px(ROW_HEIGHT))
            .w_full()
            .min_w_0()
            .pl(px(8.))
            .pr(px(SCROLLBAR_ROOM))
            .items_center()
            .whitespace_nowrap()
            .when(selected, |this| this.bg(palette.accent.opacity(0.12)))
            .when(!selected, |this| {
                this.hover(|style| style.bg(theme.secondary.opacity(0.6)))
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    window.focus(&this.focus, cx);
                    this.select(entry, false, cx);
                    if event.click_count == 2 {
                        this.toggle(entry, cx);
                    }
                }),
            );
        if selected {
            line = line.child(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .bottom_0()
                    .w(px(2.))
                    .bg(palette.accent),
            );
        }
        for _ in 0..row.depth {
            line = line.child(
                div().w(px(INDENT)).h_full().flex_none().child(
                    div()
                        .ml(px(7.))
                        .h_full()
                        .border_l_1()
                        .border_color(palette.guide),
                ),
            );
        }
        line = line.child(
            div()
                .id(("json-caret", index))
                .size(px(16.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .text_color(palette.faint)
                .when(expandable, |this| {
                    this.cursor_pointer()
                        .hover(|style| style.text_color(theme.foreground))
                        .child(
                            Icon::new(if expanded {
                                Lucide::ChevronDown
                            } else {
                                Lucide::ChevronRight
                            })
                            .xsmall(),
                        )
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, window, cx| {
                                window.focus(&this.focus, cx);
                                this.select(entry, false, cx);
                                this.toggle(entry, cx);
                                cx.stop_propagation();
                            }),
                        )
                }),
        );
        let (label, colon) = match (entry, row.label) {
            (Entry::Range { start, end, .. }, _) => {
                (format!("[{start} … {}]", end - 1), false)
            }
            (Entry::Node(0), Label::Root) => ("$".into(), false),
            (Entry::Node(id), Label::Root) => {
                let parent = document.parent(id).unwrap_or_default();
                let segment = document.segment(parent, id);
                (
                    segment.strip_prefix('.').unwrap_or(&segment).to_owned(),
                    true,
                )
            }
            (Entry::Node(id), Label::Key) => {
                (document.key(id).unwrap_or_default().into_owned(), true)
            }
            (_, Label::Index(index)) => (index.to_string(), true),
            (_, Label::Range) => (String::new(), false),
        };
        let label_color = match row.label {
            Label::Index(_) | Label::Range => palette.muted,
            _ => theme.foreground,
        };
        line = line.child(
            div()
                .flex_none()
                .max_w(px(360.))
                .truncate()
                .text_color(label_color)
                .child(highlighted(label, query, None, mark)),
        );
        if colon {
            line = line.child(
                div()
                    .flex_none()
                    .mr(px(6.))
                    .text_color(palette.faint)
                    .child(":"),
            );
        }
        if let Entry::Node(id) = entry {
            let kind = document.kind(id);
            if kind.is_container() {
                if !expanded {
                    line = line.child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_color(palette.muted)
                            .child(pagemd_json::summary(
                                document,
                                id,
                                SUMMARY_CHARS,
                            )),
                    );
                }
                line = line.child(
                    div()
                        .flex_none()
                        .ml(px(8.))
                        .px(px(6.))
                        .h(px(16.))
                        .flex()
                        .items_center()
                        .rounded(px(8.))
                        .bg(if selected {
                            theme.background
                        } else {
                            theme.secondary
                        })
                        .text_color(palette.muted)
                        .text_size(px(10.5))
                        .font_family(theme.font_family.clone())
                        .child(pagemd_json::badge(document, id)),
                );
            } else {
                let color = match kind {
                    Kind::String => palette.string,
                    Kind::Number => palette.number,
                    Kind::Bool => palette.literal,
                    _ => palette.muted,
                };
                line = line.child(
                    div()
                        .min_w_0()
                        .truncate()
                        .when(kind == Kind::Null, |this| this.italic())
                        .child(highlighted(
                            pagemd_json::scalar(document, id),
                            query,
                            Some(color),
                            mark,
                        )),
                );
            }
            if selected {
                line = line.child(
                    h_flex()
                        .ml_auto()
                        .pl(px(12.))
                        .gap(px(1.))
                        .flex_none()
                        .when(!self.inspector, |this| {
                            this.child(
                                icon_button(
                                    "json-inspect",
                                    Lucide::PanelRight,
                                    "Inspect",
                                    true,
                                    false,
                                    cx,
                                )
                                .test_support()
                                .on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.set_inspector(true, cx)
                                    }),
                                ),
                            )
                        })
                        .when(
                            kind.is_container() && id != ready.outline.root(),
                            |this| {
                                this.child(
                                    icon_button(
                                        "json-open-root",
                                        Lucide::Scan,
                                        "Open as root",
                                        true,
                                        false,
                                        cx,
                                    )
                                    .test_support()
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.open_as_root(id, cx)
                                        },
                                    )),
                                )
                            },
                        ),
                );
            }
        }
        match entry {
            Entry::Node(id) => {
                let document = document.clone();
                line.on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, _, window, cx| {
                        window.focus(&this.focus, cx);
                        this.select(entry, false, cx);
                    }),
                )
                .context_menu(move |menu, _, _| {
                    Self::copy_menu(menu, &document, id, true)
                })
                .into_any_element()
            }
            Entry::Range { .. } => line.into_any_element(),
        }
    }

    /// The inspector width that leaves the tree its minimum room.
    fn shown_inspector_width(&self) -> f32 {
        let room = if self.body_width > 0. {
            self.body_width - TREE_MIN
        } else {
            f32::INFINITY
        };
        self.inspector_width.min(room).max(INSPECTOR_MIN)
    }

    fn resize_inspector(&mut self, x: f32, cx: &mut Context<Self>) {
        let Some(resize) = self.resizing else {
            return;
        };
        self.inspector_width = (resize.width + resize.x - x).max(INSPECTOR_MIN);
        self.inspector_width = self.shown_inspector_width();
        cx.notify();
    }

    fn copy_menu(
        menu: PopupMenu,
        document: &Arc<Document>,
        id: NodeId,
        with_path: bool,
    ) -> PopupMenu {
        let path = document.path(id);
        let value = document.clone();
        menu.when(with_path, |menu| {
            menu.item(
                PopupMenuItem::new("Copy path")
                    .icon(Icon::new(Lucide::Hash))
                    .on_click(move |_, _, cx| Self::copy(path.clone(), cx)),
            )
        })
        .item(
            PopupMenuItem::new("Copy value")
                .icon(Icon::new(Lucide::Copy))
                .on_click(move |_, _, cx| {
                    Self::copy(value.raw(id).to_owned(), cx)
                }),
        )
    }

    /// A search button that expands into the search box.
    fn render_search(&self, view: WeakEntity<Self>, cx: &App) -> AnyElement {
        if !self.search_open {
            return icon_button(
                "json-search-open",
                Lucide::Search,
                "Search (⌘F)",
                self.ready().is_some(),
                false,
                cx,
            )
            .on_click(move |_, window, cx| {
                let _ =
                    view.update(cx, |view, cx| view.open_search(window, cx));
            })
            .test_support()
            .into_any_element();
        }
        let close = view.clone();
        div()
            .id("json-search")
            .test_support()
            .flex_none()
            .w(px(SEARCH_WIDTH))
            .capture_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    let _ = close
                        .update(cx, |view, cx| view.close_search(window, cx));
                    cx.stop_propagation();
                }
            })
            .child(self.render_search_input(view, cx))
            .into_any_element()
    }

    fn render_search_input(&self, view: WeakEntity<Self>, cx: &App) -> Input {
        let theme = cx.theme();
        let matches = self.search.matches.len();
        let step = move |delta: isize| {
            let view = view.clone();
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                let _ = view.update(cx, |view, cx| view.step_match(delta, cx));
            }
        };
        Input::new(&self.search_input)
            .small()
            .disabled(self.ready().is_none())
            .prefix(
                Icon::new(Lucide::Search)
                    .small()
                    .text_color(theme.muted_foreground),
            )
            .suffix(
                h_flex()
                    .gap(px(2.))
                    .items_center()
                    .child(
                        div()
                            .id("json-match-count")
                            .test_support()
                            .text_size(px(11.))
                            .text_color(theme.muted_foreground)
                            .child(self.match_count()),
                    )
                    .child(
                        icon_button(
                            "json-prev",
                            Lucide::ChevronUp,
                            "Previous match",
                            matches > 0,
                            false,
                            cx,
                        )
                        .size(px(20.))
                        .on_click(step(-1)),
                    )
                    .child(
                        icon_button(
                            "json-next",
                            Lucide::ChevronDown,
                            "Next match",
                            matches > 0,
                            false,
                            cx,
                        )
                        .size(px(20.))
                        .on_click(step(1)),
                    ),
            )
    }

    fn match_count(&self) -> String {
        let matches = self.search.matches.len();
        if self.search.query.is_empty() {
            String::new()
        } else if self.search.running {
            "…".into()
        } else if let Some(current) = self.search.current {
            format!(
                "{} / {}{}",
                pagemd_json::count(current + 1),
                pagemd_json::count(matches),
                if matches >= MATCH_LIMIT { "+" } else { "" }
            )
        } else {
            "0".into()
        }
    }

    fn render_toolbar(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.weak_entity();
        let search = self.render_search(view.clone(), cx);
        let crumbs = self.render_crumbs(view, cx);
        let theme = cx.theme();
        let ready = self.ready();
        let meta = match &self.phase {
            Phase::Ready(ready) => format!(
                "{} · {} values",
                pagemd_json::bytes(ready.document.byte_len()),
                pagemd_json::compact_count(ready.document.node_count())
            ),
            Phase::Loading(progress) => format!(
                "{} / {}",
                pagemd_json::bytes(progress.read.load(Ordering::Relaxed)),
                pagemd_json::bytes(progress.total.load(Ordering::Relaxed))
            ),
            _ => String::new(),
        };
        let enabled = ready.is_some();
        h_flex()
            .id("json-toolbar")
            .test_support()
            .flex_none()
            .h(px(40.))
            .px(px(10.))
            .gap(px(10.))
            .items_center()
            .border_b_1()
            .border_color(theme.border)
            .when_some(self.title.clone(), |this, title| {
                this.child(
                    h_flex()
                        .gap(px(6.))
                        .min_w_0()
                        .items_center()
                        .child(
                            Icon::new(Lucide::Braces)
                                .small()
                                .text_color(theme.primary),
                        )
                        .child(div().font_semibold().truncate().child(title)),
                )
            })
            .child(crumbs)
            .child(search)
            .child(
                div()
                    .flex_none()
                    .truncate()
                    .text_right()
                    .text_size(px(12.))
                    .text_color(theme.muted_foreground)
                    .child(meta),
            )
            .child(
                h_flex()
                    .flex_none()
                    .gap(px(2.))
                    .items_center()
                    .child(
                        icon_button(
                            "json-expand-level",
                            Lucide::ChevronsUpDown,
                            "Expand one level",
                            enabled,
                            false,
                            cx,
                        )
                        .on_click(
                            cx.listener(|this, _, _, cx| this.expand_level(cx)),
                        ),
                    )
                    .child(
                        icon_button(
                            "json-collapse-all",
                            Lucide::ChevronsDownUp,
                            "Collapse all",
                            enabled,
                            false,
                            cx,
                        )
                        .on_click(
                            cx.listener(|this, _, _, cx| this.collapse_all(cx)),
                        ),
                    ),
            )
            .into_any_element()
    }

    /// The selected value's path; earlier segments select their value.
    fn render_crumbs(&self, view: WeakEntity<Self>, cx: &App) -> AnyElement {
        let theme = cx.theme();
        let Some(ready) = self.ready() else {
            return div().flex_1().into_any_element();
        };
        let document = &ready.document;
        let (mut id, range) = match ready.selected {
            Entry::Node(id) => (id, None),
            Entry::Range { parent, start, end } => (parent, Some((start, end))),
        };
        let mut parts = vec![];
        while let Some(parent) = document.parent(id) {
            parts.push((Some(id), document.segment(parent, id)));
            id = parent;
        }
        parts.push((Some(0), "$".into()));
        parts.reverse();
        if let Some((start, end)) = range {
            parts.push((None, format!("[{start} … {}]", end - 1)));
        }
        let last = parts.len() - 1;
        let mut crumbs = h_flex()
            .id("json-crumbs")
            .test_support()
            .flex_1()
            .min_w_0()
            .gap(px(1.))
            .items_center()
            .overflow_x_scroll()
            .font_family(theme.mono_font_family.clone())
            .text_size(px(12.));
        for (index, (target, segment)) in parts.into_iter().enumerate() {
            let (dot, text) = match segment.strip_prefix('.') {
                Some(key) => (true, key.to_owned()),
                None => (false, segment),
            };
            if dot {
                crumbs = crumbs.child(
                    div()
                        .text_color(theme.muted_foreground.opacity(0.6))
                        .child("."),
                );
            }
            let current = index == last;
            crumbs = crumbs.child(
                div()
                    .id(("json-crumb", index))
                    .test_support()
                    .flex_none()
                    .px(px(4.))
                    .py(px(1.))
                    .rounded(px(5.))
                    .when(current, |this| {
                        this.text_color(theme.foreground).font_semibold()
                    })
                    .when(!current, |this| {
                        this.text_color(theme.muted_foreground)
                            .cursor_pointer()
                            .hover(|style| {
                                style
                                    .bg(theme.secondary)
                                    .text_color(theme.foreground)
                            })
                    })
                    .when_some(target.filter(|_| !current), |this, target| {
                        let view = view.clone();
                        this.on_click(move |_, _, cx| {
                            let _ = view
                                .update(cx, |view, cx| view.reveal(target, cx));
                        })
                    })
                    .child(text),
            );
        }
        crumbs.into_any_element()
    }

    fn render_inspector(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(ready) = self.ready_mut() else {
            return div().into_any_element();
        };
        let document = ready.document.clone();
        let selected = ready.selected;
        let mut reset = false;
        let preview = match &ready.preview {
            Some((entry, text)) if *entry == selected => text.clone(),
            _ => {
                reset = true;
                let text: SharedString = match selected {
                    Entry::Node(id) => {
                        pagemd_json::pretty(&document, id, PREVIEW_LINES)
                            .text
                            .into()
                    }
                    Entry::Range { .. } => SharedString::default(),
                };
                ready.preview = Some((selected, text.clone()));
                text
            }
        };
        if reset {
            self.preview_scroll.set_offset(Point::default());
            self.facts_scroll.set_offset(Point::default());
        }
        let theme = cx.theme();
        let mut facts: Vec<(&'static str, String, Option<Hsla>)> = vec![];
        match selected {
            Entry::Node(id) => {
                let kind = document.kind(id);
                let palette = palette(cx);
                let color = match kind {
                    Kind::Object | Kind::Array => palette.accent,
                    Kind::String => palette.string,
                    Kind::Number => palette.number,
                    Kind::Bool => palette.literal,
                    Kind::Null => palette.muted,
                };
                facts.push(("Type", kind.name().into(), Some(color)));
                let len = document.len(id);
                match kind {
                    Kind::Object => {
                        facts.push(("Keys", pagemd_json::count(len), None))
                    }
                    Kind::Array => {
                        facts.push(("Items", pagemd_json::count(len), None))
                    }
                    Kind::String if document.raw(id).len() < 1 << 22 => facts
                        .push((
                            "Length",
                            pagemd_json::count(
                                document
                                    .string(id)
                                    .unwrap_or_default()
                                    .chars()
                                    .count(),
                            ),
                            None,
                        )),
                    _ => {}
                }
                let (start, end) = document.span(id);
                facts.push(("Size", pagemd_json::bytes(end - start), None));
                facts.push((
                    "Depth",
                    pagemd_json::count(document.depth(id)),
                    None,
                ));
                facts.push((
                    "Byte offset",
                    pagemd_json::count(start as usize),
                    None,
                ));
            }
            Entry::Range { parent, start, end } => {
                facts.push((
                    "Items",
                    pagemd_json::count((end - start) as usize),
                    None,
                ));
                facts.push((
                    "Of",
                    pagemd_json::count(document.len(parent)),
                    None,
                ));
            }
        }
        let raw = match selected {
            Entry::Node(id) => Some(id),
            Entry::Range { .. } => None,
        };
        let close = icon_button(
            "json-inspector-close",
            Lucide::X,
            "Close inspector",
            true,
            false,
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| this.set_inspector(false, cx)))
        .test_support();
        let root = self.ready().map(|ready| ready.outline.root());
        let mut bar = h_flex()
            .id("json-inspector-bar")
            .test_support()
            .flex_none()
            .h(px(32.))
            .px(px(8.))
            .gap(px(1.))
            .items_center()
            .border_b_1()
            .border_color(theme.border);
        if let Some(id) = raw {
            let path = document.path(id);
            let value = document.clone();
            bar = bar
                .child(
                    icon_button(
                        "json-inspector-copy-path",
                        Lucide::Hash,
                        "Copy path",
                        true,
                        false,
                        cx,
                    )
                    .test_support()
                    .on_click(move |_, _, cx| Self::copy(path.clone(), cx)),
                )
                .child(
                    icon_button(
                        "json-inspector-copy-value",
                        Lucide::Copy,
                        "Copy value",
                        true,
                        false,
                        cx,
                    )
                    .test_support()
                    .on_click(move |_, _, cx| {
                        Self::copy(value.raw(id).to_owned(), cx)
                    }),
                )
                .when(
                    document.kind(id).is_container() && root != Some(id),
                    |bar| {
                        bar.child(
                            icon_button(
                                "json-inspector-open-root",
                                Lucide::Scan,
                                "Open as root",
                                true,
                                false,
                                cx,
                            )
                            .test_support()
                            .on_click(cx.listener(
                                move |this, _, _, cx| this.open_as_root(id, cx),
                            )),
                        )
                    },
                );
        }
        let bar = bar.child(div().flex_1()).child(close);
        // Shrinks and scrolls on its own when a short inspector runs out of
        // room, so the preview keeps its least height.
        let mut grid = v_flex()
            .id("json-facts")
            .test_support()
            .relative()
            .flex_shrink(1.)
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.facts_scroll)
            .px(px(14.))
            .py(px(12.))
            .gap(px(6.))
            .border_b_1()
            .border_color(theme.border)
            .text_size(px(12.));
        for (label, value, color) in facts {
            grid = grid.child(
                h_flex()
                    .gap(px(14.))
                    .child(
                        div()
                            .w(px(84.))
                            .flex_none()
                            .text_color(theme.muted_foreground)
                            .child(label),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .when_some(color, |this, color| {
                                this.text_color(color)
                            })
                            .child(value),
                    ),
            );
        }
        let line = theme.primary.opacity(0.6);
        let active = self.resizing.is_some();
        let handle = div()
            .id("json-inspector-resize")
            .test_support()
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(-4.))
            .w(px(7.))
            .flex()
            .justify_center()
            .cursor_col_resize()
            .child(
                div()
                    .w(px(2.))
                    .h_full()
                    .when(active, |this| this.bg(line))
                    .hover(move |style| style.bg(line)),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.resizing = Some(Resize {
                        x: f32::from(event.position.x),
                        width: this.inspector_width,
                    });
                    cx.notify();
                }),
            )
            .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                if event.click_count() == 2 {
                    this.resizing = None;
                    this.inspector_width = INSPECTOR_WIDTH;
                    cx.notify();
                }
            }));
        v_flex()
            .id("json-inspector")
            .test_support()
            .relative()
            .w(px(self.shown_inspector_width()))
            .flex_none()
            .h_full()
            .min_h_0()
            .border_l_1()
            .border_color(theme.border)
            .child(bar)
            .child(
                grid.child(
                    div().absolute().size_0().child(
                        Scrollbar::new(&self.facts_scroll)
                            .id("json-facts-scrollbar")
                            .axis(ScrollbarAxis::Vertical),
                    ),
                ),
            )
            .when_some(raw, |this, id| {
                this.child(
                    div()
                        .id("json-preview")
                        .test_support()
                        .flex_1()
                        .min_h(px(PREVIEW_MIN))
                        .overflow_scroll()
                        .relative()
                        .track_scroll(&self.preview_scroll)
                        .px(px(14.))
                        .py(px(12.))
                        .font_family(theme.mono_font_family.clone())
                        .text_size(px(12.))
                        .whitespace_nowrap()
                        .child(preview)
                        // At the content origin; see the bar's viewport bounds.
                        .child(
                            div().absolute().size_0().child(
                                Scrollbar::new(&self.preview_scroll)
                                    .id("json-preview-scrollbar")
                                    .axis(ScrollbarAxis::Both),
                            ),
                        )
                        .context_menu(move |menu, _, _| {
                            Self::copy_menu(menu, &document, id, false)
                        }),
                )
            })
            .child(handle)
            .into_any_element()
    }

    fn render_status(
        &self,
        ready: &Ready,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme();
        let summary = if self.search.query.is_empty() {
            format!(
                "{} values",
                pagemd_json::compact_count(ready.document.node_count())
            )
        } else {
            let matches = self.search.matches.len();
            format!(
                "{}{} matches",
                pagemd_json::count(matches),
                if matches >= MATCH_LIMIT { "+" } else { "" }
            )
        };
        let depth = match ready.selected {
            Entry::Node(id) => format!("Depth {}", ready.document.depth(id)),
            Entry::Range { .. } => String::new(),
        };
        h_flex()
            .id("json-status")
            .test_support()
            .flex_none()
            .h(px(24.))
            .px(px(12.))
            .gap(px(14.))
            .items_center()
            .border_t_1()
            .border_color(theme.border)
            .text_size(px(11.))
            .text_color(theme.muted_foreground)
            .child(summary)
            .child(depth)
            .child(div().flex_1())
            .child(format!("Indexed in {:.2} s", ready.elapsed.as_secs_f32()))
            .child("UTF-8")
            .into_any_element()
    }

    fn render_loading(
        &self,
        progress: &Progress,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme();
        let fraction = progress.fraction();
        let indexing = progress.read.load(Ordering::Relaxed)
            >= progress.total.load(Ordering::Relaxed)
            && progress.total.load(Ordering::Relaxed) > 0;
        v_flex()
            .id("json-loading")
            .test_support()
            .flex_1()
            .min_h_0()
            .child(
                div().h(px(2.)).w_full().bg(theme.border).child(
                    div().h_full().w(relative(fraction)).bg(theme.primary),
                ),
            )
            .child(
                h_flex()
                    .pt(px(96.))
                    .gap(px(8.))
                    .justify_center()
                    .items_center()
                    .text_size(px(12.))
                    .text_color(theme.muted_foreground)
                    .child(format!(
                        "{} {:.0}%",
                        if indexing { "Indexing" } else { "Reading" },
                        fraction * 100.
                    ))
                    .child(
                        icon_button(
                            "json-cancel",
                            Lucide::X,
                            "Cancel",
                            true,
                            false,
                            cx,
                        )
                        .on_click(
                            cx.listener(|this, _, _, cx| this.cancel(cx)),
                        ),
                    ),
            )
            .into_any_element()
    }
}

impl Focusable for JsonView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

const SEARCH_WIDTH: f32 = 280.;

/// The path of the selected value and the search box, shown in a host's
/// header row; see [`JsonView::header`].
pub struct JsonHeader {
    view: WeakEntity<JsonView>,
    _observe: Subscription,
}

impl Render for JsonHeader {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let root = h_flex()
            .id("json-header")
            .test_support()
            .flex_1()
            .min_w_0()
            .gap(px(8.))
            .items_center();
        let Some(view) = self.view.upgrade() else {
            return root;
        };
        let weak = self.view.clone();
        let json = view.read(cx);
        root.child(json.render_crumbs(weak.clone(), cx))
            .child(json.render_search(weak, cx))
    }
}

impl Render for JsonView {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let toolbar = self.toolbar.then(|| self.render_toolbar(cx));
        let theme = cx.theme();
        let root = v_flex()
            .id("json-view")
            .test_support()
            .key_context("JsonView")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .size_full()
            .min_h_0()
            .bg(theme.background)
            .text_color(theme.foreground)
            .text_size(px(13.))
            .when(self.resizing.is_some(), |this| {
                this.cursor_col_resize()
                    .on_mouse_move(cx.listener(
                        |this, event: &MouseMoveEvent, _, cx| {
                            if event.pressed_button == Some(MouseButton::Left) {
                                this.resize_inspector(
                                    f32::from(event.position.x),
                                    cx,
                                );
                            } else {
                                this.resizing = None;
                                cx.notify();
                            }
                        },
                    ))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.resizing = None;
                            cx.notify();
                        }),
                    )
            })
            .children(toolbar);
        match &self.phase {
            Phase::Empty => root.into_any_element(),
            Phase::Loading(progress) => {
                let progress = progress.clone();
                root.child(self.render_loading(&progress, cx))
                    .into_any_element()
            }
            Phase::Failed(error) => {
                let error = error.clone();
                let muted = cx.theme().muted_foreground;
                root.child(
                    v_flex()
                        .id("json-error")
                        .test_support()
                        .flex_1()
                        .pt(px(96.))
                        .px(px(24.))
                        .gap(px(10.))
                        .items_center()
                        .text_color(muted)
                        .child(Icon::new(Lucide::Braces).large())
                        .child(
                            div()
                                .text_size(px(12.))
                                .whitespace_normal()
                                .text_center()
                                .child(error),
                        ),
                )
                .into_any_element()
            }
            Phase::Ready(_) => {
                let (status, count) = {
                    let ready = self.ready().unwrap();
                    (self.render_status(ready, cx), ready.outline.rows().len())
                };
                let inspector =
                    self.inspector.then(|| self.render_inspector(cx));
                let mono = cx.theme().mono_font_family.clone();
                let list = uniform_list(
                    "json-rows",
                    count,
                    cx.processor(
                        |this, range: std::ops::Range<usize>, _, cx| {
                            let Some(ready) = this.ready() else {
                                return vec![];
                            };
                            let palette = palette(cx);
                            let end = range.end.min(ready.outline.rows().len());
                            (range.start..end)
                                .map(|index| {
                                    this.render_row(index, ready, &palette, cx)
                                })
                                .collect::<Vec<_>>()
                        },
                    ),
                )
                .track_scroll(&self.scroll)
                .size_full();
                let view = cx.entity().downgrade();
                let measure = canvas(
                    move |bounds, _, cx| {
                        let width = f32::from(bounds.size.width);
                        _ = view.update(cx, |this, cx| {
                            if this.body_width != width {
                                this.body_width = width;
                                cx.notify();
                            }
                        });
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full();
                root.child(
                    h_flex()
                        .relative()
                        .flex_1()
                        .min_h_0()
                        .items_start()
                        .child(measure)
                        .child(
                            div()
                                .id("json-tree")
                                .test_support()
                                .relative()
                                .flex_1()
                                .min_w_0()
                                .h_full()
                                .overflow_hidden()
                                .py(px(4.))
                                .font_family(mono)
                                .text_size(px(12.5))
                                .child(list)
                                .child(Scrollbar::vertical(&self.scroll)),
                        )
                        .children(inspector),
                )
                .child(status)
                .into_any_element()
            }
        }
    }
}
