use std::collections::HashMap;

use gpui::{App, Context, Pixels, ScrollStrategy, Window};

use super::{
    cursor::{Motion, Selection, merged, moved},
    layout::{Row, Shown, hidden, rows},
    state::{CodeEditor, PendingReveal},
    syntax::folds,
    view::RowLayout,
};

impl CodeEditor {
    /// Moves every cursor. Up and down step over folded lines.
    pub(crate) fn motion(&mut self, motion: Motion, extend: bool, cx: &mut Context<Self>) {
        let hide = hidden(self.buffer.lines(), &folds(&self.buffer), &self.folded);
        let vertical = matches!(motion, Motion::Up | Motion::Down | Motion::Page(_));
        let edge = matches!(motion, Motion::LineStart | Motion::LineEnd);
        let moved: Vec<Selection> = self
            .selections
            .iter()
            .map(|selection| {
                if self.options.wrap
                    && (vertical || edge)
                    && let Some(next) = self.row_motion(*selection, motion, extend, cx)
                {
                    return next;
                }
                let mut next = moved(&self.buffer, *selection, motion, extend, self.options.tab);
                while vertical && hide[self.buffer.line_of(next.head)] {
                    let again = moved(&self.buffer, next, motion, extend, self.options.tab);
                    if again.head == next.head {
                        break;
                    }
                    next = again;
                }
                next
            })
            .collect();
        let up = matches!(
            motion,
            Motion::Up | Motion::Start | Motion::LineStart | Motion::WordLeft | Motion::Left
        ) || matches!(motion, Motion::Page(lines) if lines < 0);
        self.set_selections(moved, cx);
        self.reveal(!up, cx);
    }

    pub(crate) fn select_all(&mut self, cx: &mut Context<Self>) {
        let all = 0..self.buffer.len();
        self.select([all], cx);
    }

    /// A new cursor a line above or below the primary one, at its column.
    pub(crate) fn add_cursor(&mut self, below: bool, cx: &mut Context<Self>) {
        let primary = self.primary();
        let motion = if below { Motion::Down } else { Motion::Up };
        let next = moved(
            &self.buffer,
            Selection::caret(primary.head),
            motion,
            false,
            self.options.tab,
        );
        if next.head == primary.head {
            return;
        }
        let mut all = self.selections.clone();
        all.push(Selection { goal: None, ..next });
        self.set_selections(all, cx);
        self.reveal(below, cx);
    }

    /// Selects the word at the primary cursor, then each next place its text appears.
    pub(crate) fn select_next(&mut self, cx: &mut Context<Self>) {
        let primary = self.primary();
        if primary.is_empty() {
            let word = self.buffer.word_at(primary.head);
            let mut all = self.selections.clone();
            all.pop();
            all.push(Selection {
                anchor: word.start,
                head: word.end,
                goal: None,
            });
            return self.set_selections(all, cx);
        }
        let needle = self.buffer.text()[primary.range()].to_string();
        let found = (self.whole_match(&needle, primary.range().end))
            .or_else(|| self.whole_match(&needle, 0));
        let Some(start) = found else {
            return;
        };
        let range = start..start + needle.len();
        if self
            .selections
            .iter()
            .any(|selection| selection.range() == range)
        {
            return;
        }
        let mut all = self.selections.clone();
        all.push(Selection {
            anchor: range.start,
            head: range.end,
            goal: None,
        });
        self.set_selections(all, cx);
        self.reveal(true, cx);
    }

    /// Where `needle` next starts from `from` with both ends between graphemes; a match refused may overlap one that is whole.
    fn whole_match(&self, needle: &str, mut from: usize) -> Option<usize> {
        let text = self.buffer.text();
        let step = needle.chars().next()?.len_utf8();
        while let Some(at) = text[from..].find(needle) {
            let start = from + at;
            if self.whole(&(start..start + needle.len())) {
                return Some(start);
            }
            from = start + step;
        }
        None
    }

    /// Escape: one cursor again, where the primary one was, and no ghost text.
    pub(crate) fn single_cursor(&mut self, cx: &mut Context<Self>) {
        let primary = self.primary();
        if self.marks.ghost.take().is_some() {
            self.extent = None;
        }
        self.set_selections(vec![Selection::caret(primary.head)], cx);
    }

    /// Folds the block that opens on a line, or opens it again; cursors inside move to its header.
    pub(crate) fn toggle_fold(&mut self, line: usize, cx: &mut Context<Self>) {
        if !self.folded.remove(&line) {
            let Some((_, end)) = folds(&self.buffer)
                .into_iter()
                .find(|(header, _)| *header == line)
            else {
                return;
            };
            let header_end = self.buffer.line_range(line).end;
            let kept: Vec<Selection> = self
                .selections
                .iter()
                .map(|selection| {
                    if (line + 1..=end).contains(&self.buffer.line_of(selection.head)) {
                        Selection::caret(header_end)
                    } else {
                        *selection
                    }
                })
                .collect();
            self.selections = merged(kept);
            self.folded.insert(line);
        }
        crate::info!("code editor: {} folds", self.folded.len());
        cx.notify();
    }

    /// Opens every fold that hides a cursor.
    pub(crate) fn unfold_cursors(&mut self) {
        if self.folded.is_empty() {
            return;
        }
        let folds = folds(&self.buffer);
        let lines: Vec<usize> = self
            .selections
            .iter()
            .map(|selection| self.buffer.line_of(selection.head))
            .collect();
        self.folded.retain(|header| {
            let end = folds
                .iter()
                .find(|(start, _)| start == header)
                .map(|(_, end)| *end);
            end.is_some_and(|end| !lines.iter().any(|line| (header + 1..=end).contains(line)))
        });
    }

    /// The row the primary cursor draws on, or the fold header above it when a fold hides it.
    pub(crate) fn primary_row(&self, cx: &App) -> usize {
        self.row_of(self.primary().head, cx)
    }

    /// Row `ix`'s line and the shown columns it starts and, when its line wraps on, ends at.
    pub(crate) fn piece(&self, ix: usize) -> Option<(usize, usize, Option<usize>)> {
        piece_in(&self.frame.rows, ix)
    }

    /// Rows for the current text and width, reusing cached wrap starts for unchanged lines.
    #[cfg(test)]
    pub(crate) fn current_rows(&self, window: &Window, cx: &Context<Self>) -> Vec<Row> {
        let layout = self.row_layout(window, cx);
        self.current_rows_with(&layout, window, cx)
    }

    /// Rows for the current text at `layout`, reusing cached wrap starts only while its key holds.
    pub(crate) fn current_rows_with(
        &self,
        layout: &RowLayout,
        window: &Window,
        cx: &Context<Self>,
    ) -> Vec<Row> {
        let hide = hidden(self.buffer.lines(), &folds(&self.buffer), &self.folded);
        let wrap = self.options.wrap && layout.width > Pixels::ZERO;
        let matched = self
            .frame
            .matched
            .filter(|_| self.frame.stamp == self.buffer.stamp());
        let key = (layout.width, layout.size, layout.font.clone());
        let cache = (self.frame.wrap_key == key).then_some(&self.frame.wrapped);
        let pad = self.pad_for(layout.line);
        let mut shown = vec![Row::Room; pad];
        shown.extend(rows(&self.buffer, &hide, &self.marks, |line| {
            if !wrap {
                return Vec::new();
            }
            let range = self.row_range(line);
            let pair =
                matched.filter(|(open, close)| range.contains(open) || range.contains(close));
            self.wrap_starts(line, pair, layout, cache, window, cx).1
        }));
        shown.extend(std::iter::repeat_n(Row::Room, pad));
        shown
    }

    /// The shown column on its line where `offset`'s caret draws, before a note set in at it; with `glyph`, where its character draws, after the note.
    fn shown_column(&self, offset: usize, glyph: bool, cx: &App) -> usize {
        let line = self.buffer.line_of(offset);
        let text = self.row_text(line);
        let shown = Shown::new(text, self.notes(line, cx), Vec::new()).with_tabs(self.options.tab);
        let column = self.buffer.point(offset).1.min(text.len());
        match glyph {
            true => shown.glyph(text, column),
            false => shown.column(text, column),
        }
    }

    /// The offset at shown `column` of row `ix`, kept within the row; a row that wraps ends before its boundary, which the next row draws.
    fn row_offset(&self, ix: usize, column: usize, cx: &App) -> Option<usize> {
        let (line, start, end) = self.piece(ix)?;
        let text = self.row_text(line);
        let shown = Shown::new(text, self.notes(line, cx), Vec::new()).with_tabs(self.options.tab);
        let last = end.map_or(shown.text.chars().count(), |end| end - 1);
        let column = shown.caret(text, (start, last), column.max(start).min(last))?;
        Some(self.buffer.offset(line, column))
    }

    /// The offset nearest `goal` visual columns into row `ix`; none when notes fill the row.
    fn row_offset_near(&self, ix: usize, goal: usize, cx: &App) -> Option<usize> {
        let (line, start, end) = self.piece(ix)?;
        let shown = Shown::new(self.row_text(line), self.notes(line, cx), Vec::new())
            .with_tabs(self.options.tab);
        let last = end.map_or(shown.text.chars().count(), |end| end - 1);
        self.row_offset(ix, shown.nearest(start, last, goal), cx)
    }

    /// Up, down, a page or a line edge over the rows wrapped lines draw; none where lines decide.
    fn row_motion(
        &self,
        selection: Selection,
        motion: Motion,
        extend: bool,
        cx: &App,
    ) -> Option<Selection> {
        let line = self.buffer.line_of(selection.head);
        let column = self.shown_column(selection.head, false, cx);
        let here = row_in(&self.frame.rows, line, column)?;
        let (_, start, end) = self.piece(here)?;
        let steps = match motion {
            Motion::Up => -1,
            Motion::Down => 1,
            Motion::Page(lines) => lines,
            // A further row's first caret, then the line's start; a wrapping row's last caret, then the line's end.
            Motion::LineStart if start > 0 => {
                let first = self.row_offset(here, start, cx)?;
                return (selection.head > first).then(|| selection.to(first, extend));
            }
            Motion::LineEnd => {
                let last = self.row_offset(here, end? - 1, cx)?;
                return (selection.head < last).then(|| selection.to(last, extend));
            }
            _ => return None,
        };
        let texts: Vec<usize> = (0..self.frame.rows.len())
            .filter(|ix| self.piece(*ix).is_some())
            .collect();
        let from = texts.iter().position(|ix| *ix == here)? as isize;
        let goal = selection.goal.unwrap_or_else(|| {
            Shown::new(self.row_text(line), self.notes(line, cx), Vec::new())
                .with_tabs(self.options.tab)
                .width(start, column)
        });
        let mut target = from + steps;
        let offset = loop {
            let Ok(at) = usize::try_from(target) else {
                break 0;
            };
            let Some(ix) = texts.get(at) else {
                break self.buffer.len();
            };
            // A row that notes fill holds no caret, so the move goes on past it.
            if let Some(offset) = self.row_offset_near(*ix, goal, cx) {
                break offset;
            }
            target += if steps < 0 { -1 } else { 1 };
        };
        Some(Selection {
            goal: Some(goal),
            ..selection.to(offset, extend)
        })
    }

    /// The row `offset`'s caret draws on, or the fold header above it when a fold hides it.
    pub(crate) fn row_of(&self, offset: usize, cx: &App) -> usize {
        self.row_at(offset, false, cx)
    }

    /// The row the character at `offset` draws on, after any note set in at it; or the fold header above it.
    pub(crate) fn glyph_row(&self, offset: usize, cx: &App) -> usize {
        self.row_at(offset, true, cx)
    }

    fn row_at(&self, offset: usize, glyph: bool, cx: &App) -> usize {
        let line = self.buffer.line_of(offset);
        let hide = hidden(self.buffer.lines(), &folds(&self.buffer), &self.folded);
        // Lines wrap as the last frame drew them.
        let mut wrapped: HashMap<usize, Vec<usize>> = HashMap::new();
        for row in &self.frame.rows {
            if let Row::Wrap(line, start) = row {
                wrapped.entry(*line).or_default().push(*start);
            }
        }
        let all = rows(&self.buffer, &hide, &self.marks, |line| {
            wrapped.remove(&line).unwrap_or_default()
        });
        row_in(&all, line, self.shown_column(offset, glyph, cx))
            .or_else(|| {
                all.iter()
                    .rposition(|row| matches!(row, Row::Line(shown) if *shown <= line))
            })
            .unwrap_or(0)
            + self.pad
    }

    /// Scrolls the primary cursor into view: from below when moving down, from above when moving up.
    pub(crate) fn reveal(&mut self, down: bool, cx: &mut Context<Self>) {
        let strategy = if down {
            ScrollStrategy::Bottom
        } else {
            ScrollStrategy::Top
        };
        self.pending_reveal.set(Some(PendingReveal {
            offset: self.primary().head,
            glyph: false,
            strategy,
            strict: false,
        }));
        self.reveal_x = true;
        cx.notify();
    }

    /// Scrolls the row of `offset` to the middle of the view, even when it shows already; the selection stays.
    pub fn center_on(&mut self, offset: usize, cx: &mut Context<Self>) {
        self.pending_reveal.set(Some(PendingReveal {
            offset: offset.min(self.buffer.len()),
            glyph: false,
            strategy: ScrollStrategy::Center,
            strict: true,
        }));
        cx.notify();
    }
}

/// Row `ix`'s line and shown columns; a wrap ends before its next boundary.
pub(crate) fn piece_in(rows: &[Row], ix: usize) -> Option<(usize, usize, Option<usize>)> {
    let (line, start) = match rows.get(ix)? {
        Row::Line(line) => (*line, 0),
        Row::Wrap(line, start) => (*line, *start),
        _ => return None,
    };
    let end = match rows.get(ix + 1) {
        Some(Row::Wrap(next, end)) if *next == line => Some(*end),
        _ => None,
    };
    Some((line, start, end))
}

/// The row of `line` that holds shown `column`: its last row starting at or before it.
pub(crate) fn row_in(rows: &[Row], line: usize, column: usize) -> Option<usize> {
    rows.iter().rposition(|row| match row {
        Row::Line(at) => *at == line,
        Row::Wrap(at, start) => *at == line && *start <= column,
        _ => false,
    })
}
