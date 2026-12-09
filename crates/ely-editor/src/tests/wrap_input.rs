//! Input over a wrapped line: moves, presses, selections, the IME and find go by the rows it draws.

use std::iter;

use gpui::{
    Bounds, Entity, EntityInputHandler, Modifiers, Pixels, ScrollStrategy, TestAppContext,
    VisualTestContext, point, px,
};

use super::{
    super::{
        CodeEditor,
        cursor::Motion,
        decor::InlayHint,
        layout::{Row, Shown},
        measure::Measured,
    },
    editor,
};
use crate::theme::ActiveTheme;

/// An editor over `text` with soft wrap on, drawn.
fn wrapped<'a>(
    text: &str,
    cx: &'a mut TestAppContext,
) -> (Entity<CodeEditor>, &'a mut VisualTestContext) {
    let (editor, cx) = editor(text, cx);
    editor.update(cx, |editor, cx| editor.set_soft_wrap(true, cx));
    cx.run_until_parked();
    (editor, cx)
}

/// Where `line`'s further rows start, each with its row.
fn starts_of(
    editor: &Entity<CodeEditor>,
    line: usize,
    cx: &mut VisualTestContext,
) -> Vec<(usize, usize)> {
    editor.update(cx, |editor, _| {
        (editor.frame.rows.iter().enumerate())
            .filter_map(|(ix, row)| match row {
                Row::Wrap(at, start) if *at == line => Some((ix, *start)),
                _ => None,
            })
            .collect()
    })
}

/// Where line 0's further rows start, each with its row.
fn starts(editor: &Entity<CodeEditor>, cx: &mut VisualTestContext) -> Vec<(usize, usize)> {
    starts_of(editor, 0, cx)
}

/// Line 0's x for each shown column, from its own layout.
fn xs(editor: &Entity<CodeEditor>, cx: &mut VisualTestContext) -> Vec<Pixels> {
    editor.update_in(cx, |editor, window, cx| {
        let shown = Shown::new(
            editor.row_text(0),
            editor.notes(0, cx),
            editor.styles(0, cx),
        );
        let family = cx.theme().mono_family.clone();
        let (size, advance) = (editor.metrics.size, editor.frame.advance);
        let measured = Measured::new(&shown, family, size, advance, window);
        (0..=shown.text.chars().count())
            .map(|column| measured.x(column))
            .collect()
    })
}

fn head(editor: &Entity<CodeEditor>, cx: &mut VisualTestContext) -> usize {
    editor.update(cx, |editor, _| editor.primary().head)
}

fn moving(editor: &Entity<CodeEditor>, motion: Motion, cx: &mut VisualTestContext) -> usize {
    editor.update(cx, |editor, cx| editor.motion(motion, false, cx));
    head(editor, cx)
}

fn near(a: Pixels, b: Pixels) -> bool {
    (a - b).abs() < px(0.5)
}

#[gpui::test]
fn up_and_down_step_through_the_rows_of_a_wrapped_line(cx: &mut TestAppContext) {
    let line = "word ".repeat(200);
    let (editor, cx) = wrapped(&format!("{line}\nend"), cx);
    let starts = starts(&editor, cx);
    assert!(starts.len() > 2, "{starts:?}");
    let (first, second) = (starts[0].1, starts[1].1);
    editor.update(cx, |editor, cx| editor.select(iter::once(3..3), cx));
    assert_eq!(moving(&editor, Motion::Down, cx), first + 3, "into row 1");
    assert_eq!(moving(&editor, Motion::Down, cx), second + 3, "into row 2");
    assert_eq!(moving(&editor, Motion::Up, cx), first + 3, "back up");
    assert_eq!(moving(&editor, Motion::Up, cx), 3, "row 0 keeps the column");
    assert_eq!(moving(&editor, Motion::Up, cx), 0, "above the first row");
    let last = starts[starts.len() - 1].1;
    editor.update(cx, |editor, cx| {
        editor.select(iter::once(last + 2..last + 2), cx)
    });
    let below = line.len() + 1 + 2;
    assert_eq!(
        moving(&editor, Motion::Down, cx),
        below,
        "the last row steps to the next line"
    );
}

#[gpui::test]
fn line_edges_stop_at_a_rows_edges_first(cx: &mut TestAppContext) {
    let line = "word ".repeat(200);
    let (editor, cx) = wrapped(&line, cx);
    let starts = starts(&editor, cx);
    let (first, second) = (starts[0].1, starts[1].1);
    editor.update(cx, |editor, cx| {
        editor.select(iter::once(first + 2..first + 2), cx)
    });
    // A wrapping row's boundary draws on the next row, so its end is the column before.
    assert_eq!(moving(&editor, Motion::LineEnd, cx), second - 1);
    assert_eq!(
        moving(&editor, Motion::LineEnd, cx),
        line.len(),
        "then the line's end"
    );
    editor.update(cx, |editor, cx| {
        editor.select(iter::once(first + 2..first + 2), cx)
    });
    assert_eq!(moving(&editor, Motion::LineStart, cx), first);
    assert_eq!(
        moving(&editor, Motion::LineStart, cx),
        0,
        "then the line's start"
    );
}

#[gpui::test]
fn a_press_on_a_further_row_lands_on_its_column(cx: &mut TestAppContext) {
    let (editor, cx) = wrapped(&"word ".repeat(200), cx);
    let starts = starts(&editor, cx);
    let ((row, first), second) = (starts[0], starts[1].1);
    let xs = xs(&editor, cx);
    let (left, advance, width) = editor.update(cx, |editor, _| {
        let advance = editor.frame.advance;
        (editor.metrics.left, advance, editor.wrap_width(advance))
    });
    let selector: &'static str = Box::leak(format!("editor-text-{row}").into_boxed_str());
    let middle = cx.debug_bounds(selector).expect("row 1 drawn").center().y;
    let x = left + xs[first + 2] - xs[first] + advance * 0.2;
    cx.simulate_click(point(x, middle), Modifiers::none());
    assert_eq!(head(&editor, cx), first + 2, "two columns into row 1");
    cx.simulate_click(point(left + width, middle), Modifiers::none());
    assert_eq!(
        head(&editor, cx),
        second - 1,
        "past its end, row 1's last column"
    );
}

#[gpui::test]
fn a_selection_across_a_wrap_washes_both_rows(cx: &mut TestAppContext) {
    let (editor, cx) = wrapped(&"word ".repeat(200), cx);
    let (row, first) = starts(&editor, cx)[0];
    let xs = xs(&editor, cx);
    editor.update(cx, |editor, cx| {
        editor.select(iter::once(first - 3..first + 3), cx)
    });
    cx.run_until_parked();
    let left = editor.update(cx, |editor, _| editor.metrics.left);
    let wash = |row: usize, cx: &mut VisualTestContext| {
        let selector: &'static str = Box::leak(format!("editor-wash-{row}").into_boxed_str());
        cx.debug_bounds(selector).expect("a washed row")
    };
    let (above, below) = (wash(0, cx), wash(row, cx));
    assert!(near(above.origin.x, left + xs[first - 3]), "{above:?}");
    assert!(
        near(above.size.width, xs[first] - xs[first - 3]),
        "{above:?}"
    );
    assert!(
        near(below.origin.x, left),
        "row 1's wash starts at its text edge: {below:?}"
    );
    assert!(
        near(below.size.width, xs[first + 3] - xs[first]),
        "{below:?}"
    );
}

#[gpui::test]
fn the_imes_bounds_sit_on_the_row_that_draws_them(cx: &mut TestAppContext) {
    let (editor, cx) = wrapped(&"word ".repeat(200), cx);
    let (row, first) = starts(&editor, cx)[0];
    let xs = xs(&editor, cx);
    let selector: &'static str = Box::leak(format!("editor-text-{row}").into_boxed_str());
    let top = cx.debug_bounds(selector).expect("row 1 drawn").origin.y;
    let (bounds, left) = editor.update_in(cx, |editor, window, cx| {
        let at = first + 2;
        let bounds = editor.bounds_for_range(at..at + 1, Bounds::default(), window, cx);
        (bounds.expect("a drawn row"), editor.metrics.left)
    });
    assert!(near(bounds.origin.y, top), "{bounds:?} on {top:?}");
    assert!(
        near(bounds.origin.x, left + xs[first + 2] - xs[first]),
        "{bounds:?}"
    );
}

#[gpui::test]
fn a_find_match_on_a_further_row_scrolls_to_that_row(cx: &mut TestAppContext) {
    let line = format!("{}needle", "word ".repeat(200));
    let (editor, cx) = wrapped(&line, cx);
    let starts = starts(&editor, cx);
    let at = line.len() - "needle".len();
    let (row, _) = *starts
        .iter()
        .rfind(|(_, start)| *start <= at)
        .expect("a further row");
    let found = editor.update(cx, |editor, cx| {
        editor.select(iter::once(at..line.len()), cx);
        editor.primary_row(cx)
    });
    assert_eq!(found, row, "the match's own row, not its line's first");
}

#[gpui::test]
fn rows_a_note_fills_hold_no_caret_and_moves_pass_them(cx: &mut TestAppContext) {
    let (editor, cx) = editor(
        "ab cd
end",
        cx,
    );
    editor.update(cx, |editor, cx| {
        let hint = InlayHint {
            offset: 1,
            text: "x".repeat(1000).into(),
        };
        editor.set_inlay_hints(vec![hint], cx);
        editor.set_soft_wrap(true, cx);
    });
    cx.run_until_parked();
    let starts = starts(&editor, cx);
    assert!(starts.len() > 2, "the note fills a row: {starts:?}");
    editor.update(cx, |editor, cx| editor.select(iter::once(0..0), cx));
    assert_eq!(
        moving(&editor, Motion::Down, cx),
        "ab".len(),
        "past the note's rows"
    );
    assert_eq!(
        moving(&editor, Motion::Down, cx),
        "ab cd
"
        .len(),
        "then the next line"
    );
    assert_eq!(moving(&editor, Motion::Up, cx), "ab".len());
    assert_eq!(
        moving(&editor, Motion::Up, cx),
        0,
        "back over the note's rows"
    );
    let (row, _) = starts[starts.len() - 1];
    let left = editor.update(cx, |editor, _| editor.metrics.left);
    let selector: &'static str = Box::leak(format!("editor-text-{row}").into_boxed_str());
    let middle = cx
        .debug_bounds(selector)
        .expect("the last row drawn")
        .center()
        .y;
    cx.simulate_click(point(left, middle), Modifiers::none());
    let (head, at) = editor.update(cx, |editor, cx| {
        (editor.primary().head, editor.primary_row(cx))
    });
    assert_eq!(
        (head, at),
        ("ab".len(), row),
        "a press past the note stays on its row"
    );
}

#[gpui::test]
fn a_match_ending_at_a_wrap_scrolls_its_own_row_into_view(cx: &mut TestAppContext) {
    let above = "x
"
    .repeat(200);
    let text = format!(
        "{above}{}{}",
        "word ".repeat(200),
        "
x"
        .repeat(200)
    );
    let (editor, cx) = wrapped(&text, cx);
    let (row, start) = starts_of(&editor, 200, cx)[1];
    let boundary = above.len() + start;
    let drawn = |row: usize, cx: &mut VisualTestContext| {
        let selector: &'static str = Box::leak(format!("editor-text-{row}").into_boxed_str());
        cx.debug_bounds(selector).is_some()
    };
    editor.update(cx, |editor, cx| {
        editor
            .scroll
            .scroll_to_item_strict(row, ScrollStrategy::Top);
        cx.notify();
    });
    cx.run_until_parked();
    assert!(
        drawn(row, cx) && !drawn(row - 1, cx),
        "the match's row starts above the view"
    );
    editor.update(cx, |editor, cx| {
        editor.select(iter::once(boundary - 5..boundary), cx)
    });
    cx.run_until_parked();
    assert!(drawn(row - 1, cx), "the match's own row shows");
}
