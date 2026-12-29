//! Soft wrap: a long line goes on in further rows, each within the view's width.

use gpui::{
    AppContext as _, Context, Entity, Font, FontFallbacks, FontFeatures, FontStyle, FontWeight,
    IntoElement, ParentElement as _, Pixels, Render, Styled as _, TestAppContext,
    VisualTestContext, Window, px,
};

use super::{
    super::{
        CodeEditor,
        layout::{Row, Shown},
        measure::{Measured, Stop, breaks},
    },
    editor,
};
use crate::{
    decor::{GhostText, InlayHint},
    theme::{ActiveTheme, Theme},
};

struct InheritedFontHost {
    editor: Entity<CodeEditor>,
    font: Font,
}

impl Render for InheritedFontHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::div()
            .font(self.font.clone())
            .child(self.editor.clone())
    }
}

/// The shown columns each row of line 0 spans, from its start to the line's end.
fn edges(editor: &Entity<CodeEditor>, cx: &mut VisualTestContext) -> Vec<usize> {
    editor.update(cx, |editor, cx| {
        let shown = Shown::new(editor.row_text(0), editor.notes(0, cx), Vec::new())
            .with_tabs(editor.options.tab);
        let mut edges = vec![0];
        edges.extend(editor.frame.rows.iter().filter_map(|row| match row {
            Row::Wrap(0, start) => Some(*start),
            _ => None,
        }));
        edges.push(shown.text.chars().count());
        edges
    })
}

#[gpui::test]
fn each_row_of_a_wrapped_line_fits_the_view(cx: &mut TestAppContext) {
    let lines = [
        "word ".repeat(100),
        "\tif x {\ty }".repeat(50),
        "测试中文宽字符".repeat(40),
        "a".repeat(20_000),
    ];
    for text in lines {
        let (editor, cx) = editor(&text, cx);
        editor.update(cx, |editor, cx| editor.set_soft_wrap(true, cx));
        cx.run_until_parked();
        let edges = edges(&editor, cx);
        assert!(edges.len() > 2, "{:.12}: no wrap at {edges:?}", text);
        editor.update_in(cx, |editor, window, cx| {
            let width = editor.wrap_width(editor.frame.advance);
            let shown = Shown::new(editor.row_text(0), editor.notes(0, cx), Vec::new())
                .with_tabs(editor.options.tab);
            let family = cx.theme().mono_family.clone();
            let (size, advance) = (editor.metrics.size, editor.frame.advance);
            let measured = Measured::new(
                &shown,
                family,
                size,
                gpui::FontWeight::NORMAL,
                advance,
                window,
            );
            let chars: Vec<char> = shown.text.chars().collect();
            for pair in edges.windows(2) {
                assert!(pair[0] < pair[1], "{:.12}: an empty row at {pair:?}", text);
                // Whitespace at a row's end may hang past the width.
                let mut end = pair[1];
                while end > pair[0] && chars[end - 1].is_whitespace() {
                    end -= 1;
                }
                let drawn = measured.x(end) - measured.x(pair[0]);
                assert!(
                    drawn <= width,
                    "{:.12}: {pair:?} draws {drawn:?} in {width:?}",
                    text
                );
            }
        });
        if text.starts_with("word") {
            let inner = &edges[1..edges.len() - 1];
            assert!(
                inner.iter().all(|at| at % 5 == 0),
                "a word stays whole: {inner:?}"
            );
        }
    }
}

#[gpui::test]
fn off_keeps_a_long_line_on_its_one_row(cx: &mut TestAppContext) {
    let (editor, cx) = editor(&"word ".repeat(100), cx);
    cx.run_until_parked();
    let rows = |editor: &Entity<CodeEditor>, cx: &mut VisualTestContext| {
        editor.update(cx, |editor, _| editor.frame.rows.clone())
    };
    assert_eq!(rows(&editor, cx), [Row::Line(0)], "off by default");
    editor.update(cx, |editor, cx| editor.set_soft_wrap(true, cx));
    cx.run_until_parked();
    assert!(rows(&editor, cx).len() > 1, "on, the line wraps");
    editor.update(cx, |editor, cx| editor.set_soft_wrap(false, cx));
    cx.run_until_parked();
    assert_eq!(rows(&editor, cx), [Row::Line(0)], "off again, one row");
}

#[gpui::test]
fn each_row_draws_its_glyphs_where_its_carets_stand(cx: &mut TestAppContext) {
    let (editor, cx) = editor(&"ab	测cd ".repeat(300), cx);
    editor.update(cx, |editor, cx| editor.set_soft_wrap(true, cx));
    cx.run_until_parked();
    let rows = editor.update(cx, |editor, _| editor.frame.rows.clone());
    let left = |row: usize, cx: &mut VisualTestContext| {
        let selector: &'static str = Box::leak(format!("editor-text-{row}").into_boxed_str());
        cx.debug_bounds(selector).map(|bounds| bounds.origin.x)
    };
    let first = left(0, cx).expect("row 0 drawn");
    let mut checked = 0;
    for (row, at) in rows.iter().enumerate() {
        let (Row::Wrap(0, start), Some(origin)) = (at, left(row, cx)) else {
            continue;
        };
        // A caret at column c stands at the row's edge plus x(c) less x(start); glyph c, at the layout's origin plus x(c).
        let shift = editor.update_in(cx, |editor, window, cx| {
            let shown = Shown::new(
                editor.row_text(0),
                editor.notes(0, cx),
                editor.styles(0, cx),
            )
            .with_tabs(editor.options.tab);
            let family = cx.theme().mono_family.clone();
            let (size, advance) = (editor.metrics.size, editor.frame.advance);
            Measured::new(
                &shown,
                family,
                size,
                gpui::FontWeight::NORMAL,
                advance,
                window,
            )
            .x(*start)
        });
        // Origins snap to device pixels.
        let off = (origin - (first - shift)).abs();
        assert!(off < px(0.5), "row {row} from column {start}: {off:?} off");
        checked += 1;
    }
    assert!(checked > 1, "{checked} further rows drawn");
}

#[test]
fn breaks_follow_the_layout_not_one_width_per_character() {
    let stops = |xs: &[f32]| -> Vec<Stop> {
        let text = "ab	cd";
        let before = |column: usize| text.chars().nth(column.wrapping_sub(1));
        xs.iter()
            .enumerate()
            .map(|(column, x)| Stop {
                column,
                x: px(*x),
                after_space: column > 0 && before(column).is_some_and(char::is_whitespace),
            })
            .collect()
    };
    let width: Pixels = px(5.0);
    // The tab reaches its stop at 4, so "ab	cd" is 6 wide.
    assert_eq!(breaks(&stops(&[0.0, 1.0, 2.0, 4.0, 5.0, 6.0]), width), [3]);
    // Counted one advance a character, it would seem to fit.
    assert!(breaks(&stops(&[0.0, 1.0, 2.0, 3.0, 4.0, 5.0]), width).is_empty());
    let wide = [0.0, 30.0, 60.0].map(|x| Stop {
        column: (x / 30.0) as usize,
        x: px(x),
        after_space: false,
    });
    assert_eq!(
        breaks(&wide, px(20.0)),
        [1],
        "a glyph wider than the row keeps a row"
    );
}

#[gpui::test]
fn wrapped_layout_uses_the_inherited_font_style(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (host, cx) = cx.add_window_view(|window, cx| InheritedFontHost {
        editor: cx.new(|cx| CodeEditor::new("word ".repeat(100), window, cx)),
        font: gpui::font("monospace").italic(),
    });
    let editor = host.read_with(cx, |host, _| host.editor.clone());
    editor.update(cx, |editor, cx| editor.set_soft_wrap(true, cx));
    cx.run_until_parked();
    assert_eq!(
        editor.read_with(cx, |editor, _| editor.frame.wrap_key.2.style),
        FontStyle::Italic,
        "wrapped rows measure the inherited italic font they paint with"
    );
}

#[gpui::test]
fn wrapped_layout_uses_inherited_weight_features_and_fallbacks(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let features = FontFeatures::disable_ligatures();
    let fallbacks = FontFallbacks::from_fonts(vec!["Fallback Sans".into()]);
    let mut inherited = gpui::font("monospace").bold();
    inherited.features = features.clone();
    inherited.fallbacks = Some(fallbacks.clone());
    let (host, cx) = cx.add_window_view(move |window, cx| InheritedFontHost {
        editor: cx.new(|cx| CodeEditor::new("word ".repeat(100), window, cx)),
        font: inherited,
    });
    let editor = host.read_with(cx, |host, _| host.editor.clone());
    editor.update(cx, |editor, cx| editor.set_soft_wrap(true, cx));
    cx.run_until_parked();
    let font = editor.read_with(cx, |editor, _| editor.frame.wrap_key.2.clone());
    assert_eq!(
        font.weight,
        FontWeight::BOLD,
        "wrapped rows keep an inherited bold weight when none is configured"
    );
    assert_eq!(
        font.features, features,
        "inherited font features reach the wrap layout"
    );
    assert_eq!(
        font.fallbacks,
        Some(fallbacks),
        "inherited fallbacks reach the wrap layout"
    );
}

#[gpui::test]
fn a_note_font_change_wraps_its_row_afresh(cx: &mut TestAppContext) {
    let (editor, cx) = editor(&"word ".repeat(100), cx);
    editor.update(cx, |editor, cx| {
        editor.set_inlay_hints(
            vec![InlayHint {
                offset: 2,
                text: "note".into(),
            }],
            cx,
        );
        editor.set_soft_wrap(true, cx);
    });
    cx.run_until_parked();
    let hint = editor.read_with(cx, |editor, _| editor.frame.wrapped[&0].0.clone());
    editor.update(cx, |editor, cx| {
        editor.set_inlay_hints(Vec::new(), cx);
        editor.set_ghost_text(
            Some(GhostText {
                offset: 2,
                text: "note".into(),
            }),
            cx,
        );
    });
    cx.run_until_parked();
    let ghost = editor.read_with(cx, |editor, _| editor.frame.wrapped[&0].0.clone());
    assert_ne!(
        hint, ghost,
        "the same words in a different note font invalidate the wrap cache"
    );
    assert!(
        ghost
            .fonts
            .iter()
            .any(|(.., style)| *style == Some(FontStyle::Italic)),
        "the ghost note's italic style is part of the cache key"
    );
}

#[gpui::test]
fn current_rows_refresh_when_the_wrap_geometry_changes(cx: &mut TestAppContext) {
    let (editor, cx) = editor(&"word ".repeat(200), cx);
    editor.update(cx, |editor, cx| editor.set_soft_wrap(true, cx));
    cx.run_until_parked();
    let starts = |rows: &[Row]| -> Vec<usize> {
        rows.iter()
            .filter_map(|row| match row {
                Row::Wrap(0, start) => Some(*start),
                _ => None,
            })
            .collect()
    };
    let before = editor.read_with(cx, |editor, _| starts(&editor.frame.rows));
    assert!(!before.is_empty(), "the long line wraps");
    let rows = editor.update_in(cx, |editor, window, cx| {
        editor.set_scale(2.0, cx);
        editor.current_rows(window, cx)
    });
    let after = starts(&rows);
    assert_ne!(
        after, before,
        "current rows recompute when typography changed before a draw"
    );
    assert!(after.len() > before.len(), "{after:?} <= {before:?}");
}

#[gpui::test]
fn a_new_text_wraps_afresh(cx: &mut TestAppContext) {
    let (editor, cx) = editor(&"word ".repeat(100), cx);
    editor.update(cx, |editor, cx| editor.set_soft_wrap(true, cx));
    cx.run_until_parked();
    let before = edges(&editor, cx);
    editor.update(cx, |editor, cx| editor.set_text("ab ".repeat(200), cx));
    cx.run_until_parked();
    let after = edges(&editor, cx);
    assert_ne!(before, after, "the kept wrap went with its text");
    assert!(
        after[1..after.len() - 1].iter().all(|at| at % 3 == 0),
        "{after:?}"
    );
    editor.update(cx, |editor, cx| editor.set_text("short", cx));
    cx.run_until_parked();
    assert_eq!(edges(&editor, cx), [0, 5], "a short line keeps one row");
}

/// Each row's line, and whether it is a further row of it.
fn kinds(editor: &Entity<CodeEditor>, cx: &mut VisualTestContext) -> Vec<(usize, bool)> {
    editor.update(cx, |editor, _| {
        (editor.frame.rows.iter())
            .filter_map(|row| match row {
                Row::Line(line) => Some((*line, false)),
                Row::Wrap(line, _) => Some((*line, true)),
                _ => None,
            })
            .collect()
    })
}

#[gpui::test]
fn numbers_count_lines_and_a_fold_hides_a_wrapped_line(cx: &mut TestAppContext) {
    let long = "word ".repeat(200);
    let (editor, cx) = editor(&format!("{long}\n    {long}\n    x\nend"), cx);
    editor.update(cx, |editor, cx| editor.set_soft_wrap(true, cx));
    cx.run_until_parked();
    let rows = kinds(&editor, cx);
    let further = |line: usize| rows.iter().filter(|row| **row == (line, true)).count();
    assert!(
        further(0) > 0 && further(1) > 0,
        "both long lines wrap: {rows:?}"
    );
    let mut drawn = |row: usize, number: usize| {
        let selector: &'static str =
            Box::leak(format!("editor-number-{row}-{number}").into_boxed_str());
        cx.debug_bounds(selector).is_some()
    };
    let numbers: Vec<Vec<usize>> = (0..rows.len())
        .map(|row| (1..=rows.len() + 1).filter(|n| drawn(row, *n)).collect())
        .collect();
    let lines: Vec<Vec<usize>> = (rows.iter())
        .map(|(line, further)| if *further { vec![] } else { vec![line + 1] })
        .collect();
    assert_eq!(
        numbers, lines,
        "each line's number on its first row alone: {rows:?}"
    );
    editor.update(cx, |editor, cx| editor.toggle_fold(0, cx));
    cx.run_until_parked();
    let folded = kinds(&editor, cx);
    assert!(
        folded.iter().all(|(line, _)| *line == 0 || *line == 3),
        "the fold hides line 1 and its further rows: {folded:?}"
    );
    assert_eq!(
        folded.iter().filter(|row| **row == (0, true)).count(),
        further(0),
        "the header keeps its further rows"
    );
    editor.update(cx, |editor, cx| editor.toggle_fold(0, cx));
    cx.run_until_parked();
    assert_eq!(kinds(&editor, cx), rows, "unfolding brings them back");
}
