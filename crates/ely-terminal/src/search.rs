use alacritty_terminal::{
    event::EventListener,
    grid::Dimensions,
    index::{Column, Direction, Line, Point},
    term::{
        Term, TermDamage,
        search::{Match, RegexIter, RegexSearch},
    },
};
use gpui::Context;

use super::view::Terminal;
use crate::editor::FindOptions;

/// A find's matches over the scrollback and the screen, and the one stepped to.
#[derive(Default)]
pub(crate) struct Search {
    all: Vec<Match>,
    current: Option<usize>,
    /// The matches among the rows in view, found by a draw since the last full search.
    shown: Option<Vec<Match>>,
    /// The query's compiled pattern, while a find is open.
    regex: Option<RegexSearch>,
    /// The grid changed since the matches were found.
    dirty: bool,
    /// A line moved since then, so no match keeps its place.
    moved: bool,
}

impl Search {
    /// The matches to paint, and the current one among them.
    pub(crate) fn visible(&self) -> (&[Match], Option<usize>) {
        let Some(shown) = &self.shown else {
            return (&self.all, self.current);
        };
        let current =
            (self.current).and_then(|at| shown.iter().position(|found| *found == self.all[at]));
        (shown, current)
    }

    /// Notes that the grid changed, and whether its lines moved, for the next draw or step to find again.
    pub(crate) fn stale(&mut self, moved: bool) {
        self.dirty = true;
        self.moved |= moved;
    }
}

/// Scrolls the view alone: a line move still pending is kept, and the view's own move is not one.
pub(crate) fn scroll_view<T: EventListener>(
    search: &mut Search,
    term: &mut Term<T>,
    scroll: impl FnOnce(&mut Term<T>),
) {
    search.moved |= matches!(term.damage(), TermDamage::Full);
    scroll(term);
    term.reset_damage();
    // Other rows come into view, for the next draw to search.
    search.dirty = true;
}

/// `query` under `options` as the grid's search reads it; word edges are ASCII, which its lazy DFA needs.
fn pattern(query: &str, options: FindOptions) -> String {
    let body = if options.regex {
        query.to_string()
    } else {
        regex::escape(query)
    };
    let body = if options.word {
        format!(r"(?-u:\b)(?:{body})(?-u:\b)")
    } else {
        body
    };
    let case = if options.case { "(?-i)" } else { "(?i)" };
    format!("{case}{body}")
}

/// Every match of `regex` from the oldest line to the newest.
fn search_all<T>(term: &Term<T>, regex: &mut RegexSearch) -> Vec<Match> {
    let start = Point::new(term.topmost_line(), Column(0));
    let end = Point::new(term.bottommost_line(), term.last_column());
    RegexIter::new(start, end, Direction::Right, term, regex).collect()
}

impl Terminal {
    /// Finds `query` across the scrollback and screen and steps to the newest match; keeps the compiled pattern so draws refresh visible matches and `step` rescans the full grid, or returns a bad-pattern error.
    pub fn find(
        &mut self,
        query: &str,
        options: FindOptions,
        cx: &mut Context<Self>,
    ) -> Result<usize, String> {
        let mut regex = (!query.is_empty())
            .then(|| RegexSearch::new(&pattern(query, options)))
            .transpose()
            .map_err(|error| error.to_string())?;
        let all = {
            let mut term = self.term.lock();
            let all = regex
                .as_mut()
                .map_or_else(Vec::new, |regex| search_all(&term, regex));
            term.reset_damage();
            all
        };
        log::debug!("terminal: {} matches of {query:?}", all.len());
        self.search = Search {
            current: all.len().checked_sub(1),
            all,
            shown: None,
            regex,
            dirty: false,
            moved: false,
        };
        self.reveal(cx);
        Ok(self.search.all.len())
    }

    /// Rescans the full grid (including new program output), then steps to the next or previous match wrapping at the ends, or to the newest when none is current.
    pub fn step(&mut self, forward: bool, cx: &mut Context<Self>) {
        self.search_again();
        let count = self.search.all.len();
        if count == 0 {
            return;
        }
        self.search.current = Some(match self.search.current {
            None => count - 1,
            Some(at) if forward => (at + 1) % count,
            Some(at) => (at + count - 1) % count,
        });
        self.reveal(cx);
    }

    /// Match count and current match index from the last `find` or `step`; a draw drops current to `None` and notifies when grid lines moved since the last search.
    pub fn matches(&self) -> (usize, Option<usize>) {
        (self.search.all.len(), self.search.current)
    }

    /// Clears the active find query, matches, and current match, and redraws the grid.
    pub fn clear_search(&mut self, cx: &mut Context<Self>) {
        self.search = Search::default();
        cx.notify();
    }

    /// Finds the open query again in the rows in view once the grid changed, for a draw; a line moved since the last search drops the current match. Says whether it dropped.
    pub(crate) fn search_shown(&mut self) -> bool {
        let Some(regex) = self.search.regex.as_mut() else {
            return false;
        };
        if !std::mem::take(&mut self.search.dirty) {
            return false;
        }
        let shown = {
            let mut term = self.term.lock();
            self.search.moved |= matches!(term.damage(), TermDamage::Full);
            term.reset_damage();
            let top = -(term.grid().display_offset() as i32);
            let start = Point::new(Line(top), Column(0));
            let end = Point::new(
                Line(top + term.screen_lines() as i32 - 1),
                term.last_column(),
            );
            RegexIter::new(start, end, Direction::Right, &term, regex).collect()
        };
        self.search.shown = Some(shown);
        let dropped = std::mem::take(&mut self.search.moved) && self.search.current.is_some();
        if dropped {
            self.search.current = None;
        }
        dropped
    }

    /// Finds the open query again over the whole grid as it is now, output not yet announced included; the current match stays only while no line moved.
    fn search_again(&mut self) {
        let Some(regex) = self.search.regex.as_mut() else {
            return;
        };
        let all = {
            let mut term = self.term.lock();
            self.search.moved |= matches!(term.damage(), TermDamage::Full);
            term.reset_damage();
            search_all(&term, regex)
        };
        let moved = std::mem::take(&mut self.search.moved);
        let was = self.search.current.map(|at| self.search.all[at].clone());
        self.search.current = was
            .filter(|_| !moved)
            .and_then(|was| all.iter().position(|found| *found == was));
        self.search.all = all;
        self.search.shown = None;
        self.search.dirty = false;
    }

    fn reveal(&mut self, cx: &mut Context<Self>) {
        if let Some(at) = self.search.current {
            let start = *self.search.all[at].start();
            let mut term = self.term.lock();
            scroll_view(&mut self.search, &mut term, |term| {
                term.scroll_to_point(start)
            });
        }
        self.hovered = None;
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::term::test::mock_term;

    use super::*;

    #[test]
    fn find_takes_case_words_and_patterns() {
        let term = mock_term("one two One\r\nthree phone one");
        let count = |query: &str, options: FindOptions| {
            RegexSearch::new(&pattern(query, options))
                .map(|mut regex| search_all(&term, &mut regex).len())
                .map_err(|error| error.to_string())
        };
        assert_eq!(count("one", FindOptions::default()), Ok(4));
        let case = FindOptions {
            case: true,
            ..FindOptions::default()
        };
        assert_eq!(count("One", case), Ok(1));
        let word = FindOptions {
            word: true,
            ..FindOptions::default()
        };
        assert_eq!(count("one", word), Ok(3), "phone holds no whole word");
        let regex = FindOptions {
            regex: true,
            ..FindOptions::default()
        };
        assert_eq!(count("t[wh]", regex), Ok(2));
        assert!(count("(", regex).is_err());
    }
}
