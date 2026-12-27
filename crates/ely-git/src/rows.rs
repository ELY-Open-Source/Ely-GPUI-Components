//! The rows a diff viewer draws, and their colors.

use std::ops::Range;

use gpui::{App, FontStyle, HighlightStyle, Hsla, SharedString, StrikethroughStyle, StyledText};

use super::{
    diff::{DiffLine, LineKind, Stretch, pair_places},
    viewer::{DiffHighlighter, DiffLayout, DiffSide, FindSpan},
};
use crate::{
    editor::{code_colors_with, stack},
    forms::Syntax,
    theme::{ActiveTheme, Palette},
};

/// A line's place: its stretch, then its line there.
pub type Place = (usize, usize);

/// A folded stretch: its place, how many lines it holds, and whether they show.
#[derive(Clone, Copy)]
pub(super) struct Fold {
    pub stretch: usize,
    pub count: usize,
    pub expanded: bool,
}

/// A row as the viewer draws it.
#[derive(Clone)]
pub(super) enum Shown {
    /// A hunk's header and its place among the stretches.
    Header(usize, SharedString),
    Line(Place, DiffLine),
    Pair(Option<(Place, DiffLine)>, Option<(Place, DiffLine)>),
    /// A "no newline" note drawn after a line without a line end: old side, new side.
    Note {
        old: bool,
        new: bool,
    },
    /// A folded stretch, kept above its lines while they show.
    Fold(Fold),
}

/// What the viewer draws: its layout, folds and display rows.
pub(super) struct ShownOptions<'a> {
    pub layout: DiffLayout,
    pub open: &'a [usize],
    /// Keeps the row of a stretch shown in full, so it can fold again.
    pub closable: bool,
    pub notes: bool,
    /// Fold rows and their controls; off expands every folded stretch.
    pub folds: bool,
    pub headers: bool,
}

/// The rows of `stretches`, in reading order.
pub(super) fn shown(stretches: &[Stretch], view: ShownOptions<'_>) -> Vec<Shown> {
    let mut rows = Vec::new();
    for (ix, stretch) in stretches.iter().enumerate() {
        match stretch {
            Stretch::Hunk { header, lines } => {
                if view.headers {
                    rows.push(Shown::Header(ix, header.clone()));
                }
                let at = |line: usize| ((ix, line), lines[line].clone());
                match view.layout {
                    DiffLayout::Unified => rows.extend((0..lines.len()).map(|line| {
                        let (place, line) = at(line);
                        Shown::Line(place, line)
                    })),
                    DiffLayout::Split => rows.extend(
                        pair_places(lines)
                            .into_iter()
                            .map(|(left, right)| Shown::Pair(left.map(at), right.map(at))),
                    ),
                }
            }
            Stretch::Folded(lines) => {
                // Without controls every stretch reads as open, so no context hides.
                let expanded = view.open.contains(&ix) || !view.folds;
                if view.folds && (!expanded || view.closable) {
                    rows.push(Shown::Fold(Fold {
                        stretch: ix,
                        count: lines.len(),
                        expanded: view.open.contains(&ix),
                    }));
                }
                if expanded {
                    unchanged_rows(&mut rows, ix, lines, view.layout);
                }
            }
        }
    }
    if !view.notes {
        return rows;
    }
    // A line that ended without a line end is said after it.
    let mut noted = Vec::with_capacity(rows.len());
    for row in rows {
        let (old, new) = match &row {
            Shown::Line(_, line) => (line.no_newline, false),
            Shown::Pair(left, right) => (
                left.as_ref().is_some_and(|(_, line)| line.no_newline),
                right.as_ref().is_some_and(|(_, line)| line.no_newline),
            ),
            _ => (false, false),
        };
        noted.push(row);
        if old || new {
            noted.push(Shown::Note { old, new });
        }
    }
    noted
}

/// First visible row of every changed hunk among the viewer's rows.
pub(super) fn change_rows(rows: &[Shown], stretches: &[Stretch]) -> Vec<usize> {
    let mut starts = Vec::new();
    let mut last = None;
    for (row, shown) in rows.iter().enumerate() {
        let stretch = match shown {
            Shown::Line((stretch, _), _) => *stretch,
            Shown::Pair(left, right) => match left.as_ref().or(right.as_ref()) {
                Some((place, _)) => place.0,
                None => continue,
            },
            _ => continue,
        };
        if last == Some(stretch) {
            continue;
        }
        if matches!(stretches.get(stretch), Some(Stretch::Hunk { .. })) {
            starts.push(row);
        }
        last = Some(stretch);
    }
    starts
}

fn unchanged_rows(rows: &mut Vec<Shown>, stretch: usize, lines: &[DiffLine], layout: DiffLayout) {
    rows.extend(lines.iter().enumerate().map(|(at, line)| {
        let place = (stretch, at);
        match layout {
            DiffLayout::Unified => Shown::Line(place, line.clone()),
            DiffLayout::Split => {
                Shown::Pair(Some((place, line.clone())), Some((place, line.clone())))
            }
        }
    }));
}

/// The wash behind a line, and behind its changed words.
pub(super) fn washes(kind: LineKind, colors: &Palette) -> (Option<Hsla>, Hsla) {
    match kind {
        LineKind::Same => (None, colors.hover),
        LineKind::Added => (
            Some(colors.success.opacity(0.08)),
            colors.success.opacity(0.25),
        ),
        LineKind::Removed => (
            Some(colors.danger.opacity(0.08)),
            colors.danger.opacity(0.25),
        ),
    }
}

/// A line's host colors, or its syntax colors; none for prose.
pub(super) fn colors_of(
    text: &str,
    syntax: Option<&Syntax>,
    highlighter: Option<&DiffHighlighter>,
    cx: &App,
) -> Vec<(Range<usize>, HighlightStyle)> {
    let Some(highlighter) = highlighter else {
        return syntax.map_or_else(Vec::new, |syntax| code_colors_with(text, syntax, cx));
    };
    let thickness = cx.theme().underline_thickness();
    highlighter(text, cx)
        .into_iter()
        .filter(|(range, _)| fits(text, range, "host highlight"))
        .map(|(range, highlight)| {
            let style = HighlightStyle {
                color: Some(highlight.color),
                background_color: highlight.background,
                font_weight: highlight.weight,
                font_style: highlight.italic.then_some(FontStyle::Italic),
                strikethrough: highlight.strike.then_some(StrikethroughStyle {
                    thickness,
                    color: Some(highlight.color),
                }),
                ..HighlightStyle::default()
            };
            (range, style)
        })
        .collect()
}

/// A line colored as its file reads, changed words washed.
pub(super) fn code(
    line: &DiffLine,
    colors: &Palette,
    syntax: Option<&Syntax>,
    highlighter: Option<&DiffHighlighter>,
    selection: Range<usize>,
    find: (&[FindSpan], Option<DiffSide>),
    cx: &App,
) -> StyledText {
    let styles = styles(
        line,
        colors,
        colors_of(&line.text, syntax, highlighter, cx),
        selection,
        find,
    );
    StyledText::new(line.text.clone()).with_highlights(styles)
}

/// A line's highlights, each layer over the one before: syntax, changed words, hits, the current hit, the selection.
fn styles(
    line: &DiffLine,
    colors: &Palette,
    syntax: Vec<(Range<usize>, HighlightStyle)>,
    selection: Range<usize>,
    (find, pane): (&[FindSpan], Option<DiffSide>),
) -> Vec<(Range<usize>, HighlightStyle)> {
    let wash = |range: Range<usize>, color: Hsla| {
        let style = HighlightStyle {
            background_color: Some(color),
            ..HighlightStyle::default()
        };
        (range, style)
    };
    let (_, word) = washes(line.kind, colors);
    let mut styles = syntax;
    let words = line
        .words
        .iter()
        .filter(|range| fits(&line.text, range, "changed words"));
    styles.extend(words.map(|range| wash(range.clone(), word)));
    let hits: Vec<&FindSpan> = find
        .iter()
        .filter(|span| pane.is_none_or(|pane| pane == span.side))
        .filter(|span| match span.side {
            DiffSide::Old => line.old == Some(span.line),
            DiffSide::New => line.new == Some(span.line),
        })
        .filter(|span| fits(&line.text, &span.range, "find span"))
        .collect();
    for current in [false, true] {
        let tone = if current { 0.45 } else { 0.22 };
        let layer = hits.iter().filter(|span| span.current == current);
        styles.extend(layer.map(|span| wash(span.range.clone(), colors.warning.opacity(tone))));
    }
    if !selection.is_empty() {
        styles.push(wash(selection, colors.selection));
    }
    stack(styles)
}

/// Whether a range a host gave lies in order on the line's character boundaries; an error names it if not.
fn fits(text: &str, range: &Range<usize>, what: &'static str) -> bool {
    let fits = range.start <= range.end
        && text.is_char_boundary(range.start)
        && text.is_char_boundary(range.end);
    if !fits {
        crate::error!(
            "diff viewer: {} {:?} does not fit its {} byte line; it is not washed",
            what,
            range,
            text.len()
        );
    }
    fits
}

/// A line as assistive tech reads it: number, change, text.
pub(super) fn spoken(line: &DiffLine) -> SharedString {
    let (number, sign) = match line.kind {
        LineKind::Same => (line.new, ""),
        LineKind::Added => (line.new, "+ "),
        LineKind::Removed => (line.old, "− "),
    };
    let number = number.map_or_else(String::new, |n| format!("{n} "));
    format!("{number}{sign}{}", line.text).into()
}

#[cfg(test)]
mod tests {
    #[gpui::test]
    fn the_current_hit_and_the_selection_stay_on_top(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::init_for_tests(cx);
            let colors = &crate::theme::ActiveTheme::theme(cx).colors;
            let line = super::DiffLine {
                kind: super::LineKind::Added,
                old: None,
                new: Some(1),
                text: "abcdefgh".into(),
                no_newline: false,
                words: vec![0..3, 3..6],
            };
            let hit = |range, current| super::FindSpan {
                side: super::DiffSide::New,
                line: 1,
                range,
                current,
            };
            let spans = [hit(0..6, true), hit(2..4, false)];
            let styles = super::styles(&line, colors, Vec::new(), 4..5, (&spans, None));
            let current = colors.warning.opacity(0.45);
            let shown: Vec<_> = (styles.iter())
                .map(|(range, style)| (range.clone(), style.background_color))
                .collect();
            let expected = [
                (0..2, Some(current)),
                (2..3, Some(current)),
                (3..4, Some(current)),
                (4..5, Some(colors.selection)),
                (5..6, Some(current)),
            ];
            assert_eq!(shown, expected);
        });
    }

    #[gpui::test]
    fn a_host_highlighter_keeps_its_style_fields(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::init_for_tests(cx);
            let color = gpui::hsla(0.31, 1.0, 0.5, 1.0);
            let background = gpui::hsla(0.67, 1.0, 0.5, 1.0);
            let thickness = crate::theme::ActiveTheme::theme(cx).underline_thickness();
            let highlighter: crate::DiffHighlighter = std::rc::Rc::new(move |line, _| {
                let range = 0..line.len();
                vec![(
                    range,
                    crate::forms::Highlight {
                        color,
                        background: Some(background),
                        weight: Some(gpui::FontWeight::BOLD),
                        italic: true,
                        strike: true,
                    },
                )]
            });
            let styles = super::colors_of(
                "return 42",
                crate::forms::syntax_of("main.rs"),
                Some(&highlighter),
                cx,
            );
            assert_eq!(
                styles,
                [(
                    0..9,
                    gpui::HighlightStyle {
                        color: Some(color),
                        background_color: Some(background),
                        font_weight: Some(gpui::FontWeight::BOLD),
                        font_style: Some(gpui::FontStyle::Italic),
                        strikethrough: Some(gpui::StrikethroughStyle {
                            thickness,
                            color: Some(color),
                        }),
                        ..gpui::HighlightStyle::default()
                    }
                )]
            );
        });
    }

    #[gpui::test]
    fn a_host_span_off_the_line_is_dropped(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::init_for_tests(cx);
            let color = gpui::hsla(0.31, 1.0, 0.5, 1.0);
            let highlighter: crate::DiffHighlighter = std::rc::Rc::new(move |line, _| {
                let reversed = std::ops::Range { start: 4, end: 2 };
                [0..line.len() + 5, reversed, 1..2, 0..2]
                    .into_iter()
                    .map(|range| (range, crate::forms::Highlight::new(color)))
                    .collect()
            });
            let styles = super::colors_of("é = 1", None, Some(&highlighter), cx);
            let ranges: Vec<_> = styles.into_iter().map(|(range, _)| range).collect();
            assert_eq!(ranges, vec![std::ops::Range { start: 0, end: 2 }]);
        });
    }

    #[gpui::test]
    fn each_file_colors_as_its_kind_reads(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::init_for_tests(cx);
            let syntax = crate::theme::ActiveTheme::theme(cx).colors.syntax.clone();
            let color = |text: &str, path: &str, cx: &gpui::App| {
                let syntax = crate::forms::syntax_of(path);
                super::colors_of(text, syntax, None, cx)
                    .into_iter()
                    .map(|(range, style)| (range, style.color))
                    .collect::<Vec<_>>()
            };
            for path in [
                "docs/README.md",
                "notes.MARKDOWN",
                "LICENSE",
                "a/b.txt",
                "data.csv",
            ] {
                assert!(
                    color("# return 42", path, cx).is_empty(),
                    "{path} reads plain"
                );
            }
            for path in [
                "script.py",
                "config.toml",
                "run.sh",
                ".gitignore",
                "Makefile",
                "CMakeLists.txt",
                "build.cmake",
            ] {
                assert_eq!(
                    color("# return 42", path, cx),
                    [(0..11, Some(syntax.comment))],
                    "{path}"
                );
            }
            assert_eq!(
                color("-- return 42", "q.sql", cx),
                [(0..12, Some(syntax.comment))]
            );
            let rust = color("return 42 // done", "src/main.rs", cx);
            assert_eq!(rust[0], (0..6, Some(syntax.keyword)), "{rust:?}");
            assert_eq!(rust.last(), Some(&(10..17, Some(syntax.comment))));
            // Each language's own words.
            let python = color("assert ready and True", "a.py", cx);
            assert_eq!(
                [python[0].1, python[2].1, python[3].1],
                [
                    Some(syntax.keyword),
                    Some(syntax.keyword),
                    Some(syntax.constant)
                ]
            );
            assert_ne!(
                color("return = 42", "config.toml", cx)[0].1,
                Some(syntax.keyword),
                "a TOML key"
            );
            // Words belong to their own language.
            assert_ne!(
                color("let from = 42;", "main.rs", cx)[1].1,
                Some(syntax.keyword),
                "Rust's from"
            );
            assert_eq!(
                color("def hello", "a.rb", cx)[0].1,
                Some(syntax.keyword),
                "Ruby's def"
            );
            assert_eq!(
                color("-- return 42", "Main.hs", cx),
                [(0..12, Some(syntax.comment))]
            );
            assert_eq!(
                color("% return 42", "main.erl", cx),
                [(0..11, Some(syntax.comment))]
            );
            // A comment may follow code at once outside Shell.
            assert_eq!(
                color("answer = 42# return 99", "config.toml", cx).last(),
                Some(&(11..22, Some(syntax.comment)))
            );
            assert_eq!(
                color("set(x 1)# return 42", "CMakeLists.txt", cx).last(),
                Some(&(8..19, Some(syntax.comment)))
            );
            // Shell comments start words only.
            let shell = color("echo foo#bar 42", "run.sh", cx);
            assert!(
                shell.iter().all(|(_, c)| *c != Some(syntax.comment)),
                "{shell:?}"
            );
            assert_eq!(
                color("echo x # note", "run.sh", cx).last(),
                Some(&(7..13, Some(syntax.comment)))
            );
            // An operator ends a Shell word too.
            for line in [
                "echo x;# return 42",
                "echo x&# return 42",
                "(echo x)# return 4",
                "(echo $(a))# return 4",
                "(case a in a) echo y;; esac)# return 4",
                "case a in a)# return 42",
                r"echo x\\;# return 4",
            ] {
                assert_eq!(
                    color(line, "run.sh", cx).last(),
                    Some(&(
                        line.find('#').expect("a mark")..line.len(),
                        Some(syntax.comment)
                    )),
                    "{line}"
                );
            }
            // Escaped, quoted or in a word, it does not.
            for line in [
                r"echo x\;# return 42",
                r"echo x\&# return 42",
                r"echo x\ # return 42",
                r"echo x\\\;# return 42",
                r##"echo "a;"# return 42"##,
                "echo 1 $(echo a)# return 42",
                "echo 2 $((1+2))# return 42",
                "cat <(echo 4 p)# return 42",
                "tee >(cat)# return 42",
                "echo 5 $(case a in a) echo y;; esac)# return 42",
                "echo 6 $(case a in (a) echo y;; esac)# return 42",
                "echo 7 $(case a in a) case b in b) echo z;; esac;; esac)# return 42",
                "echo 8 $(case a in @(a|b)) echo y;; esac)# return 42",
                "echo 9 $(if true; then case a in a) echo y;& b) echo w;; esac; fi)# return 42",
                "echo 10 $(echo case)# return 42",
                "echo A $(case case in a) echo n;; case) echo y;; esac)# return 42",
                "echo B $(case case in b|case) echo y;; esac)# return 42",
                "echo C $(case case in (case) echo y;; esac)# return 42",
                "echo D $(case a in a) if true; then echo y; fi esac)# return 42",
                "echo E $(case a in a) { echo y; } esac)# return 42",
                "echo F $(case a in a) for i in 1; do echo $i; done esac)# return 42",
                "echo G $(case a in x-esac) echo n;; a) echo y;; esac)# return 42",
                "echo H $(case a in a) echo done esac;; esac)# return 42",
                "echo I $(case case in @(case|foo)) echo y;; esac)# return 42",
                "echo J $(case esac in (esac) echo y;; esac)# return 42",
                "echo K $(case esac in foo|esac) echo y;; esac)# return 42",
                "echo M $(case a in @(b|(c))) echo n;; a) echo y;; esac)# return 42",
                "echo N $(case a in a) echo y;;\nesac)# return 42",
                "echo O $(case a in esac)# return 42",
                "echo Q $(case a in @(b)|esac) echo n;; a) echo y;; esac)# return 42",
                "echo R $(case esac in 1|esac) echo y;; esac)# return 42",
                r#"echo S $(case esac in "foo"|esac) echo y;; esac)# return 42"#,
                "echo T $(case esac in x-a|esac) echo y;; esac)# return 42",
                "echo U $(case esac in ?|esac) echo y;; esac)# return 42",
                r"echo \(x\)# return 42",
            ] {
                let shell = color(line, "run.sh", cx);
                assert!(
                    shell.iter().all(|(_, c)| *c != Some(syntax.comment)),
                    "{line}: {shell:?}"
                );
            }
            // A comment before `esac` leaves it the keyword.
            for line in [
                "echo V $(case a in # c\nesac)# return 42",
                "echo W $(case a in a) echo y;;& # c\n esac)# return 42",
                "echo X $(case a in \\\nesac)# return 42",
                "echo Y $(case a in a) echo y;; \\\nesac)# return 42",
                "echo Z $(case a in a) echo y;;& \\\n# c\nesac)# return 42",
            ] {
                let tail = line.rfind('#').expect("a mark");
                let shell = color(line, "run.sh", cx);
                assert!(
                    shell
                        .iter()
                        .all(|(r, c)| !r.contains(&tail) || *c != Some(syntax.comment)),
                    "{line}: {shell:?}"
                );
            }
            let yaml = color("key: a;# b", "c.yaml", cx);
            assert!(
                yaml.iter().all(|(_, c)| *c != Some(syntax.comment)),
                "YAML wants a space: {yaml:?}"
            );
        });
    }

    #[test]
    fn a_viewer_reads_its_file_once_built() {
        let viewer = |path: &str| {
            super::super::viewer::DiffViewer::new("d", path.to_string(), "a\n", "b\n").syntax
        };
        assert_eq!(viewer("notes.md"), None);
        assert_eq!(viewer("a.py"), crate::forms::syntax_of("a.py"));
        assert_eq!(
            viewer("CMakeLists.txt"),
            crate::forms::syntax_of("Makefile")
        );
    }

    #[test]
    fn a_line_speaks_its_number_change_and_text() {
        let stretches = super::super::diff::diff("a\nb\n", "a\nc\n", 1);
        let super::Stretch::Hunk { lines, .. } = &stretches[0] else {
            panic!("a hunk")
        };
        let said: Vec<String> = lines
            .iter()
            .map(|line| super::spoken(line).to_string())
            .collect();
        assert_eq!(said, ["1 a", "2 − b", "2 + c"]);
    }
}
