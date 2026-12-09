//! Soft wrap: a long line goes on in further rows, each within the view's width.

use gpui::{Entity, TestAppContext, VisualTestContext};

use super::{
    super::{
        CodeEditor,
        layout::{Row, Shown},
        measure::Measured,
    },
    editor,
};
use crate::theme::ActiveTheme;

/// The shown columns each row of line 0 spans, from its start to the line's end.
fn edges(editor: &Entity<CodeEditor>, cx: &mut VisualTestContext) -> Vec<usize> {
    editor.update(cx, |editor, cx| {
        let shown = Shown::new(editor.row_text(0), editor.notes(0, cx), Vec::new());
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
            let shown = Shown::new(editor.row_text(0), editor.notes(0, cx), Vec::new());
            let family = cx.theme().mono_family.clone();
            let (size, advance) = (editor.metrics.size, editor.frame.advance);
            let measured = Measured::new(&shown, family, size, advance, window);
            for pair in edges.windows(2) {
                assert!(pair[0] < pair[1], "{:.12}: an empty row at {pair:?}", text);
                let drawn = measured.x(pair[1]) - measured.x(pair[0]);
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
