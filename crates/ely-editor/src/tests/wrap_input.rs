//! Input over a wrapped line: moves, presses, selections, the IME and find go by the rows it draws.

use std::iter;

use gpui::{
    Bounds, Context, Entity, EntityInputHandler, Modifiers, MouseButton, Pixels, ScrollStrategy,
    TestAppContext, VisualTestContext, Window, point, px,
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
        )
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
        (0..=shown.text.chars().count())
            .map(|column| measured.x(column))
            .collect()
    })
}

fn head_of(editor: &Entity<CodeEditor>, cx: &mut VisualTestContext) -> usize {
    editor.update(cx, |editor, _| editor.primary().head)
}

fn moving(editor: &Entity<CodeEditor>, motion: Motion, cx: &mut VisualTestContext) -> usize {
    editor.update(cx, |editor, cx| editor.motion(motion, false, cx));
    head_of(editor, cx)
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
    assert_eq!(head_of(&editor, cx), first + 2, "two columns into row 1");
    cx.simulate_click(point(left + width, middle), Modifiers::none());
    assert_eq!(
        head_of(&editor, cx),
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

/// Line 200, "ab cd", with a long note at byte 1, between 200 short lines each side; and where line 200 starts.
fn noted(cx: &mut TestAppContext) -> (Entity<CodeEditor>, &mut VisualTestContext, usize) {
    let above = "x\n".repeat(200);
    let text = format!("{above}ab cd\nend{}", "\nx".repeat(200));
    let (editor, cx) = editor(&text, cx);
    editor.update(cx, |editor, cx| {
        let hint = InlayHint {
            offset: above.len() + 1,
            text: "测".repeat(12000).into(),
        };
        editor.set_inlay_hints(vec![hint], cx);
        editor.set_soft_wrap(true, cx);
    });
    cx.run_until_parked();
    (editor, cx, above.len())
}

fn drawn(row: usize, cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    let selector: &'static str = Box::leak(format!("editor-text-{row}").into_boxed_str());
    cx.debug_bounds(selector)
}

#[gpui::test]
fn rows_a_note_fills_hold_no_caret_and_moves_pass_them(cx: &mut TestAppContext) {
    let (editor, cx, base) = noted(cx);
    let starts = starts_of(&editor, 200, cx);
    assert!(starts.len() > 2, "the note fills a row: {starts:?}");
    let at = |offset: usize, cx: &mut VisualTestContext| {
        editor.update(cx, |editor, cx| {
            editor.select(iter::once(offset..offset), cx)
        });
    };
    at(base, cx);
    assert_eq!(
        moving(&editor, Motion::Down, cx),
        base + 2,
        "past the note's rows"
    );
    assert_eq!(
        moving(&editor, Motion::Down, cx),
        base + 6,
        "then the next line"
    );
    assert_eq!(moving(&editor, Motion::Up, cx), base + 2);
    assert_eq!(
        moving(&editor, Motion::Up, cx),
        base,
        "back over the note's rows"
    );
    assert_eq!(
        moving(&editor, Motion::Page(1), cx),
        base + 2,
        "a page passes them too"
    );
    let left = editor.update(cx, |editor, _| editor.metrics.left);
    let (last, _) = starts[starts.len() - 1];
    let row = drawn(last, cx).expect("the last row drawn").center().y;
    cx.simulate_click(point(left, row), Modifiers::none());
    let (head, on) = editor.update(cx, |editor, cx| {
        (editor.primary().head, editor.primary_row(cx))
    });
    assert_eq!(
        (head, on),
        (base + 2, last),
        "a press past the note stays on its row"
    );
    let (first, _) = starts[0];
    let filled = drawn(first, cx).expect("a row the note fills").center().y;
    cx.simulate_click(point(left, filled), Modifiers::none());
    assert_eq!(
        head_of(&editor, cx),
        base + 1,
        "a press on the note lands where it sits"
    );
    let start = drawn(first - 1, cx)
        .expect("the line's first row")
        .center()
        .y;
    cx.simulate_mouse_down(point(left, start), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(point(left, filled), MouseButton::Left, Modifiers::none());
    let range = editor.update(cx, |editor, _| editor.primary().range());
    assert_eq!(
        range,
        base..base + 1,
        "a drag onto the note stops where it sits"
    );
    cx.simulate_mouse_up(point(left, filled), MouseButton::Left, Modifiers::none());
}

#[gpui::test]
fn home_and_end_reach_the_line_edges_past_a_note(cx: &mut TestAppContext) {
    let (editor, cx, base) = noted(cx);
    editor.update(cx, |editor, cx| editor.select(iter::once(base..base), cx));
    assert_eq!(
        moving(&editor, Motion::LineEnd, cx),
        base + 1,
        "row 0's last caret"
    );
    assert_eq!(
        moving(&editor, Motion::LineEnd, cx),
        base + 5,
        "then the line's end"
    );
    assert_eq!(
        moving(&editor, Motion::LineStart, cx),
        base + 2,
        "the last row's first caret"
    );
    assert_eq!(
        moving(&editor, Motion::LineStart, cx),
        base,
        "then the line's start"
    );
}

#[gpui::test]
fn a_match_after_a_note_reveals_the_row_its_glyph_draws_on(cx: &mut TestAppContext) {
    let (editor, cx, base) = noted(cx);
    let (last, _) = *starts_of(&editor, 200, cx).last().expect("a wrapped line");
    editor.update(cx, |editor, cx| {
        editor
            .scroll
            .scroll_to_item_strict(last + 1, ScrollStrategy::Top);
        cx.notify();
    });
    cx.run_until_parked();
    assert!(
        drawn(last + 1, cx).is_some() && drawn(last, cx).is_none(),
        "b's row starts above the view"
    );
    editor.update(cx, |editor, cx| {
        editor.select(iter::once(base + 1..base + 2), cx)
    });
    cx.run_until_parked();
    assert!(drawn(last, cx).is_some(), "the row that draws b shows");
    let top = drawn(last, cx).expect("b's row").origin.y;
    let bounds = editor.update_in(cx, |editor, window, cx| {
        // The text is ASCII, so UTF-16 counts match bytes.
        let b = base + 1;
        editor.bounds_for_range(b..b + 1, Bounds::default(), window, cx)
    });
    let bounds = bounds.expect("b drawn");
    assert!(
        near(bounds.origin.y, top),
        "the IME's box for b sits on b's row: {bounds:?}"
    );
}

#[gpui::test]
fn a_match_in_new_text_reveals_its_wrapped_row_before_a_draw(cx: &mut TestAppContext) {
    let (editor, cx) = wrapped("short", cx);
    let above = "x\n".repeat(200);
    let line = format!("{}needle", "word ".repeat(400));
    let text = format!("{above}{line}");
    let at = text.find("needle").expect("needle");
    editor.update(cx, |editor, cx| {
        editor.set_text(text.clone(), cx);
        editor.select(iter::once(at..text.len()), cx);
    });
    cx.run_until_parked();
    let row = editor.update(cx, |editor, cx| editor.primary_row(cx));
    let selector: &'static str = Box::leak(format!("editor-text-{row}").into_boxed_str());
    assert!(
        cx.debug_bounds(selector).is_some(),
        "the match's wrapped row {row} is drawn"
    );
}

#[gpui::test]
fn the_imes_bounds_follow_new_wrapped_rows_before_a_draw(cx: &mut TestAppContext) {
    let (editor, cx) = wrapped("short", cx);
    let line = format!("{}end", "word ".repeat(400));
    let end = line.encode_utf16().count();
    let bounds = editor.update_in(cx, |editor, window, cx| {
        editor.set_text(line.clone(), cx);
        editor
            .bounds_for_range(end..end, Bounds::default(), window, cx)
            .expect("the end caret has bounds")
    });
    let top = editor.read_with(cx, |editor, _| editor.metrics.top);
    let line_height = editor.read_with(cx, |editor, _| editor.metrics.line);
    assert!(
        bounds.origin.y >= top + line_height,
        "the wrapped end sits below the first row: {bounds:?} top {top:?}"
    );
}

#[gpui::test]
fn the_imes_bounds_include_typewriter_room_rows_for_wrapped_lines(cx: &mut TestAppContext) {
    let (editor, cx) = wrapped("short", cx);
    editor.update(cx, |editor, cx| editor.set_typewriter(true, cx));
    cx.run_until_parked();
    let pad = editor.read_with(cx, |editor, _| editor.pad);
    assert!(pad > 0, "typewriter puts room rows at each end");
    let line = format!("{}end", "word ".repeat(400));
    editor.update(cx, |editor, cx| editor.set_text(line.clone(), cx));
    cx.run_until_parked();
    let end = line.encode_utf16().count();
    let bounds = editor.update_in(cx, |editor, window, cx| {
        editor.bounds_for_range(end..end, Bounds::default(), window, cx)
    });
    let bounds = bounds.expect("the end caret has bounds");
    let (row, y) = editor.read_with(cx, |editor, _| {
        let column = line.len();
        let row = editor
            .frame
            .rows
            .iter()
            .rposition(|row| match *row {
                Row::Line(0) => true,
                Row::Wrap(0, start) => start <= column,
                _ => false,
            })
            .expect("the end row is drawn");
        let scrolled = -editor.scroll_handle().offset().y;
        (
            row,
            editor.metrics.top + editor.metrics.line * row as f32 - scrolled,
        )
    });
    assert!(
        row > pad,
        "the wrapped end sits past the padded first row: {row} pad {pad}"
    );
    assert!(
        near(bounds.origin.y, y),
        "IME bounds account for room rows: {bounds:?} expected y {y:?} row {row}"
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

#[gpui::test]
fn a_pending_reveal_does_not_outlive_its_text(cx: &mut TestAppContext) {
    let (editor, cx) = wrapped("ab", cx);
    editor.update(cx, |editor, cx| {
        editor.center_on(1, cx);
        editor.set_text("中", cx);
    });
    cx.run_until_parked();
    editor.update(cx, |editor, cx| {
        editor.edit([(0..3, "ab".to_string())], cx);
        editor.center_on(1, cx);
        editor.undo(cx);
        assert_eq!(editor.text(), "中");
    });
    cx.run_until_parked();
}

#[gpui::test]
fn a_reveal_before_the_first_draw_waits_for_the_wrapped_rows(cx: &mut TestAppContext) {
    cx.update(crate::theme::Theme::init);
    let text = vec!["word ".repeat(120); 30].join("\n");
    let end = text.len();
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut editor = CodeEditor::new(text, window, cx);
        editor.set_soft_wrap(true, cx);
        editor.center_on(end, cx);
        editor
    });
    cx.run_until_parked();
    // The first frame finds the width; the next wraps to it.
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    editor.read_with(cx, |editor, cx| {
        let row = editor.row_of(end, cx);
        let scrolled = -editor.scroll_handle().offset().y;
        let y = editor.metrics.line * row as f32 - scrolled;
        assert!(row > 40, "the text fills more than a view: row {row}");
        assert!(
            y >= Pixels::ZERO && y < editor.metrics.height,
            "the end's row shows: {y:?} of {:?}",
            editor.metrics.height
        );
        assert!(editor.pending_reveal.get().is_none(), "revealed once");
    });
}

#[gpui::test]
fn the_imes_bounds_take_the_gutter_the_next_frame_draws(cx: &mut TestAppContext) {
    for wrap in [true, false] {
        let (editor, cx) = editor("word ".repeat(40).as_str(), cx);
        editor.update(cx, |editor, cx| editor.set_soft_wrap(wrap, cx));
        cx.run_until_parked();
        let start = |editor: &mut CodeEditor, window: &mut Window, cx: &mut Context<CodeEditor>| {
            (editor.bounds_for_range(0..0, Bounds::default(), window, cx))
                .expect("the first caret has bounds")
                .origin
                .x
        };
        // One update: no frame draws between the new size and the question.
        let (drawn, before) = editor.update_in(cx, |editor, window, cx| {
            let drawn = start(editor, window, cx);
            editor.set_scale(2.0, cx);
            (drawn, start(editor, window, cx))
        });
        cx.run_until_parked();
        let after = editor.update_in(cx, start);
        assert!(
            before > drawn,
            "a larger gutter moves the code, wrap {wrap}"
        );
        assert!(
            near(before, after),
            "as the next frame draws it, wrap {wrap}"
        );
    }
}

#[gpui::test]
fn the_last_scroll_asked_for_wins(cx: &mut TestAppContext) {
    let text = "x\n".repeat(200);
    let (editor, cx) = editor(&text, cx);
    let end = text.len();
    cx.run_until_parked();
    let top = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        editor.read_with(cx, |editor, _| editor.scroll_handle().offset().y)
    };
    editor.update(cx, |editor, cx| editor.center_on(end, cx));
    assert!(top(cx) < Pixels::ZERO, "the end shows");
    editor.update(cx, |editor, cx| {
        editor.center_on(end, cx);
        editor.scroll_line_to_top(0);
        cx.notify();
    });
    assert_eq!(
        top(cx),
        Pixels::ZERO,
        "the line asked for last heads the view"
    );
    editor.update(cx, |editor, cx| {
        editor.scroll_line_to_top(0);
        editor.center_on(end, cx);
    });
    assert!(top(cx) < Pixels::ZERO, "the end asked for last shows");
}
