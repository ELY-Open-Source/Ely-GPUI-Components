//! Where drawn columns fall, as gpui lays them out.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet, hash_map::DefaultHasher},
    hash::{BuildHasherDefault, Hash, Hasher},
    sync::Arc,
};

use gpui::{
    Bounds, Context, Font, FontStyle, FontWeight, HighlightStyle, Hsla, LineLayout, Pixels,
    SharedString, TextRun, Window, font,
};

use super::{
    layout::{Row, Shown},
    state::CodeEditor,
};
use crate::theme::ActiveTheme;

/// A laid-out line: wide characters keep their own width.
pub(crate) struct Measured {
    text: SharedString,
    layout: Arc<LineLayout>,
    advance: Pixels,
}

impl Measured {
    /// `shown` in the code font `family` at `size`.
    pub(crate) fn new(
        shown: &Shown,
        family: SharedString,
        size: Pixels,
        weight: FontWeight,
        advance: Pixels,
        window: &Window,
    ) -> Self {
        let mut base = font(family);
        base.weight = weight;
        let run = |len: usize, style: Option<&gpui::HighlightStyle>| {
            let mut font = base.clone();
            if let Some(style) = style {
                font.weight = style.font_weight.unwrap_or(font.weight);
                font.style = style.font_style.unwrap_or(font.style);
            }
            TextRun {
                len,
                font,
                color: Hsla::default(),
                background_color: None,
                underline: None,
                strikethrough: None,
            }
        };
        let (text, mut runs, mut at) = (shown.text.clone(), Vec::new(), 0);
        for (range, style) in shown.styles.iter().filter(|(range, _)| !range.is_empty()) {
            if range.start > at {
                runs.push(run(range.start - at, None));
            }
            runs.push(run(range.len(), Some(style)));
            at = range.end;
        }
        if at < text.len() {
            runs.push(run(text.len() - at, None));
        }
        let layout = window.text_system().layout_line(&text, size, &runs, None);
        Self {
            text,
            layout,
            advance,
        }
    }

    /// Where `column` starts; past the end in whole advances.
    pub(crate) fn x(&self, column: usize) -> Pixels {
        match self.text.char_indices().nth(column) {
            Some((at, _)) => self.layout.x_for_index(at),
            None => {
                let past = column - self.text.chars().count();
                self.layout.width + self.advance * past as f32
            }
        }
    }

    /// The same unwrapped width the text renderer uses.
    pub(crate) fn width(&self) -> Pixels {
        self.layout.width
    }

    /// The column starting nearest `x`, line end included.
    pub(crate) fn column(&self, x: Pixels) -> usize {
        let starts = self.layout.runs.iter().flat_map(|run| {
            run.glyphs
                .iter()
                .map(|glyph| (glyph.index, glyph.position.x))
        });
        let off = |edge: Pixels| f32::from((edge - x).abs());
        let at = starts
            .chain([(self.text.len(), self.layout.width)])
            .min_by(|a, b| off(a.1).total_cmp(&off(b.1)))
            .map(|(at, _)| at.min(self.text.len()))
            .expect("the line end is always a stop");
        self.text[..at].chars().count()
    }
}

/// The unwrapped extent survives scrolling and caret blinks, but not text or font changes.
pub(crate) struct Extent {
    stamp: u64,
    font: Font,
    size: Pixels,
    advance: Pixels,
    tab: usize,
    matched: Option<(usize, usize)>,
    folded: BTreeSet<usize>,
    widths: Widths,
    /// Each drawn ghost row's width.
    ghosts: BTreeMap<usize, Pixels>,
    /// A header a ghost splits, pinned whole.
    split: Option<Pixels>,
    width: Pixels,
}

/// Line ids are fresh counters; one multiply spreads them over the table.
#[derive(Default)]
struct IdHasher(u64);

impl Hasher for IdHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.write_u64((self.0 << 8) | u64::from(*byte));
        }
    }

    fn write_u64(&mut self, id: u64) {
        self.0 = id.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
}

type Widths = HashMap<u64, LineWidth, BuildHasherDefault<IdHasher>>;

/// One line's shaped width and the width-affecting state it came from.
struct LineWidth {
    matched: Option<(usize, usize)>,
    notes: u64,
    width: Pixels,
}

impl CodeEditor {
    /// Reuses shaping until a source, decoration, or font metric changes.
    pub(crate) fn measure_extent(&mut self, window: &Window, cx: &Context<Self>) {
        if self.frame.wrap {
            return;
        }
        let font = self.code_font(cx);
        let (size, advance, tab) = (self.metrics.size, self.metrics.advance, self.options.tab);
        // A kept line id keeps its width; a host's highlighter that changed shows in `check_line`.
        if self.extent.as_ref().is_some_and(|extent| {
            extent.stamp == self.buffer.stamp()
                && extent.font == font
                && extent.size == size
                && extent.advance == advance
                && extent.tab == tab
                && extent.matched == self.frame.matched
                && extent.folded == self.folded
        }) {
            return;
        }
        let mut widths = match self.extent.take() {
            Some(extent)
                if extent.font == font
                    && extent.size == size
                    && extent.advance == advance
                    && extent.tab == tab =>
            {
                extent.widths
            }
            _ => Widths::default(),
        };
        let ghost_line = (self.marks.ghost.as_ref()).map(|ghost| self.buffer.line_of(ghost.offset));
        let (mut width, mut ghosts) = (Pixels::ZERO, BTreeMap::new());
        for row in &self.frame.rows {
            let shown = match *row {
                Row::Line(line) => {
                    let id = self.buffer.line_id(line);
                    let range = self.row_range(line);
                    let matched = self
                        .frame
                        .matched
                        .filter(|(open, close)| range.contains(open) || range.contains(close));
                    let notes = self.notes_fingerprint(&range, ghost_line == Some(line));
                    let line_width = match widths.get(&id) {
                        Some(line_width)
                            if line_width.matched == matched && line_width.notes == notes =>
                        {
                            line_width.width
                        }
                        _ => {
                            let (_, measured) = self.measured(line, window, cx);
                            let line_width = measured.width();
                            widths.insert(
                                id,
                                LineWidth {
                                    matched,
                                    notes,
                                    width: line_width,
                                },
                            );
                            line_width
                        }
                    };
                    width = width.max(line_width);
                    continue;
                }
                Row::Removed(hunk, at) => {
                    Shown::new(&self.marks.hunks[hunk].removed[at], Vec::new(), Vec::new())
                        .with_tabs(self.options.tab)
                }
                Row::Ghost(at) => self.ghost_shown(at, cx),
                _ => continue,
            };
            let drawn = self.shown_width(&shown, window, cx);
            if let Row::Ghost(at) = *row {
                ghosts.insert(at, drawn);
            }
            width = width.max(drawn);
        }
        let split = (self.split_header())
            .map(|line| self.shown_width(&self.pinned_shown(line, cx), window, cx));
        width = width.max(split.unwrap_or_default());
        // Lines gone or folded keep their widths until the cache outgrows the rows twice over.
        if widths.len() > self.frame.rows.len() * 2 + 64 {
            let shown: HashSet<u64, BuildHasherDefault<IdHasher>> = (self.frame.rows.iter())
                .filter_map(|row| match *row {
                    Row::Line(line) => Some(self.buffer.line_id(line)),
                    _ => None,
                })
                .collect();
            widths.retain(|id, _| shown.contains(id));
        }
        self.extent = Some(Extent {
            stamp: self.buffer.stamp(),
            font,
            size,
            advance,
            tab,
            matched: self.frame.matched,
            folded: self.folded.clone(),
            widths,
            ghosts,
            split,
            width,
        });
    }

    /// A row's own width in the code font.
    fn shown_width(&self, shown: &Shown, window: &Window, cx: &Context<Self>) -> Pixels {
        let font = self.code_font(cx);
        let (size, advance) = (self.metrics.size, self.metrics.advance);
        Measured::new(shown, font.family, size, font.weight, advance, window).width()
    }

    /// The extent a host's highlighter can leave stale: unwrapped, and colored by one.
    fn host_extent(&self) -> Option<&Extent> {
        (self.extent.as_ref()).filter(|_| !self.frame.wrap && self.options.highlighter.is_some())
    }

    /// Measures again when a line draws at another width: the host's highlighter changed its weights or slants.
    pub(crate) fn check_line(&self, line: usize, drawn: Pixels, cx: &mut Context<Self>) {
        let measured = self
            .host_extent()
            .and_then(|extent| extent.widths.get(&self.buffer.line_id(line)));
        if measured.is_some_and(|measured| measured.width != drawn) {
            self.remeasure(cx);
        }
    }

    /// `check_line` for a ghost row, whose last holds source text.
    pub(crate) fn check_ghost(
        &self,
        at: usize,
        shown: &Shown,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let Some(measured) = self.host_extent().and_then(|extent| extent.ghosts.get(&at)) else {
            return;
        };
        if *measured != self.shown_width(shown, window, cx) {
            self.remeasure(cx);
        }
    }

    /// `check_line` for headers pinned above the list, which draws no row of theirs.
    pub(crate) fn check_headers(&self, lines: &[usize], window: &Window, cx: &mut Context<Self>) {
        let Some(whole) = self.host_extent().map(|extent| extent.split) else {
            return;
        };
        let split = self.split_header();
        for &line in lines {
            if split == Some(line) {
                if whole != Some(self.shown_width(&self.pinned_shown(line, cx), window, cx)) {
                    self.remeasure(cx);
                }
                continue;
            }
            let drawn = self.measured(line, window, cx).1.width();
            self.check_line(line, drawn, cx);
        }
    }

    /// A header as it draws pinned: its whole source line, without notes.
    pub(crate) fn pinned_shown(&self, line: usize, cx: &Context<Self>) -> Shown {
        let text = self.buffer.line(line);
        Shown::new(text, Vec::new(), self.line_colors(text, cx)).with_tabs(self.options.tab)
    }

    /// The header a multi-line ghost splits over rows, where headers pin: no one row holds its whole line.
    fn split_header(&self) -> Option<usize> {
        let ghost = self.marks.ghost.as_ref().filter(|_| self.options.sticky)?;
        let line = self.buffer.line_of(ghost.offset);
        let split = self.row_range(line) != self.buffer.line_range(line);
        let heads = self.frame.folds.iter().any(|(header, _)| *header == line);
        (split && heads).then_some(line)
    }

    /// Drops every width once this draw ends, and draws again.
    fn remeasure(&self, cx: &mut Context<Self>) {
        let editor = cx.entity();
        cx.defer(move |cx| {
            editor.update(cx, |editor, cx| {
                editor.extent = None;
                cx.notify();
            });
        });
    }

    /// The inlays and ghost a row shows, as `notes` picks them; an edit can move them onto a line it kept.
    fn notes_fingerprint(&self, range: &std::ops::Range<usize>, ghost: bool) -> u64 {
        let hints = &self.marks.hints;
        let first = hints.partition_point(|hint| hint.offset < range.start);
        let last = hints.partition_point(|hint| hint.offset <= range.end);
        if first == last && !ghost {
            return 0;
        }
        let mut hasher = DefaultHasher::new();
        for hint in &hints[first..last] {
            (hint.offset - range.start).hash(&mut hasher);
            hint.text.hash(&mut hasher);
        }
        if let Some(ghost) = self.marks.ghost.as_ref().filter(|_| ghost) {
            (ghost.offset - range.start).hash(&mut hasher);
            ghost.text.split('\n').next().hash(&mut hasher);
        }
        hasher.finish()
    }

    /// Gutter, leading space, the widest row, and room for an end-of-line caret.
    pub(crate) fn content_width(&self) -> Pixels {
        let width = self
            .extent
            .as_ref()
            .map_or(Pixels::ZERO, |extent| extent.width);
        self.metrics.advance * self.gutter_columns() as f32
            + self.column_total()
            + self.gutter_inset()
            + width
            + self.metrics.advance * 4.0
    }

    /// A ghost continuation, including source text after its last line.
    pub(crate) fn ghost_shown(&self, at: usize, cx: &Context<Self>) -> Shown {
        let ghost = self
            .marks
            .ghost
            .as_ref()
            .expect("a ghost row has its ghost");
        let mut lines = ghost.text.split('\n').skip(at);
        let mut text = lines.next().unwrap_or_default().to_string();
        let colors = &cx.theme().colors;
        let mut styles = vec![(
            0..text.len(),
            HighlightStyle {
                color: Some(colors.fg_subtle),
                font_style: Some(FontStyle::Italic),
                ..HighlightStyle::default()
            },
        )];
        if lines.next().is_none() {
            let line = self.buffer.line_of(ghost.offset);
            let rest = &self.buffer.text()[ghost.offset..self.buffer.line_range(line).end];
            let start = text.len();
            styles.extend(
                self.line_colors(rest, cx)
                    .into_iter()
                    .map(|(range, style)| (range.start + start..range.end + start, style)),
            );
            text.push_str(rest);
        }
        Shown::new(&text, Vec::new(), styles).with_tabs(self.options.tab)
    }

    /// How far unwrapped rows scroll sideways in a view `view` wide.
    pub(crate) fn sideways_range(&self, view: Pixels, window: &Window) -> Pixels {
        // Taffy snaps the measured row width before GPUI rounds its scroll range.
        let width = window.pixel_snap(self.content_width());
        (((width - view).max(Pixels::ZERO) * 100.0).round() / 100.0).max(Pixels::ZERO)
    }

    /// Runs before the list prepaints, so fixed row clips use its final X offset; reports whether X moved.
    pub(crate) fn prepare_scroll(
        &mut self,
        bounds: Bounds<Pixels>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let handle = self.scroll_handle();
        let mut offset = handle.offset();
        let advance = self.metrics.advance;
        let wrap = self.frame.wrap;
        let max: Pixels = match wrap {
            true => Pixels::ZERO,
            false => self.sideways_range(bounds.size.width, window),
        };
        offset.x = offset.x.clamp(-max, Pixels::ZERO);
        if !wrap && self.reveal_x && bounds.size.width > Pixels::ZERO && advance > Pixels::ZERO {
            let (line, column) = self.buffer.point(self.primary().head);
            let (shown, measured) = self.measured(line, window, cx);
            let inset = self.gutter_inset();
            let column = shown.column(self.row_text(line), column.min(self.row_text(line).len()));
            let left = inset + measured.x(column);
            let right = inset + measured.x(column + 1);
            let viewport =
                bounds.size.width - advance * self.gutter_columns() as f32 - self.column_total();
            let margin = advance * 3.0;
            if right + offset.x > viewport - margin {
                offset.x = viewport - margin - right;
            }
            if left + offset.x < inset {
                offset.x = inset - left;
            }
            offset.x = offset.x.clamp(-max, Pixels::ZERO);
            self.reveal_x = false;
        } else if wrap {
            self.reveal_x = false;
        }
        let changed = handle.offset() != offset;
        if changed {
            handle.set_offset(offset);
            // Sticky headers were built during render, before these layout bounds existed.
            cx.notify();
        }
        self.metrics.left = bounds.origin.x
            + advance * self.gutter_columns() as f32
            + self.column_total()
            + self.gutter_inset()
            + offset.x;
        changed
    }

    /// The current code origin, even between an offset change and the next paint.
    pub(crate) fn text_left(&self) -> Pixels {
        match self.frame.wrap {
            true => self.metrics.left,
            false => {
                let handle = self.scroll_handle();
                handle.bounds().origin.x
                    + self.metrics.advance * self.gutter_columns() as f32
                    + self.column_total()
                    + self.gutter_inset()
                    + handle.offset().x
            }
        }
    }
}

/// A place a row may start: a glyph's shown column and x, and whether whitespace ends there.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stop {
    pub column: usize,
    pub x: Pixels,
    pub after_space: bool,
}

impl Measured {
    /// The shown columns further rows start at, each row at most `width` wide.
    pub(crate) fn wraps(&self, width: Pixels) -> Vec<usize> {
        breaks(&self.stops(), width)
    }

    /// Each glyph's start as laid out, then the line's end.
    fn stops(&self) -> Vec<Stop> {
        let glyphs = self.layout.runs.iter().flat_map(|run| {
            run.glyphs
                .iter()
                .map(|glyph| (glyph.index, glyph.position.x))
        });
        let (mut chars, mut column, mut before) = (self.text.char_indices().peekable(), 0, ' ');
        let mut stops: Vec<Stop> = Vec::new();
        for (index, x) in glyphs.chain([(self.text.len(), self.layout.width)]) {
            while let Some((_, ch)) = chars.next_if(|(at, _)| *at < index) {
                (column, before) = (column + 1, ch);
            }
            if stops.last().is_none_or(|last| last.column < column) {
                let after_space = column > 0 && before.is_whitespace();
                stops.push(Stop {
                    column,
                    x,
                    after_space,
                });
            }
        }
        stops
    }
}

/// Where further rows start over `stops`: after the row's last whitespace, else at the last glyph that fits; whitespace may hang past `width`.
pub(crate) fn breaks(stops: &[Stop], width: Pixels) -> Vec<usize> {
    let (mut starts, mut start, mut space) = (Vec::new(), 0, None);
    for at in 1..stops.len() {
        while !stops[at].after_space && stops[at].x - stops[start].x > width && at > start + 1 {
            let end = space.filter(|space| *space > start).unwrap_or(at - 1);
            starts.push(stops[end].column);
            (start, space) = (end, None);
        }
        if stops[at].after_space {
            space = Some(at);
        }
    }
    starts
}
