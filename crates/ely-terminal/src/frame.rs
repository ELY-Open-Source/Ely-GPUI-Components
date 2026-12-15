use std::ops::Range;

use alacritty_terminal::{
    event::EventListener,
    grid::Dimensions,
    index::Line,
    term::{
        Term,
        cell::{Cell, Flags, Hyperlink},
        color::Colors,
        search::Match,
    },
    vte::ansi::CursorShape,
};
use gpui::Hsla;

use super::colors::Ink;
use super::links::{Target, links};

/// How a run of cells paints.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Style {
    pub fg: Hsla,
    /// None where the terminal's ground shows.
    pub bg: Option<Hsla>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
}

/// One screen line: a char per cell, and style runs over its bytes.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Row {
    pub text: String,
    pub runs: Vec<(usize, Style)>,
    /// Cells with combining marks, painted on their own at their column: the column, the cluster and its style.
    pub clusters: Vec<(usize, String, Style)>,
    /// Trailing-half spacer columns of wide glyphs drawn on this row: placeholder spaces for layout, not characters of text.
    pub spacers: Vec<usize>,
    /// Leading spacer columns of wide glyphs wrapped from the previous row.
    pub leading: Vec<usize>,
    /// Whether the row continues on the next one.
    pub wrap: bool,
}

/// One row's part of a link; a link that wraps across rows has one segment per row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LinkSegment {
    pub(crate) row: usize,
    pub(crate) columns: Range<usize>,
    pub(crate) target: Target,
}

/// Why cells are lit: selected, or a find match, the current one stronger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lit {
    Selected,
    Found,
    Current,
}

/// A terminal's screen as it paints.
#[derive(Clone, Debug, Default)]
pub(crate) struct Frame {
    pub rows: Vec<Row>,
    /// Lit cells: the row, its columns, and why.
    pub lit: Vec<(usize, Range<usize>, Lit)>,
    /// The cursor's row, column and shape, when it shows.
    pub cursor: Option<(usize, usize, CursorShape)>,
    /// OSC 8 links drawn on the frame, split by row.
    pub(crate) explicit_links: Vec<LinkSegment>,
    /// Whether the line above the top row wraps into it, so the top row starts mid-line.
    pub(crate) wraps_in: bool,
}

impl Row {
    /// The row's real text, and the column each character starts at.
    ///
    /// Each wide glyph's trailing-half spacer is left out of the text but still counted in `columns`, so each character index maps back to its screen column; a wrapped glyph's leading blank stays a space. The last entry is the column past the row's last cell.
    pub(crate) fn plain(&self) -> (String, Vec<usize>) {
        self.plain_with(false)
    }

    fn link_plain(&self) -> (String, Vec<usize>) {
        self.plain_with(true)
    }

    fn plain_with(&self, skip_leading: bool) -> (String, Vec<usize>) {
        let mut text = String::with_capacity(self.text.len());
        let mut columns = Vec::with_capacity(self.text.len());
        let mut last_column = None;
        for (column, ch) in self.text.chars().enumerate() {
            if self.spacers.contains(&column) || (skip_leading && self.leading.contains(&column)) {
                continue;
            }
            last_column = Some(column);
            match self.clusters.iter().find(|(at, _, _)| *at == column) {
                Some((_, cluster, _)) => {
                    columns.resize(columns.len() + cluster.chars().count(), column);
                    text.push_str(cluster);
                }
                None => {
                    columns.push(column);
                    text.push(ch);
                }
            }
        }
        let end = match (skip_leading, last_column) {
            (true, Some(last)) => {
                let next = last + 1;
                next + usize::from(self.spacers.contains(&next))
            }
            _ => self.text.chars().count(),
        };
        columns.push(end);
        (text, columns)
    }
}

impl Frame {
    /// The screen's text, trailing spaces gone.
    pub(crate) fn text(&self) -> String {
        let lines: Vec<String> = self
            .rows
            .iter()
            .map(|row| row.plain().0.trim_end().to_string())
            .collect();
        lines.join("\n").trim_end().to_string()
    }
}

/// The screen as it shows now, scrolled back or not, with `found` lit and match `current` stronger.
pub(crate) fn frame<T: EventListener>(
    term: &Term<T>,
    ink: &Ink,
    found: &[Match],
    current: Option<usize>,
) -> Frame {
    let content = term.renderable_content();
    let offset = content.display_offset as i32;
    let mut rows = vec![Row::default(); term.screen_lines()];
    let mut lit: Vec<(usize, Range<usize>, Lit)> = Vec::new();
    let mut hyperlinks: Vec<(usize, usize, Hyperlink)> = Vec::new();
    let (top, bottom) = (-offset, rows.len() as i32 - 1 - offset);
    let near: Vec<(usize, &Match)> = found
        .iter()
        .enumerate()
        .filter(|(_, hit)| hit.end().line.0 >= top && hit.start().line.0 <= bottom)
        .collect();
    for indexed in content.display_iter {
        let (point, cell) = (indexed.point, indexed.cell);
        let row = (point.line.0 + offset) as usize;
        let spacer = cell
            .flags
            .intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER);
        let look = style(cell, ink, content.colors);
        let cluster = cell
            .zerowidth()
            .filter(|marks| !marks.is_empty())
            .map(|marks| {
                std::iter::once(cell.c)
                    .chain(marks.iter().copied())
                    .collect::<String>()
            });
        push(
            &mut rows[row],
            if spacer || cluster.is_some() {
                ' '
            } else {
                cell.c
            },
            look,
        );
        if cell.flags.contains(Flags::WIDE_CHAR_SPACER) {
            rows[row].spacers.push(point.column.0);
        }
        if cell.flags.contains(Flags::LEADING_WIDE_CHAR_SPACER) {
            rows[row].leading.push(point.column.0);
        }
        if let Some(cluster) = cluster {
            rows[row].clusters.push((point.column.0, cluster, look));
        }
        rows[row].wrap |= cell.flags.contains(Flags::WRAPLINE);
        if !cell.flags.contains(Flags::LEADING_WIDE_CHAR_SPACER)
            && let Some(hyperlink) = cell.hyperlink()
            && opens(hyperlink.uri())
        {
            hyperlinks.push((row, point.column.0, hyperlink));
        }
        let why = if content.selection.is_some_and(|range| range.contains(point)) {
            Some(Lit::Selected)
        } else {
            near.iter()
                .find(|(_, hit)| hit.contains(&point))
                .map(|(ix, _)| {
                    if Some(*ix) == current {
                        Lit::Current
                    } else {
                        Lit::Found
                    }
                })
        };
        if let Some(why) = why {
            light(&mut lit, row, point.column.0, why);
        }
    }
    let at = content.cursor.point.line.0 + offset;
    let shows = content.cursor.shape != CursorShape::Hidden && (0..rows.len() as i32).contains(&at);
    let cursor = shows.then_some((
        at as usize,
        content.cursor.point.column.0,
        content.cursor.shape,
    ));
    let explicit_links = explicit_links(hyperlinks);
    let above = Line(top - 1);
    let wraps_in = above >= term.topmost_line()
        && term.grid()[above][term.last_column()]
            .flags
            .contains(Flags::WRAPLINE);
    Frame {
        rows,
        lit,
        cursor,
        explicit_links,
        wraps_in,
    }
}

impl Frame {
    pub(crate) fn automatic_link_at(
        &self,
        row: usize,
        column: usize,
    ) -> Option<(Range<usize>, Target)> {
        if row >= self.rows.len() {
            return None;
        }
        let mut start = row;
        while start > 0 && self.rows[start - 1].wrap {
            start -= 1;
        }
        let mut end = row + 1;
        while end < self.rows.len() && self.rows[end - 1].wrap {
            end += 1;
        }
        let cut = start == 0 && self.wraps_in;
        automatic_links(&self.rows[start..end], start, cut, &self.explicit_links)
            .into_iter()
            .find(|link| link.row == row && link.columns.contains(&column))
            .map(|link| (link.columns, link.target))
    }
}

/// Whether an OSC 8 target has a scheme a typed URL can have; another, such as a protocol handler's, links nothing.
fn opens(uri: &str) -> bool {
    let scheme = uri.split_once("://").map_or("", |(scheme, _)| scheme);
    ["http", "https", "file"]
        .iter()
        .any(|allowed| scheme.eq_ignore_ascii_case(allowed))
}

fn explicit_links(mut cells: Vec<(usize, usize, Hyperlink)>) -> Vec<LinkSegment> {
    cells.sort_by_key(|(row, column, _)| (*row, *column));
    let mut links: Vec<LinkSegment> = Vec::new();
    let mut last: Option<(usize, usize, Hyperlink)> = None;
    for (row, column, hyperlink) in cells {
        let joined = last
            .as_ref()
            .is_some_and(|(last_row, last_end, last_link)| {
                *last_row == row && *last_end == column && *last_link == hyperlink
            });
        if joined {
            if let Some(last) = links.last_mut() {
                last.columns.end += 1;
            }
            last = Some((row, column + 1, hyperlink));
            continue;
        }
        links.push(LinkSegment {
            row,
            columns: column..column + 1,
            target: Target::Url(hyperlink.uri().into()),
        });
        last = Some((row, column + 1, hyperlink));
    }
    links
}

fn mask_explicit(row: usize, text: &str, columns: &[usize], explicit: &[LinkSegment]) -> String {
    if !explicit.iter().any(|link| link.row == row) {
        return text.to_string();
    }
    let mut masked = String::with_capacity(text.len());
    for (index, ch) in text.chars().enumerate() {
        let column = columns[index];
        if explicit
            .iter()
            .any(|link| link.row == row && link.columns.contains(&column))
        {
            masked.push(' ');
        } else {
            masked.push(ch);
        }
    }
    masked
}

/// Text past the view's edge that would lengthen a link or make it another: a word, a line number, a file, or the start of a URL's scheme.
const MORE: [&str; 12] = [
    "x", "0", "x/x.x", "h", "ht", "htt", "http", "https", "f", "fi", "fil", "file",
];

/// Links found in `rows`, which start at `row_start`; with `cut`, the first row starts mid-line above the view.
fn automatic_links(
    rows: &[Row],
    row_start: usize,
    cut: bool,
    explicit: &[LinkSegment],
) -> Vec<LinkSegment> {
    let mut found = Vec::new();
    let mut start = 0;
    while start < rows.len() {
        let mut end = start + 1;
        while end < rows.len() && rows[end - 1].wrap {
            end += 1;
        }
        let mut joined = String::new();
        let mut pieces: Vec<(usize, usize, String, Vec<usize>)> = Vec::new();
        for (row_offset, row) in rows[start..end].iter().enumerate() {
            let (text, columns) = row.link_plain();
            let row_index = row_start + start + row_offset;
            let text = mask_explicit(row_index, &text, &columns, explicit);
            let offset = joined.len();
            joined.push_str(&text);
            pieces.push((row_index, offset, text, columns));
        }
        // A line the view cuts may hold more of a link than it shows; a link that text past the edge could change is not offered.
        let (above, below) = (start == 0 && cut, rows[end - 1].wrap);
        let whole = |(range, target): &(Range<usize>, Target)| {
            MORE.iter().all(|more| {
                let shifted = range.start + more.len()..range.end + more.len();
                let stays = |text: String, range: Range<usize>| {
                    links(&text).contains(&(range, target.clone()))
                };
                (!above || stays(format!("{more}{joined}"), shifted))
                    && (!below || stays(format!("{joined}{more}"), range.clone()))
            })
        };
        for (range, target) in links(&joined).into_iter().filter(whole) {
            for (row, offset, text, columns) in &pieces {
                let lo = range.start.max(*offset);
                let hi = range.end.min(*offset + text.len());
                if lo >= hi {
                    continue;
                }
                let start_col = columns[text[..lo - *offset].chars().count()];
                let end_col = columns[text[..hi - *offset].chars().count()];
                found.push(LinkSegment {
                    row: *row,
                    columns: start_col..end_col,
                    target: target.clone(),
                });
            }
        }
        start = end;
    }
    found
}

fn push(row: &mut Row, ch: char, style: Style) {
    let len = ch.len_utf8();
    row.text.push(ch);
    match row.runs.last_mut() {
        Some((bytes, last)) if *last == style => *bytes += len,
        _ => row.runs.push((len, style)),
    }
}

fn light(lit: &mut Vec<(usize, Range<usize>, Lit)>, row: usize, column: usize, why: Lit) {
    match lit.last_mut() {
        Some((at, columns, last)) if *at == row && columns.end == column && *last == why => {
            columns.end += 1
        }
        _ => lit.push((row, column..column + 1, why)),
    }
}

fn style(cell: &Cell, ink: &Ink, set: &Colors) -> Style {
    let flags = cell.flags;
    let (mut fg, mut bg) = (ink.resolve(cell.fg, set), ink.resolve(cell.bg, set));
    if flags.contains(Flags::INVERSE) {
        std::mem::swap(&mut fg, &mut bg);
    }
    if flags.contains(Flags::DIM) {
        fg = fg.opacity(0.7);
    }
    if flags.contains(Flags::HIDDEN) {
        fg = bg;
    }
    Style {
        fg,
        bg: (bg != ink.bg).then_some(bg),
        bold: flags.contains(Flags::BOLD),
        italic: flags.contains(Flags::ITALIC),
        underline: flags.intersects(Flags::ALL_UNDERLINES),
        strike: flags.contains(Flags::STRIKEOUT),
    }
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::{
        event::VoidListener,
        term::{Config, test::TermSize},
        vte::ansi::Processor,
    };
    use gpui::{black, white};

    use super::*;

    fn replayed(bytes: &[u8]) -> Term<VoidListener> {
        let mut term = Term::new(Config::default(), &TermSize::new(12, 3), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, bytes);
        term
    }

    fn ink() -> Ink {
        let mut ansi = [black(); 16];
        ansi[1] = gpui::red();
        Ink {
            ansi,
            fg: black(),
            bg: white(),
        }
    }

    #[test]
    fn combining_marks_stay_on_their_cell() {
        let term = replayed("e\u{301}x".as_bytes());
        let shown = frame(&term, &ink(), &[], None);
        assert_eq!(shown.text(), "e\u{301}x");
        assert_eq!(
            &shown.rows[0].text[..2],
            " x",
            "the cluster's cell keeps its column"
        );
        assert_eq!(shown.rows[0].clusters[0].1, "e\u{301}");
    }

    #[test]
    fn cells_join_into_runs_of_one_style() {
        let term = replayed(b"\x1b[31mred\x1b[0m ok\r\n\x1b[7minv\x1b[0m");
        let shown = frame(&term, &ink(), &[], None);
        assert_eq!(shown.text(), "red ok\ninv");
        let (bytes, red) = shown.rows[0].runs[0];
        assert_eq!((bytes, red.fg, red.bg), (3, gpui::red(), None));
        let (_, inverse) = shown.rows[1].runs[0];
        assert_eq!(
            (inverse.fg, inverse.bg),
            (white(), Some(black())),
            "inverse swaps"
        );
        assert_eq!(shown.cursor, Some((1, 3, CursorShape::Block)));
    }

    #[test]
    fn a_wide_char_keeps_the_columns_after_it() {
        let term = replayed("中a".as_bytes());
        let shown = frame(&term, &ink(), &[], None);
        assert_eq!(
            shown.rows[0].text.chars().take(3).collect::<String>(),
            "中 a"
        );
        assert_eq!(shown.text(), "中a", "the empty column is no character");
    }

    #[test]
    fn a_path_a_line_or_file_past_the_edge_could_lengthen_is_not_offered() {
        use alacritty_terminal::grid::Scroll;
        for (cut, rest) in [("go src/a.rs:", "12"), ("go  dir/a.b/", "c.rs")] {
            let mut term = replayed(format!("y\r\ny\r\n{cut}{rest}\r\nx\r\nx\r\nx").as_bytes());
            term.scroll_display(Scroll::Delta(4));
            let shown = frame(&term, &ink(), &[], None);
            assert_eq!(shown.rows[2].text, cut);
            assert_eq!(shown.automatic_link_at(2, 6), None, "{cut}{rest}");
        }
    }

    #[test]
    fn a_url_whose_scheme_starts_above_the_view_is_not_offered_as_a_path() {
        use alacritty_terminal::grid::Scroll;
        for (above, shown) in [
            ("h", "ttp://e.dev"),
            ("htt", "p://e.dev/a"),
            ("fi", "le://e.dev"),
        ] {
            let pad = "x".repeat(12 - above.len());
            let line = format!("{pad}{above}{shown}/a.rs");
            let mut term = replayed(format!("{line}\r\nx\r\nx\r\nx").as_bytes());
            let rows = line.len().div_ceil(12);
            term.scroll_display(Scroll::Delta(rows as i32 + 2 - 3));
            let shown_frame = frame(&term, &ink(), &[], None);
            assert!(shown_frame.rows[0].text.starts_with(shown), "{line}");
            let offered = (0..12).find_map(|column| shown_frame.automatic_link_at(0, column));
            assert_eq!(offered, None, "{line}");
        }
    }
}
