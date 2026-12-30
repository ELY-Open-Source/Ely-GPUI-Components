use std::{collections::BTreeSet, ops::Range};

use gpui::{HighlightStyle, SharedString};
use unicode_segmentation::UnicodeSegmentation;

use super::{
    buffer::{Buffer, grapheme_width},
    state::Marks,
};

/// Rows an inline chat takes below its line.
pub(crate) const CHAT_ROWS: usize = 3;

/// One row the editor draws, all the same height.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Row {
    Line(usize),
    /// More of a wrapped line: the line, then the shown column it starts at.
    Wrap(usize, usize),
    /// A code lens, by its place among the lenses.
    Lens(usize),
    /// A removed line of a diff hunk: the hunk, then the line within it.
    Removed(usize, usize),
    /// A line of ghost text after its first.
    Ghost(usize),
    /// The inline chat's rows; the first draws it.
    Chat(usize),
    /// Typewriter room past an end.
    Room,
}

/// Which lines folds hide.
pub(crate) fn hidden(
    lines: usize,
    folds: &[(usize, usize)],
    folded: &BTreeSet<usize>,
) -> Vec<bool> {
    let mut out = vec![false; lines];
    for (header, end) in folds.iter().filter(|(header, _)| folded.contains(header)) {
        for hidden in &mut out[header + 1..=*end] {
            *hidden = true;
        }
    }
    out
}

/// The rows in order: lenses and removed lines above their line, its wrapped rest, ghost lines and the chat below it, nothing a fold hides.
pub(crate) fn rows(
    buffer: &Buffer,
    hidden: &[bool],
    marks: &Marks,
    mut wraps: impl FnMut(usize) -> Vec<usize>,
) -> Vec<Row> {
    let ghost = marks.ghost.as_ref().map(|ghost| {
        let extra = ghost.text.split('\n').count() - 1;
        (buffer.line_of(ghost.offset), extra)
    });
    let mut out = Vec::with_capacity(buffer.lines());
    for line in (0..buffer.lines()).filter(|line| !hidden[*line]) {
        out.extend(
            marks
                .lenses
                .iter()
                .enumerate()
                .filter(|(_, lens)| lens.line == line)
                .map(|(ix, _)| Row::Lens(ix)),
        );
        for (ix, hunk) in marks
            .hunks
            .iter()
            .enumerate()
            .filter(|(_, hunk)| hunk.line == line)
        {
            out.extend((0..hunk.removed.len()).map(|at| Row::Removed(ix, at)));
        }
        out.push(Row::Line(line));
        out.extend(wraps(line).into_iter().map(|start| Row::Wrap(line, start)));
        if let Some((at, extra)) = ghost
            && at == line
        {
            out.extend((1..=extra).map(Row::Ghost));
        }
        if marks.chat == Some(line) {
            out.extend((0..CHAT_ROWS).map(Row::Chat));
        }
    }
    out
}

/// The headers of the blocks around `line`, outermost first, at most `limit` of them.
pub(crate) fn around(folds: &[(usize, usize)], line: usize, limit: usize) -> Vec<usize> {
    let mut headers: Vec<usize> = folds
        .iter()
        .filter(|(header, end)| *header < line && line <= *end)
        .map(|(header, _)| *header)
        .collect();
    headers.sort_unstable();
    headers.truncate(limit);
    headers
}

/// Styles laid over one another in order, later ones on top, as runs that do not overlap.
#[doc(hidden)]
pub fn stack(spans: Vec<(Range<usize>, HighlightStyle)>) -> Vec<(Range<usize>, HighlightStyle)> {
    let mut edges: Vec<usize> = spans
        .iter()
        .flat_map(|(range, _)| [range.start, range.end])
        .collect();
    edges.sort_unstable();
    edges.dedup();
    edges
        .windows(2)
        .filter_map(|pair| {
            let (start, end) = (pair[0], pair[1]);
            spans
                .iter()
                .filter(|(range, _)| range.start <= start && end <= range.end)
                .fold(None, |below: Option<HighlightStyle>, (_, style)| {
                    Some(below.map_or(*style, |below| below.highlight(*style)))
                })
                .map(|style| (start..end, style))
        })
        .collect()
}

/// A line as drawn: its text with notes set in, their styles, and where each note went.
pub(crate) struct Shown {
    pub text: SharedString,
    pub styles: Vec<(Range<usize>, HighlightStyle)>,
    /// Byte in the line, then bytes and characters set in before it.
    inserts: Vec<(usize, usize, usize)>,
    /// Extra drawn columns after each tab's original shown column.
    tabs: Vec<(usize, usize)>,
}

impl Shown {
    /// `line` with `notes` set in, each at a byte of the line and styled; `styles` color the line's own bytes.
    pub(crate) fn new(
        line: &str,
        mut notes: Vec<(usize, String, HighlightStyle)>,
        styles: Vec<(Range<usize>, HighlightStyle)>,
    ) -> Self {
        notes.sort_by_key(|(at, ..)| *at);
        let mut text = String::with_capacity(line.len());
        let mut inserts = Vec::with_capacity(notes.len());
        let mut own = Vec::with_capacity(notes.len());
        let mut last = 0;
        for (at, note, style) in notes {
            text.push_str(&line[last..at]);
            own.push((text.len()..text.len() + note.len(), style));
            text.push_str(&note);
            inserts.push((at, note.len(), note.chars().count()));
            last = at;
        }
        text.push_str(&line[last..]);
        let mut shown = Self {
            text: text.into(),
            styles: Vec::new(),
            inserts,
            tabs: Vec::new(),
        };
        let mapped: Vec<(Range<usize>, HighlightStyle)> = styles
            .into_iter()
            .map(|(range, style)| {
                (
                    shown.byte(range.start, false)..shown.byte(range.end, true),
                    style,
                )
            })
            .collect();
        shown.styles = stack(mapped.into_iter().chain(own).collect());
        shown
    }

    /// Expands tabs once for both shaping and rendering, keeping source offsets reversible.
    pub(crate) fn with_tabs(mut self, size: usize) -> Self {
        if !self.text.contains('\t') {
            return self;
        }
        let mut text = String::with_capacity(self.text.len());
        let mut byte_map = Vec::new();
        let mut column = 0;
        let mut char_index = 0;
        for (at, grapheme) in self.text.grapheme_indices(true) {
            if grapheme == "\t" {
                let spaces = grapheme_width(grapheme, column, size);
                text.extend(std::iter::repeat_n(' ', spaces));
                self.tabs.push((char_index, spaces - 1));
                byte_map.push((at, spaces - 1));
                column += spaces;
            } else {
                text.push_str(grapheme);
                column += grapheme_width(grapheme, column, size);
            }
            char_index += grapheme.chars().count();
        }
        let byte = |at: usize| {
            at + byte_map
                .iter()
                .filter(|(place, _)| *place < at)
                .map(|(_, extra)| extra)
                .sum::<usize>()
        };
        for (range, _) in &mut self.styles {
            *range = byte(range.start)..byte(range.end);
        }
        self.text = text.into();
        self
    }

    /// The visual columns drawn columns `start` to `end` take.
    pub(crate) fn width(&self, start: usize, end: usize) -> usize {
        let text: String = self.text.chars().take(end).skip(start).collect();
        (text.graphemes(true))
            .map(|grapheme| grapheme_width(grapheme, 0, 1))
            .sum()
    }

    /// The drawn column in `start..=last`, between graphemes, nearest `goal` visual columns past `start`.
    pub(crate) fn nearest(&self, start: usize, last: usize, goal: usize) -> usize {
        let text: String = self.text.chars().take(last).skip(start).collect();
        let (mut best, mut best_distance) = (start, goal);
        let (mut column, mut drawn) = (start, 0);
        for grapheme in text.graphemes(true) {
            column += grapheme.chars().count();
            drawn += grapheme_width(grapheme, 0, 1);
            if drawn.abs_diff(goal) < best_distance {
                (best, best_distance) = (column, drawn.abs_diff(goal));
            }
        }
        best
    }

    /// Where a byte of the line lands; a range's end lands before a note set in at it.
    fn byte(&self, at: usize, end: bool) -> usize {
        at + self
            .inserts
            .iter()
            .filter(|(place, ..)| if end { *place < at } else { *place <= at })
            .map(|(_, bytes, _)| bytes)
            .sum::<usize>()
    }

    /// Where a caret at column `column` of `line` draws, in columns; it sits before a note set in at it.
    pub(crate) fn column(&self, line: &str, column: usize) -> usize {
        let column = self.noted_column(line, column);
        column
            + self
                .tabs
                .iter()
                .filter(|(at, _)| *at < column)
                .map(|(_, extra)| extra)
                .sum::<usize>()
    }

    /// Where a caret at column `column` of `line` draws before tabs expand, notes included.
    fn noted_column(&self, line: &str, column: usize) -> usize {
        let byte = line
            .char_indices()
            .nth(column)
            .map_or(line.len(), |(at, _)| at);
        column
            + self
                .inserts
                .iter()
                .filter(|(place, ..)| *place < byte)
                .map(|(.., chars)| chars)
                .sum::<usize>()
    }

    /// The column of the line under drawn column `shown`, skipping notes.
    pub(crate) fn back(&self, line: &str, shown: usize) -> usize {
        let mut column = shown;
        let mut extra_before = 0;
        for (at, extra) in &self.tabs {
            let start = *at + extra_before;
            let width = *extra + 1;
            if shown > start && shown < start + width {
                column = *at + usize::from((shown - start) * 2 >= width);
                break;
            }
            if shown >= start + width {
                column = column.saturating_sub(*extra);
            }
            extra_before += *extra;
        }
        let shown = column;
        for (place, _, chars) in &self.inserts {
            let at = line[..*place].chars().count();
            let drawn = self.noted_column(line, at);
            if shown > drawn {
                column = column.saturating_sub((shown - drawn).min(*chars));
            }
        }
        column.min(line.chars().count())
    }

    /// Where the character at column `column` of `line` draws, in columns; it sits after a note set in at it.
    pub(crate) fn glyph(&self, line: &str, column: usize) -> usize {
        let byte = line
            .char_indices()
            .nth(column)
            .map_or(line.len(), |(at, _)| at);
        let column = column
            + self
                .inserts
                .iter()
                .filter(|(place, ..)| *place <= byte)
                .map(|(.., chars)| chars)
                .sum::<usize>();
        column
            + self
                .tabs
                .iter()
                .filter(|(at, _)| *at < column)
                .map(|(_, extra)| extra)
                .sum::<usize>()
    }

    /// The column of the line under drawn `shown` whose caret draws in `start..=last`, past a note the row opens inside; none when notes fill the row.
    pub(crate) fn caret(
        &self,
        line: &str,
        (start, last): (usize, usize),
        shown: usize,
    ) -> Option<usize> {
        let from = self.back(line, shown);
        let next = (from..=line.chars().count()).find_map(|column| {
            let drawn = self.column(line, column);
            (drawn >= start).then_some((column, drawn))
        });
        if let Some((column, drawn)) = next
            && drawn <= last
        {
            return Some(column);
        }
        (0..=from).rev().find(|&column| {
            let drawn = self.column(line, column);
            drawn >= start && drawn <= last
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decor::{CodeLens, DiffHunk, GhostText};

    #[test]
    fn rows_skip_folds_and_add_what_lies_around_lines() {
        let buffer = Buffer::new("a\n  b\n  c\nd\ne");
        let marks = Marks {
            lenses: vec![CodeLens {
                line: 3,
                items: vec!["Run".into()],
            }],
            hunks: vec![DiffHunk {
                line: 4,
                added: 1,
                removed: vec!["old".into()],
            }],
            ghost: Some(GhostText {
                offset: 0,
                text: "x\ny".into(),
            }),
            ..Marks::default()
        };
        let hide = hidden(5, &[(0, 2)], &BTreeSet::from([0]));
        let wraps = |line: usize| if line == 3 { vec![1, 2] } else { Vec::new() };
        assert_eq!(
            rows(&buffer, &hide, &marks, wraps),
            [
                Row::Line(0),
                Row::Ghost(1),
                Row::Lens(0),
                Row::Line(3),
                Row::Wrap(3, 1),
                Row::Wrap(3, 2),
                Row::Removed(0, 0),
                Row::Line(4)
            ]
        );
        assert_eq!(around(&[(0, 4), (1, 2)], 2, 3), [0, 1]);
    }

    #[test]
    fn later_styles_sit_on_top_and_runs_do_not_overlap() {
        let red = gpui::hsla(0.0, 1.0, 0.5, 1.0);
        let blue = gpui::hsla(0.6, 1.0, 0.5, 1.0);
        let runs = stack(vec![(0..6, red.into()), (2..4, blue.into())]);
        let ranges: Vec<_> = runs.iter().map(|(range, _)| range.clone()).collect();
        assert_eq!(ranges, [0..2, 2..4, 4..6]);
        assert_eq!(
            runs[1].1.color,
            Some(blue),
            "the later span wins where both lie"
        );
    }

    #[test]
    fn tabs_follow_wide_and_combining_grapheme_columns() {
        let shown = Shown::new("e\u{301}\t😄\tb", Vec::new(), Vec::new()).with_tabs(4);
        assert_eq!(shown.text.as_ref(), "e\u{301}   😄  b");
    }

    #[test]
    fn tabs_expand_to_the_configured_stops() {
        let shown = Shown::new("a\tb\tc", Vec::new(), Vec::new()).with_tabs(4);
        assert_eq!(shown.text.as_ref(), "a   b   c");
        let shown = Shown::new("\tx", Vec::new(), Vec::new()).with_tabs(2);
        assert_eq!(shown.text.as_ref(), "  x");
        let shown = Shown::new("no tabs", Vec::new(), Vec::new()).with_tabs(4);
        assert_eq!(shown.text.as_ref(), "no tabs");
    }

    #[test]
    fn tab_stops_map_columns_glyphs_carets_and_back() {
        let line = "a\tb";
        let shown = Shown::new(line, Vec::new(), Vec::new()).with_tabs(4);
        assert_eq!(shown.text.as_ref(), "a   b");
        let columns: Vec<_> = (0..=3).map(|at| shown.column(line, at)).collect();
        assert_eq!(columns, [0, 1, 4, 5]);
        let glyphs: Vec<_> = (0..=3).map(|at| shown.glyph(line, at)).collect();
        assert_eq!(glyphs, [0, 1, 4, 5]);
        assert_eq!(shown.back(line, 0), 0);
        assert_eq!(shown.back(line, 1), 1, "before the tab");
        assert_eq!(shown.back(line, 2), 1, "left half of the tab");
        assert_eq!(shown.back(line, 3), 2, "right half of the tab");
        assert_eq!(shown.back(line, 4), 2, "after the tab");
        assert_eq!(shown.back(line, 5), 3, "line end");
        assert_eq!(shown.caret(line, (4, 5), 4), Some(2));
        assert_eq!(shown.caret(line, (4, 5), 5), Some(3));
        assert_eq!(
            shown.caret(line, (2, 3), 2),
            None,
            "a row inside the tab holds no caret"
        );
    }

    #[test]
    fn a_row_ending_inside_a_tab_keeps_its_last_caret() {
        let line = "abcd\tword";
        let shown = Shown::new(line, Vec::new(), Vec::new()).with_tabs(4);
        assert_eq!(shown.caret(line, (0, 7), 7), Some(4));
    }

    #[test]
    fn tab_expansion_remaps_styles_after_tabs() {
        let color = gpui::hsla(0.0, 1.0, 0.5, 1.0);
        let style = HighlightStyle {
            color: Some(color),
            ..HighlightStyle::default()
        };
        let shown = Shown::new("a\tb", Vec::new(), vec![(2..3, style)]).with_tabs(4);
        assert_eq!(shown.text.as_ref(), "a   b");
        assert_eq!(shown.styles.len(), 1);
        assert_eq!(shown.styles[0].0, 4..5);
        assert_eq!(shown.styles[0].1.color, Some(color));
        let shown = Shown::new("a\tb", Vec::new(), vec![(1..2, style)]).with_tabs(4);
        assert_eq!(shown.styles[0].0, 1..4);
    }

    #[test]
    fn notes_before_and_after_tabs_keep_their_columns() {
        let style = HighlightStyle::default();
        let line = "a\tb";
        let notes = vec![(3, "R".into(), style), (0, "L".into(), style)];
        let shown = Shown::new(line, notes, Vec::new()).with_tabs(4);
        assert_eq!(shown.text.as_ref(), "La  bR");
        let columns: Vec<_> = (0..=3).map(|at| shown.column(line, at)).collect();
        assert_eq!(columns, [0, 2, 4, 5]);
        let glyphs: Vec<_> = (0..=3).map(|at| shown.glyph(line, at)).collect();
        assert_eq!(glyphs, [1, 2, 4, 6]);
        assert_eq!(shown.back(line, 2), 1);
        assert_eq!(shown.back(line, 3), 2);
        assert_eq!(shown.back(line, 4), 2);
        assert_eq!(shown.back(line, 5), 3);
        assert_eq!(shown.back(line, 6), 3);
    }

    #[test]
    fn notes_shift_what_follows_them_but_not_a_caret_at_them() {
        let style = HighlightStyle::default();
        let shown = Shown::new(
            "let x = 1;",
            vec![(5, ": i32".into(), style)],
            vec![(4..5, style)],
        );
        assert_eq!(shown.text.as_ref(), "let x: i32 = 1;");
        assert_eq!(
            shown.column("let x = 1;", 5),
            5,
            "a caret at the note stays before it"
        );
        assert_eq!(shown.column("let x = 1;", 6), 11);
        assert_eq!(shown.back("let x = 1;", 11), 6);
        assert_eq!(
            shown.back("let x = 1;", 8),
            5,
            "inside the note falls back to it"
        );
    }
}
