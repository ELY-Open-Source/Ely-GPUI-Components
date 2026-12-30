use std::ops::Range;

use gpui::{
    App, Bounds, ClipboardItem, Context, EntityInputHandler, Font, FontStyle, HighlightStyle,
    Pixels, Point, UTF16Selection, Window, point,
};

use super::{
    cursor::Selection,
    layout::Shown,
    measure::Measured,
    moves::{piece_in, row_in},
    state::CodeEditor,
};
use crate::{
    forms::{from_utf16, to_utf16},
    theme::ActiveTheme,
};

impl CodeEditor {
    /// Notes set into a line: inlay hints, and the ghost text's first line.
    pub(crate) fn notes(&self, line: usize, cx: &App) -> Vec<(usize, String, HighlightStyle)> {
        let colors = &cx.theme().colors;
        let range = self.row_range(line);
        let hint = HighlightStyle {
            color: Some(colors.fg_subtle),
            background_color: Some(colors.hover),
            ..HighlightStyle::default()
        };
        let mut notes: Vec<(usize, String, HighlightStyle)> = self
            .marks
            .hints
            .iter()
            .filter(|hint| range.contains(&hint.offset) || hint.offset == range.end)
            .map(|note| (note.offset - range.start, note.text.to_string(), hint))
            .collect();
        if let Some(ghost) = &self.marks.ghost
            && self.buffer.line_of(ghost.offset) == line
        {
            let first = ghost.text.split('\n').next().unwrap_or_default();
            let style = HighlightStyle {
                color: Some(colors.fg_subtle),
                font_style: Some(FontStyle::Italic),
                ..HighlightStyle::default()
            };
            notes.push((ghost.offset - range.start, first.to_string(), style));
        }
        notes
    }

    /// A line's bytes as its row shows them: a multi-line ghost cuts the rest to follow its last line.
    pub(crate) fn row_range(&self, line: usize) -> Range<usize> {
        let range = self.buffer.line_range(line);
        match &self.marks.ghost {
            Some(ghost) if ghost.text.contains('\n') && range.contains(&ghost.offset) => {
                range.start..ghost.offset
            }
            _ => range,
        }
    }

    pub(crate) fn row_text(&self, line: usize) -> &str {
        &self.buffer.text()[self.row_range(line)]
    }

    /// Ends a composition: all of it, from its first mark, is one undo step.
    fn end_composition(&mut self) {
        if let Some(start) = self.composing.take()
            && start.text != self.buffer.text()
        {
            self.history.record(start, false);
            self.cap_history();
        }
    }

    /// The offset under a window point, when a row of code is there.
    pub(crate) fn offset_at(
        &self,
        position: Point<Pixels>,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<usize> {
        let metrics = self.metrics;
        if metrics.line <= Pixels::ZERO || metrics.advance <= Pixels::ZERO {
            return None;
        }
        let scrolled = -self.scroll.0.borrow().base_handle.offset().y;
        let row = ((position.y - metrics.top + scrolled) / metrics.line).floor();
        let (line, start, end) = self.piece(row.max(0.0) as usize)?;
        self.offset_in(line, (start, end), position.x, window, cx)
    }

    /// The offset nearest window x on the row of `line` from shown column `piece.0`, to before `piece.1` when it wraps on; none for a line the text has since lost.
    pub(crate) fn offset_in(
        &self,
        line: usize,
        piece: (usize, Option<usize>),
        x: Pixels,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<usize> {
        if line >= self.buffer.lines() {
            return None;
        }
        let (shown, measured) = self.measured(line, window, cx);
        let (start, end) = piece;
        let last = end.map_or(usize::MAX, |end| end - 1);
        let column = measured
            .column(x - self.text_left() + measured.x(start))
            .max(start)
            .min(last);
        let text = self.row_text(line);
        // A press on a row that notes fill lands where its note sits.
        let column =
            (shown.caret(text, (start, last), column)).unwrap_or_else(|| shown.back(text, column));
        Some(self.buffer.offset(line, column))
    }

    /// A line as drawn and laid out at `size`, `font` and `advance`.
    fn measured_at(
        &self,
        line: usize,
        size: Pixels,
        font: &Font,
        advance: Pixels,
        window: &Window,
        cx: &Context<Self>,
    ) -> (Shown, Measured) {
        let text = self.row_text(line);
        let shown = Shown::new(text, self.notes(line, cx), self.styles(line, cx))
            .with_tabs(self.options.tab);
        let measured = Measured::new(
            &shown,
            font.family.clone(),
            size,
            font.weight,
            advance,
            window,
        );
        (shown, measured)
    }

    /// A line as drawn and laid out.
    pub(crate) fn measured(
        &self,
        line: usize,
        window: &Window,
        cx: &Context<Self>,
    ) -> (Shown, Measured) {
        let font = self.drawn_font(window, cx);
        self.measured_at(
            line,
            self.metrics.size,
            &font,
            self.metrics.advance,
            window,
            cx,
        )
    }

    fn utf16_range(&self, range: &Range<usize>) -> Range<usize> {
        let text = self.buffer.text();
        to_utf16(text, range.start)..to_utf16(text, range.end)
    }

    /// The bytes an input method names; none, logged, where they split a character outside its own composition.
    fn input_range(&self, range_utf16: &Range<usize>) -> Option<Range<usize>> {
        let range = self.byte_range(range_utf16);
        let composed = (self.marked.as_ref())
            .is_some_and(|marked| marked.start <= range.start && range.end <= marked.end);
        if composed || self.whole(&range) {
            return Some(range);
        }
        crate::error!(
            "code editor: input over {:?} splits a character; none made",
            range
        );
        None
    }

    #[doc(hidden)]
    pub fn byte_range(&self, range: &Range<usize>) -> Range<usize> {
        let text = self.buffer.text();
        from_utf16(text, range.start)..from_utf16(text, range.end)
    }
}

impl EntityInputHandler for CodeEditor {
    fn paste(&mut self, item: ClipboardItem, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = item.text() {
            self.paste(&text, cx);
        }
    }

    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.byte_range(&range_utf16);
        actual_range.replace(self.utf16_range(&range));
        Some(self.buffer.text()[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let primary = self.primary();
        Some(UTF16Selection {
            range: self.utf16_range(&primary.range()),
            reversed: primary.head < primary.anchor,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked.as_ref().map(|range| self.utf16_range(range))
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.marked = None;
        self.end_composition();
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = match range_utf16 {
            Some(named) => match self.input_range(&named) {
                None => return,
                range => range,
            },
            None => self.marked.clone(),
        };
        match range {
            Some(range) => {
                self.marked = None;
                self.apply(vec![(range, text.to_string())], true, cx);
            }
            None => self.type_text(text, cx),
        }
        self.end_composition();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        text: &str,
        selected_utf16: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.editable() {
            return;
        }
        let range = match range_utf16 {
            Some(named) => match self.input_range(&named) {
                None => return,
                Some(range) => range,
            },
            None => (self.marked.clone()).unwrap_or(self.primary().range()),
        };
        if self.composing.is_none() {
            self.composing = Some(self.snapshot());
        }
        self.apply(vec![(range.clone(), text.to_string())], true, cx);
        self.marked = (!text.is_empty()).then(|| range.start..range.start + text.len());
        if self.marked.is_none() {
            self.end_composition();
        }
        let caret = match selected_utf16 {
            Some(inner) => range.start + from_utf16(text, inner.end),
            None => range.start + text.len(),
        };
        self.set_selections(vec![Selection::caret(self.buffer.rest(caret))], cx);
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        _: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let range = self.byte_range(&range_utf16);
        let line = self.buffer.line_of(range.start);
        let layout = self.row_layout(window, cx);
        let rows = self.current_rows_with(&layout, window, cx);
        let (shown, measured) =
            self.measured_at(line, layout.size, &layout.font, layout.advance, window, cx);
        let text = self.row_text(line);
        let at = self.buffer.point(range.start).1.min(text.len());
        // A caret sits before a note set in at it; a character draws after it and ends where the next caret sits.
        let (column, next) = match range.is_empty() {
            true => (shown.column(text, at), shown.column(text, at + 1)),
            false => (shown.glyph(text, at), shown.column(text, at + 1)),
        };
        let row = row_in(&rows, line, column)?;
        let (_, start, _) = piece_in(&rows, row)?;
        let metrics = self.metrics;
        let scrolled = -self.scroll.0.borrow().base_handle.offset().y;
        // The gutter as the next frame draws it: the last one's may have been another size.
        let left = match self.options.wrap {
            true => self.left_edge,
            false => {
                let handle = self.scroll_handle();
                handle.bounds().origin.x + handle.offset().x
            }
        } + self.code_start(layout.advance, layout.column);
        let origin = point(
            left + measured.x(column) - measured.x(start),
            metrics.top + layout.line * row as f32 - scrolled,
        );
        let wide = measured.x(next) - measured.x(column);
        Some(Bounds::new(origin, gpui::size(wide, layout.line)))
    }

    fn character_index_for_point(
        &mut self,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<usize> {
        let offset = self.offset_at(position, window, cx)?;
        Some(to_utf16(self.buffer.text(), offset))
    }
}
