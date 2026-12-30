use std::{
    ops::Range,
    sync::atomic::{AtomicU64, Ordering},
};

use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// Source text and where each line starts and ends, in bytes.
#[derive(Clone, Debug)]
pub struct Buffer {
    text: String,
    starts: Vec<usize>,
    /// Where each line's text ends, before its break.
    ends: Vec<usize>,
    line_ids: Vec<u64>,
    stamp: u64,
}

impl PartialEq for Buffer {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
    }
}

impl Eq for Buffer {}

/// A fresh id: no two texts or lines share one.
fn fresh_id() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// A fresh stamp: no two texts share one.
fn stamp() -> u64 {
    fresh_id()
}

/// Where each line starts, and where its text ends: before `\n` or `\r\n`, or at the text's end.
fn lines(text: &str) -> (Vec<usize>, Vec<usize>) {
    let (mut starts, mut ends) = (vec![0], Vec::new());
    for (feed, _) in text.match_indices('\n') {
        ends.push(feed - usize::from(text.as_bytes()[..feed].last() == Some(&b'\r')));
        starts.push(feed + 1);
    }
    ends.push(text.len());
    (starts, ends)
}

impl Buffer {
    /// A buffer holding `text`.
    pub fn new(text: impl Into<String>) -> Self {
        let text = text.into();
        let (starts, ends) = lines(&text);
        let line_ids = starts.iter().map(|_| fresh_id()).collect();
        Self {
            text,
            starts,
            ends,
            line_ids,
            stamp: stamp(),
        }
    }

    /// Names this text; every edit gives a new one.
    pub(crate) fn stamp(&self) -> u64 {
        self.stamp
    }

    /// A line's id, kept while an edit leaves its text unchanged.
    pub(crate) fn line_id(&self, line: usize) -> u64 {
        self.line_ids[line]
    }

    /// The whole text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Its length in bytes.
    pub fn len(&self) -> usize {
        self.text.len()
    }

    /// Whether it holds no text.
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// How many lines it holds; an empty buffer holds one.
    pub fn lines(&self) -> usize {
        self.starts.len()
    }

    /// A line's bytes, without its line break.
    pub fn line_range(&self, line: usize) -> Range<usize> {
        self.starts[line]..self.ends[line]
    }

    /// A line's text, without its line break.
    pub fn line(&self, line: usize) -> &str {
        &self.text[self.line_range(line)]
    }

    /// The line holding `offset`.
    pub fn line_of(&self, offset: usize) -> usize {
        self.starts.partition_point(|start| *start <= offset) - 1
    }

    /// An offset's line, and its column in characters.
    pub fn point(&self, offset: usize) -> (usize, usize) {
        let line = self.line_of(offset);
        let column = self.text[self.starts[line]..offset].chars().count();
        (line, column)
    }

    /// The offset at a line and a column in characters, held to the line's end and snapped to a
    /// grapheme boundary.
    pub fn offset(&self, line: usize, column: usize) -> usize {
        let line = line.min(self.lines() - 1);
        let range = self.line_range(line);
        let at = self.text[range.clone()]
            .char_indices()
            .nth(column)
            .map_or(range.end, |(at, _)| range.start + at);
        self.grapheme_floor(line, at)
    }

    fn grapheme_floor(&self, line: usize, offset: usize) -> usize {
        let range = self.line_range(line);
        let offset = offset.clamp(range.start, range.end);
        let mut floor = range.start;
        for (at, grapheme) in self.text[range.clone()].grapheme_indices(true) {
            let start = range.start + at;
            let end = start + grapheme.len();
            if end <= offset {
                floor = end;
            } else if start < offset {
                return start;
            } else {
                break;
            }
        }
        floor
    }

    /// The grapheme after `offset`, or the end.
    pub fn next(&self, offset: usize) -> usize {
        let offset = offset.min(self.len());
        let line = self.line_of(offset);
        let range = self.line_range(line);
        if offset >= range.end {
            return self.starts.get(line + 1).copied().unwrap_or(offset);
        }
        let local = offset - range.start;
        self.text[range.clone()]
            .grapheme_indices(true)
            .find(|(at, grapheme)| at + grapheme.len() > local)
            .map_or(range.end, |(at, grapheme)| {
                range.start + at + grapheme.len()
            })
    }

    /// Whether `offset` is a place in a line's text or at its end: not inside a character or a `\r\n` break.
    pub(crate) fn holds(&self, offset: usize) -> bool {
        self.text.is_char_boundary(offset) && offset <= self.line_range(self.line_of(offset)).end
    }

    /// Whether `offset` falls between grapheme clusters.
    pub(crate) fn is_grapheme_boundary(&self, offset: usize) -> bool {
        if offset > self.len() {
            return false;
        }
        if offset == 0 || offset == self.len() {
            return true;
        }
        let line = self.line_of(offset);
        let range = self.line_range(line);
        if offset == range.start {
            return true;
        }
        if offset > range.end {
            return false;
        }
        let local = offset - range.start;
        self.text[range.clone()]
            .grapheme_indices(true)
            .any(|(at, grapheme)| at == local || at + grapheme.len() == local)
    }

    /// Where a place an edit left at `offset` rests: before the break around it, or past the grapheme around it.
    pub(crate) fn rest(&self, offset: usize) -> usize {
        let range = self.line_range(self.line_of(offset));
        if offset >= range.end {
            return range.end;
        }
        let beside = &self.text.as_bytes()[offset.saturating_sub(1)..=offset];
        // Two ASCII characters of one line never join.
        if offset == range.start || beside.is_ascii() {
            return offset;
        }
        let local = offset - range.start;
        self.text[range.clone()]
            .grapheme_indices(true)
            .map(|(at, grapheme)| at + grapheme.len())
            .find(|end| *end >= local)
            .map_or(range.end, |end| range.start + end)
    }

    /// The grapheme before `offset`, or the start.
    pub fn previous(&self, offset: usize) -> usize {
        let offset = offset.min(self.len());
        let line = self.line_of(offset);
        let range = self.line_range(line);
        if offset <= range.start {
            return match line {
                0 => 0,
                _ => self.line_range(line - 1).end,
            };
        }
        if offset > range.end {
            return range.end;
        }
        let local = offset - range.start;
        self.text[range.clone()]
            .grapheme_indices(true)
            .rev()
            .find(|(at, _)| *at < local)
            .map_or(range.start, |(at, _)| range.start + at)
    }

    /// An offset's line and visual column, with wide graphemes and tab stops.
    pub(crate) fn visual_point(&self, offset: usize, tab: usize) -> (usize, usize) {
        let offset = offset.min(self.len());
        let line = self.line_of(offset);
        let range = self.line_range(line);
        let offset = self.grapheme_floor(line, offset);
        let local = offset - range.start;
        let mut column = 0;
        for (at, grapheme) in self.text[range.clone()].grapheme_indices(true) {
            if at >= local {
                break;
            }
            column += grapheme_width(grapheme, column, tab);
        }
        (line, column)
    }

    /// The grapheme boundary on `line` nearest visual `column`.
    pub(crate) fn visual_offset(&self, line: usize, column: usize, tab: usize) -> usize {
        let line = line.min(self.lines() - 1);
        let range = self.line_range(line);
        let text = &self.text[range.clone()];
        let (mut best, mut best_distance) = (range.start, usize::MAX);
        let mut drawn: usize = 0;
        for (at, grapheme) in text.grapheme_indices(true) {
            let distance = drawn.abs_diff(column);
            if distance < best_distance {
                best = range.start + at;
                best_distance = distance;
            }
            drawn += grapheme_width(grapheme, drawn, tab);
        }
        let distance = drawn.abs_diff(column);
        if distance < best_distance {
            best = range.end;
        }
        best
    }

    /// Where a line's text starts, past its indent.
    pub(crate) fn text_start(&self, line: usize) -> usize {
        self.rest(self.starts[line] + self.indent(line))
    }

    /// How far a line is indented, in characters.
    pub fn indent(&self, line: usize) -> usize {
        self.line(line)
            .chars()
            .take_while(|ch| *ch == ' ' || *ch == '\t')
            .count()
    }

    pub(crate) fn replace(&mut self, range: Range<usize>, text: &str) {
        assert!(
            range.start <= range.end
                && range.end <= self.text.len()
                && self.text.is_char_boundary(range.start)
                && self.text.is_char_boundary(range.end),
            "an edit covers whole characters inside the text: {range:?} of {}",
            self.text.len()
        );
        if self.text.get(range.clone()) == Some(text) {
            self.stamp = stamp();
            return;
        }
        let old_starts = std::mem::take(&mut self.starts);
        let old_ids = std::mem::take(&mut self.line_ids);
        let old_len = self.text.len();
        self.text.replace_range(range.clone(), text);
        let (new_starts, new_ends) = lines(&self.text);
        let new_len = self.text.len();
        let delta = new_len as isize - old_len as isize;
        let (prefix, suffix) = {
            let old_range = |line: usize| {
                let start = old_starts[line];
                let end = old_starts.get(line + 1).map_or(old_len, |next| next - 1);
                start..end
            };
            let new_range = |line: usize| {
                let start = new_starts[line];
                let end = new_starts.get(line + 1).map_or(new_len, |next| next - 1);
                start..end
            };
            let unchanged = |old_line: usize, new_line: usize| {
                let old = old_range(old_line);
                let mapped = if old.end <= range.start {
                    old
                } else if old.start >= range.end {
                    let start = old.start as isize + delta;
                    let end = old.end as isize + delta;
                    if start < 0 || end < 0 {
                        return false;
                    }
                    start as usize..end as usize
                } else {
                    return false;
                };
                let new = new_range(new_line);
                mapped == new || self.text.get(mapped) == self.text.get(new)
            };
            let old_lines = old_ids.len();
            let new_lines = new_starts.len();
            let limit = old_lines.min(new_lines);
            let mut prefix = 0;
            while prefix < limit && unchanged(prefix, prefix) {
                prefix += 1;
            }
            let mut suffix = 0;
            while prefix + suffix < limit
                && unchanged(old_lines - 1 - suffix, new_lines - 1 - suffix)
            {
                suffix += 1;
            }
            (prefix, suffix)
        };
        let new_lines = new_starts.len();
        let old_lines = old_ids.len();
        let mut line_ids = Vec::with_capacity(new_lines);
        line_ids.extend_from_slice(&old_ids[..prefix]);
        line_ids.extend((prefix..new_lines - suffix).map(|_| fresh_id()));
        line_ids.extend_from_slice(&old_ids[old_lines - suffix..]);
        self.starts = new_starts;
        self.ends = new_ends;
        self.line_ids = line_ids;
        self.stamp = stamp();
    }
}

/// What kind of character a word motion sees.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Space,
    Word,
    Mark,
}

fn class(ch: char) -> Class {
    if ch.is_alphanumeric() || ch == '_' {
        Class::Word
    } else if ch.is_whitespace() {
        Class::Space
    } else {
        Class::Mark
    }
}

impl Buffer {
    /// The start of the word before `offset`, over any spaces first; a line start stops it.
    pub fn word_start(&self, offset: usize) -> usize {
        let offset = offset.min(self.len());
        let line = self.line_of(offset);
        let range = self.line_range(line);
        if offset <= range.start {
            return if line == 0 { 0 } else { self.previous(offset) };
        }
        let local = offset - range.start;
        let clusters: Vec<(usize, &str)> = self.text[range.clone()]
            .grapheme_indices(true)
            .filter(|(at, _)| *at < local)
            .collect();
        let mut end = clusters.len();
        while end > 0 && cluster_class(clusters[end - 1].1) == Class::Space {
            end -= 1;
        }
        if end == 0 {
            return range.start;
        }
        let kind = cluster_class(clusters[end - 1].1);
        let mut start = end - 1;
        while start > 0 && cluster_class(clusters[start - 1].1) == kind {
            start -= 1;
        }
        range.start + clusters[start].0
    }

    /// The end of the word after `offset`, over any spaces first; a line end stops it.
    pub fn word_end(&self, offset: usize) -> usize {
        let offset = offset.min(self.len());
        let line = self.line_of(offset);
        let range = self.line_range(line);
        if offset >= range.end {
            return self.next(offset);
        }
        let local = offset - range.start;
        let clusters: Vec<(usize, &str)> = self.text[range.clone()]
            .grapheme_indices(true)
            .filter(|(at, grapheme)| at + grapheme.len() > local)
            .collect();
        let mut start = 0;
        while start < clusters.len() && cluster_class(clusters[start].1) == Class::Space {
            start += 1;
        }
        let Some((_, first)) = clusters.get(start) else {
            return range.end;
        };
        let kind = cluster_class(first);
        let mut end = start + 1;
        while end < clusters.len() && cluster_class(clusters[end].1) == kind {
            end += 1;
        }
        let (at, grapheme) = clusters[end - 1];
        range.start + at + grapheme.len()
    }

    /// The word around `offset`, or the run of marks or spaces it sits in.
    pub fn word_at(&self, offset: usize) -> Range<usize> {
        let offset = offset.min(self.len());
        let range = self.line_range(self.line_of(offset));
        let local = offset - range.start;
        let clusters: Vec<(usize, &str)> =
            self.text[range.clone()].grapheme_indices(true).collect();
        let Some(ix) = clusters
            .iter()
            .position(|(at, grapheme)| *at <= local && local < at + grapheme.len())
            .or_else(|| {
                clusters
                    .iter()
                    .rposition(|(at, grapheme)| at + grapheme.len() <= local)
            })
        else {
            return offset..offset;
        };
        let kind = cluster_class(clusters[ix].1);
        let mut start = ix;
        while start > 0 && cluster_class(clusters[start - 1].1) == kind {
            start -= 1;
        }
        let mut end = ix + 1;
        while end < clusters.len() && cluster_class(clusters[end].1) == kind {
            end += 1;
        }
        let from = range.start + clusters[start].0;
        let (at, grapheme) = clusters[end - 1];
        from..range.start + at + grapheme.len()
    }
}

pub(crate) fn grapheme_width(grapheme: &str, column: usize, tab: usize) -> usize {
    if grapheme == "\t" {
        let tab = tab.max(1);
        tab - column % tab
    } else {
        UnicodeWidthStr::width(grapheme)
    }
}

fn cluster_class(grapheme: &str) -> Class {
    if grapheme.chars().all(char::is_whitespace) {
        Class::Space
    } else {
        grapheme.chars().next().map_or(Class::Space, class)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_edit_keeps_each_lines_end_before_its_break() {
        let mut buffer = Buffer::new("a\r\nb\nc");
        let lines = |buffer: &Buffer| -> Vec<String> {
            (0..buffer.lines())
                .map(|at| buffer.line(at).into())
                .collect()
        };
        assert_eq!(lines(&buffer), ["a", "b", "c"]);
        buffer.replace(4..4, "\r");
        assert_eq!(lines(&buffer), ["a", "b", "c"]);
        buffer.replace(1..2, "");
        assert_eq!(buffer, Buffer::new("a\nb\r\nc"));
        assert_eq!(lines(&buffer), ["a", "b", "c"]);
    }

    #[test]
    fn lines_split_at_breaks_and_points_count_characters() {
        let buffer = Buffer::new("fn main() {\n    let π = 3.14;\n}");
        assert_eq!(buffer.lines(), 3);
        assert_eq!(buffer.line(1), "    let π = 3.14;");
        let pi = buffer.text().find('π').expect("pi");
        assert_eq!(buffer.point(pi), (1, 8));
        assert_eq!(
            buffer.point(pi + 'π'.len_utf8()),
            (1, 9),
            "a column is a character"
        );
        assert_eq!(buffer.offset(1, 9), pi + 'π'.len_utf8());
        assert_eq!(buffer.offset(0, 99), 11, "held to the line's end");
        assert_eq!(Buffer::new("").lines(), 1);
        assert_eq!(buffer.indent(1), 4);
    }

    #[test]
    fn edits_keep_line_starts_in_step() {
        let mut buffer = Buffer::new("a\nb");
        buffer.replace(1..1, "\nc");
        assert_eq!(buffer.text(), "a\nc\nb");
        assert_eq!(buffer.lines(), 3);
        assert_eq!(buffer.line(2), "b");
    }

    #[test]
    fn words_stop_at_their_class_and_at_line_edges() {
        let buffer = Buffer::new("let total = price * 2;\nnext");
        assert_eq!(buffer.word_start(9), 4, "back to the start of total");
        assert_eq!(buffer.word_start(4), 0, "over the space to let");
        assert_eq!(buffer.word_end(4), 9);
        assert_eq!(buffer.word_end(9), 11, "over the space, then the mark");
        assert_eq!(buffer.word_end(22), 23, "a line end steps to the next line");
        assert_eq!(buffer.word_at(6), 4..9);
        assert_eq!(buffer.word_at(10), 10..11, "a mark is its own run");
    }

    #[test]
    fn grapheme_steps_cross_clusters_and_line_breaks() {
        let text = "ae\u{301}🇯🇵z\nnext";
        let buffer = Buffer::new(text);
        let cluster_end = 1 + "e\u{301}".len();
        let flag_end = cluster_end + "🇯🇵".len();
        assert_eq!(buffer.next(0), 1);
        assert_eq!(buffer.next(1), cluster_end);
        assert_eq!(buffer.next(cluster_end), flag_end);
        assert_eq!(buffer.previous(flag_end), cluster_end);
        assert_eq!(buffer.previous(cluster_end), 1);
        assert_eq!(buffer.previous(1), 0);
        assert_eq!(
            buffer.next(text.find('\n').unwrap()),
            text.find('\n').unwrap() + 1
        );
        assert_eq!(
            buffer.previous(text.find('\n').unwrap() + 1),
            text.find('\n').unwrap()
        );
        assert!(buffer.is_grapheme_boundary(1));
        assert!(!buffer.is_grapheme_boundary(2));
        assert!(buffer.is_grapheme_boundary(cluster_end));
        assert!(!buffer.is_grapheme_boundary(cluster_end + 2));
        assert!(buffer.is_grapheme_boundary(flag_end));
    }

    #[test]
    fn words_keep_combining_and_emoji_clusters_whole() {
        let buffer = Buffer::new("xe\u{301} 👩‍👩‍👧‍👦z");
        let cluster_end = 1 + "e\u{301}".len();
        assert_eq!(buffer.word_at(1), 0..cluster_end);
        let emoji = 5;
        let emoji_end = emoji + "👩‍👩‍👧‍👦".len();
        assert_eq!(buffer.word_at(emoji), emoji..emoji_end);
        assert_eq!(buffer.word_start(emoji_end), emoji);
        assert_eq!(buffer.word_end(emoji), emoji_end);
    }

    #[test]
    fn visual_columns_respect_clusters_wide_glyphs_and_tabs() {
        let buffer = Buffer::new("e\u{301}\t😄x\nabcd");
        let line_end = "e\u{301}\t😄x".len();
        let next_line = line_end + 1;
        assert_eq!(buffer.visual_point(0, 4), (0, 0));
        assert_eq!(buffer.visual_point("e\u{301}".len(), 4), (0, 1));
        assert_eq!(buffer.visual_point("e\u{301}\t".len(), 4), (0, 4));
        assert_eq!(buffer.visual_point(line_end, 4), (0, 7));
        assert_eq!(buffer.visual_offset(1, 5, 4), next_line + 4);
        assert_eq!(buffer.visual_offset(1, 0, 4), next_line);
        assert_eq!(buffer.visual_offset(1, 99, 4), next_line + 4);
        assert_eq!(buffer.offset(0, 2), "e\u{301}".len());
    }
}
