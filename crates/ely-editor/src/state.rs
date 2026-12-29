use std::{cell::Cell, collections::BTreeSet, ops::Range, time::Duration};

use gpui::{
    App, AppContext as _, Context, EventEmitter, FocusHandle, Focusable, FontWeight, Pixels,
    ScrollStrategy, SharedString, Subscription, Task, UniformListScrollHandle, Window,
};

use super::{
    anchors,
    buffer::Buffer,
    column::GutterColumn,
    cursor::{Selection, merged},
    decor::{CodeLens, Diagnostic, DiffHunk, GhostText, GitMark, InlayHint},
    measure::Extent,
    view::Frame,
};
use crate::{
    forms::{History, InputEvent, TextInput},
    theme::{ActiveTheme, Theme},
};

/// How the gutter numbers lines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineNumbers {
    /// Numbers counted from the first line.
    #[default]
    Absolute,
    /// Distances from the cursor's line, which shows its own number.
    Relative,
    /// No numbers.
    Hidden,
}

/// How the cursor draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CursorShape {
    /// A thin bar between characters.
    #[default]
    Line,
    /// A box over a character.
    Block,
    /// A bar under a character.
    Underline,
}

/// What the editor tells its owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditorEvent {
    /// The text changed.
    Changed,
    /// A press on a code lens: its line and the item's place.
    Lens(usize, usize),
    /// The inline chat's prompt, sent.
    Asked(SharedString),
    /// The inline chat closed.
    ChatClosed,
    /// The read-only banner's action.
    Unlock,
}

/// The editor's look and manners.
#[derive(Clone, Debug)]
pub(crate) struct Options {
    pub language: SharedString,
    pub numbers: LineNumbers,
    pub cursor: CursorShape,
    /// Whether the caret draws; shown by default.
    pub show_caret: bool,
    pub whitespace: bool,
    pub guides: bool,
    pub rulers: Vec<usize>,
    pub rainbow: bool,
    pub minimap: bool,
    pub sticky: bool,
    pub read_only: bool,
    /// Whether a read-only editor shows the read-only banner above the code.
    pub read_only_notice: bool,
    /// Whether gutter rows draw on the theme's sunken strip.
    pub gutter_strip: bool,
    /// Whether the gutter drops empty optional slots instead of keeping their columns.
    pub adaptive_gutter: bool,
    pub tab: usize,
    pub highlighter: Option<super::prose::LineHighlighter>,
    /// Text size against the theme's.
    pub scale: f32,
    /// The code family; otherwise the theme's monospace family.
    pub font_family: Option<SharedString>,
    /// The code size in pixels; otherwise the theme's small text size times `scale`.
    pub font_size: Option<f32>,
    /// The base code weight; otherwise normal.
    pub font_weight: Option<FontWeight>,
    /// Row height as a multiple of the text size; otherwise the theme's leading.
    pub line_height: Option<f32>,
    /// Lines but the caret's fade.
    pub focus_line: bool,
    /// The caret's line stays mid-view.
    pub typewriter: bool,
    /// Long lines go on in further rows at the view's width.
    pub wrap: bool,
}

/// What the owner lays over the code.
#[derive(Clone, Debug, Default)]
pub(crate) struct Marks {
    pub diagnostics: Vec<Diagnostic>,
    pub backgrounds: Vec<(Range<usize>, gpui::Hsla)>,
    pub hints: Vec<InlayHint>,
    pub lenses: Vec<CodeLens>,
    pub ghost: Option<GhostText>,
    pub hunks: Vec<DiffHunk>,
    pub git: Vec<(usize, GitMark)>,
    /// Spans whose lines the owner marks in the gutter's bar, as a find marks its matches.
    pub bars: Vec<(Range<usize>, gpui::Hsla)>,
    pub breakpoints: BTreeSet<usize>,
    pub chat: Option<usize>,
    /// The owner's offsets; an edit over one drops it.
    pub anchors: Vec<Option<usize>>,
}

/// The text and cursors one undo step returns to.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Snapshot {
    pub text: String,
    pub selections: Vec<Selection>,
}

/// A row to reveal after the next frame has laid out the current text.
#[derive(Clone, Copy)]
pub(crate) struct PendingReveal {
    pub offset: usize,
    pub glyph: bool,
    pub strategy: ScrollStrategy,
    pub strict: bool,
}

/// Where the code sat when last painted, in window pixels: its left edge, the top of the first row, a character's width and a row's height.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Metrics {
    /// The code's left edge.
    pub left: Pixels,
    /// The top of the first row.
    pub top: Pixels,
    /// A character's width.
    pub advance: Pixels,
    /// A row's height.
    pub line: Pixels,
    /// The code font's size.
    pub size: Pixels,
    /// The view's height.
    pub height: Pixels,
    /// One wheel line, as the code's list scrolls it.
    pub wheel: Pixels,
}

const BLINK: Duration = Duration::from_millis(530);

/// Code to read and edit: syntax colors, many cursors, folds, a gutter, a minimap, and what tools lay over it.
///
/// ```
/// use ely_editor::{CodeEditor, CursorShape, LineNumbers};
/// use gpui::{App, AppContext, Entity, Window};
///
/// fn editor(window: &mut Window, cx: &mut App) -> Entity<CodeEditor> {
///     cx.new(|cx| {
///         CodeEditor::new("fn main() {}\n", window, cx)
///             .language("rust")
///             .line_numbers(LineNumbers::Relative)
///             .cursor_shape(CursorShape::Block)
///             .minimap()
///     })
/// }
/// ```
pub struct CodeEditor {
    pub(crate) buffer: Buffer,
    pub(crate) selections: Vec<Selection>,
    pub(crate) history: History<Snapshot>,
    /// Undo keeps at most this many bytes of text.
    pub(crate) history_bytes: usize,
    pub(crate) focus: FocusHandle,
    pub(crate) scroll: UniformListScrollHandle,
    pub(crate) folded: BTreeSet<usize>,
    pub(crate) options: Options,
    pub(crate) marks: Marks,
    /// The custom column drawn beside the rows.
    pub(crate) column: Option<Box<dyn GutterColumn>>,
    pub(crate) marked: Option<Range<usize>>,
    /// The text before an input method's composition began, while it runs.
    pub(crate) composing: Option<Snapshot>,
    pub(crate) metrics: Metrics,
    pub(crate) extent: Option<Extent>,
    /// A keyboard move or edit reveals the caret after the next layout.
    pub(crate) reveal_x: bool,
    /// A row reveal waits for the next frame so it reads the current wrap starts.
    pub(crate) pending_reveal: Cell<Option<PendingReveal>>,
    /// The caret row, view and line heights last centered.
    pub(crate) centered: Option<(usize, Pixels, Pixels)>,
    /// Typewriter room rows at each end.
    pub(crate) pad: usize,
    pub(crate) dragging: bool,
    pub(crate) caret_on: bool,
    /// Blink runs only while focused, or unseen cursors redraw forever.
    focused: bool,
    pub(crate) chat_field: gpui::Entity<TextInput>,
    pub(crate) frame: Frame,
    /// The rows' width when last painted, gutter included.
    pub(crate) width: Pixels,
    /// The rows' left edge in the window when last painted.
    pub(crate) left_edge: Pixels,
    blink_epoch: u64,
    _blink: Option<Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<EditorEvent> for CodeEditor {}

impl Focusable for CodeEditor {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// Whether a mark the owner sent fits the text; one that does not is logged and dropped.
fn kept(fits: bool, what: &'static str) -> bool {
    if !fits {
        crate::error!("code editor: {} lies off the text; dropped", what);
    }
    fits
}

impl CodeEditor {
    /// An editor of `text`, one caret at its start.
    pub fn new(text: impl Into<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle().tab_stop(true);
        let chat_field =
            cx.new(|cx| TextInput::new(window, cx).placeholder("Ask to change this code"));
        let subscriptions = vec![
            cx.observe_global::<Theme>(|_, cx| {
                cx.notify();
            }),
            cx.on_focus(&focus, window, |editor, _, cx| {
                editor.focused = true;
                editor.restart_blink(cx);
            }),
            cx.on_blur(&focus, window, |editor, _, cx| {
                editor.focused = false;
                editor.dragging = false;
                editor._blink = None;
                cx.notify();
            }),
            cx.subscribe(&chat_field, |_, field, event, cx| {
                if *event != InputEvent::Submit {
                    return;
                }
                let prompt = field.read(cx).text().trim().to_string();
                if prompt.is_empty() {
                    return;
                }
                crate::info!("code editor: asked, {} bytes", prompt.len());
                field.update(cx, |field, cx| field.set_text("", cx));
                cx.emit(EditorEvent::Asked(prompt.into()));
            }),
        ];
        Self {
            buffer: Buffer::new(text),
            selections: vec![Selection::caret(0)],
            history: History::default(),
            history_bytes: super::prose::HISTORY_BYTES,
            focus,
            scroll: UniformListScrollHandle::new(),
            folded: BTreeSet::new(),
            options: Options {
                language: "Plain text".into(),
                numbers: LineNumbers::Absolute,
                cursor: CursorShape::Line,
                show_caret: true,
                whitespace: false,
                guides: true,
                rulers: Vec::new(),
                rainbow: false,
                minimap: false,
                sticky: false,
                read_only: false,
                read_only_notice: true,
                gutter_strip: false,
                adaptive_gutter: false,
                tab: 4,
                highlighter: None,
                scale: 1.0,
                font_family: None,
                font_size: None,
                font_weight: None,
                line_height: None,
                focus_line: false,
                typewriter: false,
                wrap: false,
            },
            marks: Marks::default(),
            column: None,
            marked: None,
            composing: None,
            metrics: Metrics::default(),
            extent: None,
            reveal_x: false,
            pending_reveal: Cell::new(None),
            centered: None,
            pad: 0,
            dragging: false,
            caret_on: true,
            focused: false,
            chat_field,
            frame: Frame::default(),
            width: Pixels::ZERO,
            left_edge: Pixels::ZERO,
            blink_epoch: 0,
            _blink: None,
            _subscriptions: subscriptions,
        }
    }

    /// The language name it holds for the owner, such as `Rust`; colors come from the highlighter.
    pub fn language(mut self, name: impl Into<SharedString>) -> Self {
        self.options.language = name.into();
        self
    }

    /// How the gutter numbers lines, from the first unless set.
    pub fn line_numbers(mut self, numbers: LineNumbers) -> Self {
        self.options.numbers = numbers;
        self
    }

    /// Adds a column drawn beside the rows, before the built-in gutter.
    pub fn gutter_column(mut self, column: impl GutterColumn) -> Self {
        self.column = Some(Box::new(column));
        self
    }

    /// How the cursor draws, a line unless set.
    pub fn cursor_shape(mut self, shape: CursorShape) -> Self {
        self.options.cursor = shape;
        self
    }

    /// Whether the caret draws; shown by default.
    pub fn show_caret(mut self, show: bool) -> Self {
        self.options.show_caret = show;
        self
    }

    /// Dots for spaces and arrows for tabs.
    pub fn show_whitespace(mut self) -> Self {
        self.options.whitespace = true;
        self
    }

    /// Hides the lines that mark each indent.
    pub fn hide_indent_guides(mut self) -> Self {
        self.options.guides = false;
        self
    }

    /// Whether gutter rows draw on the theme's sunken strip; off by default.
    pub fn gutter_strip(mut self, show: bool) -> Self {
        self.options.gutter_strip = show;
        self
    }

    /// Whether the gutter drops empty optional slots instead of keeping their columns; off by default.
    pub fn adaptive_gutter(mut self, adaptive: bool) -> Self {
        self.options.adaptive_gutter = adaptive;
        self
    }

    /// Thin lines at these columns.
    pub fn rulers(mut self, columns: impl IntoIterator<Item = usize>) -> Self {
        self.options.rulers = columns.into_iter().collect();
        self
    }

    /// Brackets colored by how deep they sit.
    pub fn rainbow_brackets(mut self) -> Self {
        self.options.rainbow = true;
        self
    }

    /// A small map of the whole file at the right.
    pub fn minimap(mut self) -> Self {
        self.options.minimap = true;
        self
    }

    /// The lines that open the blocks around the top line stay pinned above it.
    pub fn sticky_scroll(mut self) -> Self {
        self.options.sticky = true;
        self
    }

    /// Takes no typing.
    pub fn read_only(mut self) -> Self {
        self.options.read_only = true;
        self
    }

    /// Whether a read-only editor shows the read-only banner and its unlock button; shown by default.
    pub fn read_only_notice(mut self, shown: bool) -> Self {
        self.options.read_only_notice = shown;
        self
    }

    /// Column width of a tab stop (`1..=256`; panics at 0, logs an error and keeps the previous size above 256): controls literal tab expansion, spaces inserted by Tab, and indent-guide spacing.
    pub fn tab_size(mut self, size: usize) -> Self {
        assert!(size > 0, "a tab spans at least one column");
        if size > 256 {
            crate::error!(
                "code editor: a tab of {} columns is wider than 256; it stays {}",
                size,
                self.options.tab
            );
            return self;
        }
        self.options.tab = size;
        self
    }

    /// The code family; otherwise the theme's monospace family.
    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.options.font_family = Some(family.into());
        self
    }

    /// The code size in pixels; otherwise the theme's small text size times `scale`.
    pub fn font_size(mut self, size: f32) -> Self {
        self.options.font_size = positive(size, "font size");
        self
    }

    /// The base code weight, retaining syntax highlights.
    pub fn font_weight(mut self, weight: FontWeight) -> Self {
        self.options.font_weight = Some(weight);
        self
    }

    /// Row height as a multiple of the text size; otherwise the theme's leading.
    pub fn line_height(mut self, multiplier: f32) -> Self {
        self.options.line_height = positive(multiplier, "line height");
        self
    }

    /// The font the rows are actually laid out and painted with, including the inherited style,
    /// features and fallbacks the window carries.
    pub(crate) fn drawn_font(&self, window: &Window, cx: &App) -> gpui::Font {
        let mut font = window.text_style().font();
        font.family = self
            .options
            .font_family
            .clone()
            .unwrap_or_else(|| cx.theme().mono_family.clone());
        if let Some(weight) = self.options.font_weight {
            font.weight = weight;
        }
        font
    }

    /// The whole text.
    pub fn text(&self) -> &str {
        self.buffer.text()
    }

    /// Every selection, the primary last.
    pub fn selections(&self) -> &[Selection] {
        &self.selections
    }

    /// The last cursor placed, which scrolling follows.
    pub fn primary(&self) -> Selection {
        *self.selections.last().expect("an editor keeps a cursor")
    }

    /// Line and column of the primary cursor, both from one.
    pub fn position(&self) -> (usize, usize) {
        let (line, column) = self.buffer.point(self.primary().head);
        (line + 1, column + 1)
    }

    /// The language name it holds, `Plain text` unless set.
    pub fn language_name(&self) -> &SharedString {
        &self.options.language
    }

    /// The line the inline chat sits under, while it is open.
    pub fn chat_line(&self) -> Option<usize> {
        self.marks.chat
    }

    /// Whether it takes no typing.
    pub fn is_read_only(&self) -> bool {
        self.options.read_only
    }

    /// Replaces the text, as one undo step, one caret at the start.
    pub fn set_text(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        let before = self.snapshot();
        self.buffer = Buffer::new(text);
        self.selections = vec![Selection::caret(0)];
        self.folded.clear();
        (self.marked, self.composing) = (None, None);
        self.pending_reveal.set(None);
        anchors::clear(&mut self.marks);
        self.extent = None;
        self.reveal_x = true;
        self.commit(before, false, cx);
    }

    /// How the cursor draws.
    pub fn set_cursor_shape(&mut self, shape: CursorShape, cx: &mut Context<Self>) {
        self.options.cursor = shape;
        cx.notify();
    }

    /// How the gutter numbers lines.
    pub fn set_line_numbers(&mut self, numbers: LineNumbers, cx: &mut Context<Self>) {
        self.options.numbers = numbers;
        cx.notify();
    }

    /// Replaces the column drawn beside the rows, or removes it.
    pub fn set_gutter_column(
        &mut self,
        column: Option<Box<dyn GutterColumn>>,
        cx: &mut Context<Self>,
    ) {
        self.column = column;
        cx.notify();
    }

    /// Whether it takes no typing.
    pub fn set_read_only(&mut self, read_only: bool, cx: &mut Context<Self>) {
        crate::info!("code editor: read only {}", read_only);
        self.options.read_only = read_only;
        cx.notify();
    }

    /// Problems to squiggle; one that does not fit the text is logged and dropped.
    pub fn set_diagnostics(&mut self, mut diagnostics: Vec<Diagnostic>, cx: &mut Context<Self>) {
        let text = self.buffer.text();
        diagnostics
            .retain(|diagnostic| kept(anchors::fits(text, &diagnostic.range), "a diagnostic"));
        if self.marks.diagnostics == diagnostics {
            return;
        }
        self.marks.diagnostics = diagnostics;
        cx.notify();
    }

    /// Washes behind spans of text; one that does not fit is logged and dropped.
    pub fn set_backgrounds(
        &mut self,
        mut ranges: Vec<(Range<usize>, gpui::Hsla)>,
        cx: &mut Context<Self>,
    ) {
        let text = self.buffer.text();
        ranges.retain(|(range, _)| kept(anchors::fits(text, range), "a background"));
        if self.marks.backgrounds == ranges {
            return;
        }
        self.marks.backgrounds = ranges;
        cx.notify();
    }

    /// Bars in the gutter beside the lines of these spans, where git marks none; the first on a line wins. They move with edits; one that does not fit is logged and dropped.
    pub fn set_gutter_bars(
        &mut self,
        mut bars: Vec<(Range<usize>, gpui::Hsla)>,
        cx: &mut Context<Self>,
    ) {
        let text = self.buffer.text();
        bars.retain(|(range, _)| kept(anchors::fits(text, range), "a gutter bar"));
        if self.marks.bars == bars {
            return;
        }
        self.marks.bars = bars;
        cx.notify();
    }

    /// Notes set into the code; one that does not fit is logged and dropped.
    pub fn set_inlay_hints(&mut self, mut hints: Vec<InlayHint>, cx: &mut Context<Self>) {
        let text = self.buffer.text();
        hints.retain(|hint| kept(text.is_char_boundary(hint.offset), "an inlay hint"));
        hints.sort_by_key(|hint| hint.offset);
        if self.marks.hints == hints {
            return;
        }
        self.marks.hints = hints;
        self.extent = None;
        cx.notify();
    }

    /// Rows of actions over lines.
    pub fn set_code_lenses(&mut self, lenses: Vec<CodeLens>, cx: &mut Context<Self>) {
        self.marks.lenses = lenses;
        cx.notify();
    }

    /// Suggested text at an offset, in grey until Tab takes it.
    pub fn set_ghost_text(&mut self, ghost: Option<GhostText>, cx: &mut Context<Self>) {
        let text = self.buffer.text();
        let ghost = ghost.filter(|ghost| kept(text.is_char_boundary(ghost.offset), "ghost text"));
        if self.marks.ghost == ghost {
            return;
        }
        self.marks.ghost = ghost;
        self.extent = None;
        cx.notify();
    }

    /// Changes against the saved text.
    pub fn set_diff(&mut self, hunks: Vec<DiffHunk>, cx: &mut Context<Self>) {
        if self.marks.hunks == hunks {
            return;
        }
        self.marks.hunks = hunks;
        self.extent = None;
        cx.notify();
    }

    /// Version control marks by line.
    pub fn set_git_marks(&mut self, marks: Vec<(usize, GitMark)>, cx: &mut Context<Self>) {
        self.marks.git = marks;
        cx.notify();
    }

    /// Sets a breakpoint on `line`, or takes it away.
    pub fn toggle_breakpoint(&mut self, line: usize, cx: &mut Context<Self>) {
        if !self.marks.breakpoints.remove(&line) {
            self.marks.breakpoints.insert(line);
        }
        crate::info!("code editor: {} breakpoints", self.marks.breakpoints.len());
        cx.notify();
    }

    /// The lines holding a breakpoint.
    pub fn breakpoints(&self) -> &BTreeSet<usize> {
        &self.marks.breakpoints
    }

    /// Opens the inline chat below a line, or closes it.
    pub fn set_chat(&mut self, line: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        self.marks.chat = line;
        if line.is_some() {
            let focus = self.chat_field.read(cx).focus().clone();
            window.focus(&focus, cx);
        } else {
            window.focus(&self.focus, cx);
            cx.emit(EditorEvent::ChatClosed);
        }
        cx.notify();
    }

    pub(crate) fn set_selections(&mut self, selections: Vec<Selection>, cx: &mut Context<Self>) {
        self.selections = merged(selections);
        self.unfold_cursors();
        self.restart_blink(cx);
    }

    pub(crate) fn snapshot(&self) -> Snapshot {
        Snapshot {
            text: self.buffer.text().to_string(),
            selections: self.selections.clone(),
        }
    }

    pub(crate) fn restore(&mut self, snapshot: Snapshot, cx: &mut Context<Self>) {
        self.buffer = Buffer::new(snapshot.text);
        self.selections = snapshot.selections;
        self.marked = None;
        self.composing = None;
        self.pending_reveal.set(None);
        anchors::clear(&mut self.marks);
        self.extent = None;
        self.reveal_x = true;
        cx.emit(EditorEvent::Changed);
        self.restart_blink(cx);
    }

    /// Makes `before` one undo step when the text moved on from it.
    pub(crate) fn commit(&mut self, before: Snapshot, typing: bool, cx: &mut Context<Self>) {
        if before.text != self.buffer.text() {
            if self.composing.is_none() {
                self.history.record(before, typing);
                self.cap_history();
            }
            if self.marks.ghost.take().is_some() {
                self.extent = None;
            }
            self.folded.retain(|line| *line < self.buffer.lines());
            cx.emit(EditorEvent::Changed);
        }
        self.restart_blink(cx);
    }

    /// Shows the cursors now and restarts their blink; still under reduced motion.
    pub(crate) fn restart_blink(&mut self, cx: &mut Context<Self>) {
        self.caret_on = self.options.show_caret;
        self.blink_epoch += 1;
        let epoch = self.blink_epoch;
        let still = cx.theme().reduced_motion;
        self._blink = (self.options.show_caret && !still && self.focused).then(|| {
            cx.spawn(async move |editor, cx| {
                loop {
                    cx.background_executor().timer(BLINK).await;
                    let alive = editor.update(cx, |editor, cx| {
                        if editor.blink_epoch == epoch {
                            editor.caret_on = !editor.caret_on;
                            cx.notify();
                        }
                    });
                    if alive.is_err() {
                        return;
                    }
                }
            })
        });
        cx.notify();
    }

    pub(crate) fn editable(&self) -> bool {
        !self.options.read_only
    }

    /// Its text by lines.
    pub fn buffer(&self) -> &Buffer {
        &self.buffer
    }

    /// Where the code sat when last painted.
    pub fn metrics(&self) -> Metrics {
        self.metrics
    }

    /// How the gutter numbers lines.
    pub fn numbers(&self) -> LineNumbers {
        self.options.numbers
    }

    /// Whether an edit is left to undo.
    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    /// Whether an undone edit is left to redo.
    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }
}

/// A size or multiplier a host gave, if it is above zero and its square finite; otherwise an error names it.
pub(crate) fn positive(value: f32, what: &'static str) -> Option<f32> {
    // A finite square keeps any size times any leading finite.
    if value > 0.0 && (value * value).is_finite() {
        return Some(value);
    }
    crate::error!(
        "code editor: {} {} is not above zero or is too large; the default stays",
        what,
        value
    );
    None
}
