mod bars;
mod chinese;
mod find;
mod stale;
mod tabs;
mod wide;
mod wrap;
mod wrap_input;

use std::{cell::Cell, rc::Rc, time::Duration};

use gpui::{
    ClipboardItem, Entity, EntityInputHandler, FontWeight, KeyUpEvent, Keystroke, TestAppContext,
    VisualTestContext, px,
};

use super::{CodeEditor, GhostText, InlayHint, LineNumbers, layout::Row};
use crate::theme::Theme;

pub(super) fn editor<'a>(
    text: &str,
    cx: &'a mut TestAppContext,
) -> (Entity<CodeEditor>, &'a mut VisualTestContext) {
    cx.update(Theme::init);
    let text = text.to_string();
    cx.add_window_view(move |window, cx| CodeEditor::new(text, window, cx))
}

#[gpui::test]
fn set_typography_refits_the_rows(cx: &mut TestAppContext) {
    let (editor, cx) = editor("fn main() {}\n", cx);
    editor.update(cx, |editor, cx| {
        editor.set_typography("monospace".into(), 20.0, FontWeight::NORMAL, 1.0, cx)
    });
    cx.run_until_parked();
    let metrics = editor.read_with(cx, |editor, _| editor.metrics());
    assert_eq!(metrics.size, px(20.0));
    assert_eq!(metrics.line, px(20.0));
    assert!(metrics.advance > px(0.0));
}

#[gpui::test]
fn a_zero_size_or_line_height_keeps_rows_that_show(cx: &mut TestAppContext) {
    let cases = [
        (0.0, 1.35),
        (14.0, 0.0),
        (-3.0, -1.0),
        (f32::NAN, f32::NAN),
        (14.0, f32::MAX),
        (f32::MAX, 1.0),
    ];
    for (size, leading) in cases {
        let (editor, cx) = editor("fn main() {}\n", cx);
        editor.update(cx, |editor, cx| {
            editor.set_typography("monospace".into(), size, FontWeight::NORMAL, leading, cx)
        });
        cx.run_until_parked();
        let metrics = editor.read_with(cx, |editor, _| editor.metrics());
        let shown = metrics.size > px(4.0) && metrics.line > px(4.0) && metrics.advance > px(0.0);
        let finite = f32::from(metrics.size).is_finite() && f32::from(metrics.line).is_finite();
        let shown = shown && finite;
        assert!(shown, "{size} {leading}: {metrics:?}");
    }
}

#[gpui::test]
fn a_leading_that_rounds_to_nothing_keeps_a_row(cx: &mut TestAppContext) {
    let (editor, cx) = editor("fn main() {}\n", cx);
    editor.update(cx, |editor, cx| {
        editor.set_typography("monospace".into(), 14.0, FontWeight::NORMAL, 0.01, cx);
        editor.set_typewriter(true, cx);
    });
    cx.run_until_parked();
    let metrics = editor.read_with(cx, |editor, _| editor.metrics());
    assert!(metrics.line >= px(1.0), "{metrics:?}");
}

#[gpui::test]
fn typed_pairs_close_and_one_undo_takes_back_the_burst(cx: &mut TestAppContext) {
    let (editor, cx) = editor("let x = ", cx);
    editor.update(cx, |editor, cx| {
        let end = 8..8;
        editor.select([end], cx);
        for ch in ["(", "1", ")"] {
            editor.type_text(ch, cx);
        }
        assert_eq!(
            editor.text(),
            "let x = (1)",
            "the typed close steps over its pair"
        );
        editor.undo(cx);
        assert_eq!(editor.text(), "let x = ");
        editor.redo(cx);
        assert_eq!(editor.text(), "let x = (1)");
    });
}

#[gpui::test]
fn select_next_takes_the_word_then_its_next_match(cx: &mut TestAppContext) {
    let (editor, cx) = editor("a foo b foo c", cx);
    editor.update(cx, |editor, cx| {
        let inside = 3..3;
        editor.select([inside], cx);
        editor.select_next(cx);
        editor.select_next(cx);
        let ranges: Vec<_> = editor.selections().iter().map(|s| s.range()).collect();
        assert_eq!(ranges, [2..5, 8..11]);
        editor.type_text("bar", cx);
        assert_eq!(editor.text(), "a bar b bar c", "every cursor types");
    });
}

#[gpui::test]
fn toggling_comments_twice_restores_the_lines(cx: &mut TestAppContext) {
    let (editor, cx) = editor("fn a() {\n    b();\n}", cx);
    editor.update(cx, |editor, cx| {
        editor.select_all(cx);
        editor.toggle_comment(cx);
        assert_eq!(editor.text(), "// fn a() {\n//     b();\n// }");
        editor.toggle_comment(cx);
        assert_eq!(editor.text(), "fn a() {\n    b();\n}");
    });
}

#[gpui::test]
fn tabs_follow_stops_for_indent_and_outdent(cx: &mut TestAppContext) {
    {
        let (editor, cx) = editor("\tfoo", cx);
        editor.update(cx, |editor, cx| {
            let caret = 4..4;
            editor.select([caret], cx);
            editor.indent(cx);
            assert_eq!(editor.text(), "\tfoo ");
        });
    }
    let (outdent, cx) = editor("\t\tfoo", cx);
    outdent.update(cx, |editor, cx| {
        editor.select_all(cx);
        editor.outdent(cx);
        assert_eq!(editor.text(), "\tfoo");
    });
}

#[gpui::test]
fn a_multi_line_ghost_moves_the_rest_of_its_line_below_it(cx: &mut TestAppContext) {
    let (editor, cx) = editor("call(x)\nnext", cx);
    editor.update(cx, |editor, cx| {
        editor.set_ghost_text(
            Some(GhostText {
                offset: 5,
                text: "a,\n  b, ".into(),
            }),
            cx,
        );
        assert_eq!(
            editor.row_text(0),
            "call(",
            "the row stops where the ghost starts"
        );
        assert_eq!(editor.row_text(1), "next");
        let caret = 5..5;
        editor.select([caret], cx);
        editor.indent(cx);
        assert_eq!(
            editor.text(),
            "call(a,\n  b, x)\nnext",
            "Tab takes the ghost"
        );
        assert_eq!(editor.row_text(0), "call(a,", "a taken ghost cuts nothing");
    });
}

#[gpui::test]
fn a_selection_inside_a_fold_opens_it(cx: &mut TestAppContext) {
    let (editor, cx) = editor("fn a() {\n    b();\n}\nc", cx);
    editor.update(cx, |editor, cx| {
        editor.toggle_fold(0, cx);
        assert!(!editor.frame_shows(1), "the body folds away");
        let body = 13..13;
        editor.select([body], cx);
        assert!(editor.frame_shows(1), "a cursor inside unfolds it");
    });
}

#[gpui::test]
fn hidden_numbers_draw(cx: &mut TestAppContext) {
    let (editor, cx) = editor("a\nb", cx);
    editor.update(cx, |editor, cx| {
        editor.set_line_numbers(LineNumbers::Hidden, cx)
    });
    cx.run_until_parked();
    assert_eq!(editor.read_with(cx, |editor, _| editor.gutter_columns()), 5);
}

#[gpui::test]
fn gutter_strip_is_opt_in(cx: &mut TestAppContext) {
    let (plain, cx) = editor("a\nb", cx);
    assert!(!plain.read_with(cx, |editor, _| editor.options.gutter_strip));
    let (striped, cx) =
        cx.add_window_view(|window, cx| CodeEditor::new("a\nb", window, cx).gutter_strip(true));
    cx.run_until_parked();
    assert!(striped.read_with(cx, |editor, _| editor.options.gutter_strip));
}

#[gpui::test]
fn gutter_strip_spans_line_rows_and_wrapped_continuations(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (editor, cx) = cx.add_window_view(|window, cx| {
        CodeEditor::new("word ".repeat(100), window, cx).gutter_strip(true)
    });
    editor.update(cx, |editor, cx| editor.set_soft_wrap(true, cx));
    cx.run_until_parked();
    let rows = editor.update(cx, |editor, _| editor.frame.rows.clone());
    assert!(rows.iter().any(|row| matches!(row, Row::Wrap(..))));
    let gutter = cx
        .debug_bounds("editor-gutter-0")
        .expect("first-row gutter draws");
    let number = cx
        .debug_bounds("editor-number-0-1")
        .expect("first-row number draws");
    assert!(gutter.origin.x < number.origin.x);
    assert!(gutter.size.width > number.size.width);
    assert!(gutter.size.height > px(0.0));
    let continuation = cx
        .debug_bounds("editor-gutter-1")
        .expect("wrapped continuation gutter draws");
    assert_eq!(continuation.size.width, gutter.size.width);
    assert_eq!(continuation.size.height, gutter.size.height);
    assert!(
        cx.debug_bounds("editor-number-1-1").is_none(),
        "a wrapped continuation keeps a blank gutter"
    );
}

#[gpui::test]
fn edits_with_nothing_to_change_leave_the_text(cx: &mut TestAppContext) {
    let (editor, cx) = editor("a\n\nb", cx);
    editor.update(cx, |editor, cx| {
        editor.outdent(cx);
        let blank = 2..2;
        editor.select([blank], cx);
        editor.toggle_comment(cx);
        assert_eq!(editor.text(), "a\n\nb");
    });
}

#[gpui::test]
fn a_read_only_editor_ignores_typing_and_undo(cx: &mut TestAppContext) {
    let (editor, cx) = editor("x", cx);
    editor.update(cx, |editor, cx| {
        let end = 1..1;
        editor.select([end], cx);
        editor.type_text("y", cx);
        editor.set_read_only(true, cx);
        editor.type_text("(", cx);
        assert_eq!(editor.primary().head, 2, "the caret stays");
        editor.undo(cx);
        assert_eq!(editor.text(), "xy");
    });
}

#[gpui::test]
fn enter_presses_the_banner_button_inside_the_editor(cx: &mut TestAppContext) {
    let (editor, cx) = editor("x", cx);
    cx.update(|window, cx| {
        super::keys::bind_keys(cx);
        editor.update(cx, |editor, cx| editor.set_read_only(true, cx));
        window.refresh();
    });
    cx.run_until_parked();
    let focus = editor.read_with(cx, |editor, _| editor.focus.clone());
    cx.update(|window, cx| {
        window.focus(&focus, cx);
        window.focus_next(cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse("enter").expect("a key"),
    });
    cx.run_until_parked();
    assert!(!editor.read_with(cx, |editor, _| editor.is_read_only()));
}

#[gpui::test]
fn a_preview_without_the_notice_keeps_its_lock(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (editor, cx) = cx.add_window_view(|window, cx| {
        CodeEditor::new("x", window, cx)
            .read_only()
            .read_only_notice(false)
    });
    cx.update(|window, cx| {
        super::keys::bind_keys(cx);
        window.refresh();
    });
    cx.run_until_parked();
    let focus = editor.read_with(cx, |editor, _| editor.focus.clone());
    cx.update(|window, cx| {
        window.focus(&focus, cx);
        window.focus_next(cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse("enter").expect("a key"),
    });
    cx.run_until_parked();
    assert!(
        editor.read_with(cx, |editor, _| editor.is_read_only()),
        "without the notice there is no Make editable button to press"
    );
}

#[gpui::test]
fn a_hint_past_a_multi_line_ghost_stays_in_its_row(cx: &mut TestAppContext) {
    let (editor, cx) = editor("call(x)\nnext", cx);
    editor.update(cx, |editor, cx| {
        editor.set_inlay_hints(
            vec![InlayHint {
                offset: 6,
                text: ": i32".into(),
            }],
            cx,
        );
        editor.set_ghost_text(
            Some(GhostText {
                offset: 5,
                text: "a,\n".into(),
            }),
            cx,
        );
        let row = editor.row_text(0).len();
        assert!(editor.notes(0, cx).iter().all(|(at, ..)| *at <= row));
    });
    cx.run_until_parked();
}

#[gpui::test]
fn cursors_added_above_keep_climbing(cx: &mut TestAppContext) {
    let (editor, cx) = editor("a\nb\nc\nd", cx);
    editor.update(cx, |editor, cx| {
        let last = 6..6;
        editor.select([last], cx);
        editor.add_cursor(false, cx);
        editor.add_cursor(false, cx);
        assert_eq!(editor.selections().len(), 3);
        assert_eq!(editor.position().0, 2, "the newest cursor leads");
    });
}

#[gpui::test]
fn a_slow_composition_undoes_in_one_step(cx: &mut TestAppContext) {
    let (editor, cx) = editor("", cx);
    for pinyin in ["n", "ni"] {
        editor.update_in(cx, |editor, window, cx| {
            editor.replace_and_mark_text_in_range(None, pinyin, None, window, cx)
        });
        std::thread::sleep(Duration::from_millis(950));
    }
    editor.update_in(cx, |editor, window, cx| {
        editor.replace_text_in_range(None, "你", window, cx);
        assert_eq!(editor.text(), "你");
        editor.undo(cx);
        assert_eq!(editor.text(), "", "the pinyin was never a step");
    });
}

#[gpui::test]
fn a_composition_cleared_to_nothing_ends(cx: &mut TestAppContext) {
    let (editor, cx) = editor("", cx);
    editor.update_in(cx, |editor, window, cx| {
        editor.replace_and_mark_text_in_range(None, "n", None, window, cx);
        editor.replace_and_mark_text_in_range(None, "", None, window, cx);
        editor.type_text("x", cx);
        editor.undo(cx);
        assert_eq!(editor.text(), "", "typing after the cleared mark undoes");
    });
}

impl CodeEditor {
    /// Whether line `line` has a row now.
    fn frame_shows(&self, line: usize) -> bool {
        let hide = super::layout::hidden(
            self.buffer.lines(),
            &super::syntax::folds(&self.buffer),
            &self.folded,
        );
        super::layout::rows(&self.buffer, &hide, &self.marks, |_| Vec::new())
            .contains(&Row::Line(line))
    }
}

#[gpui::test]
fn a_browser_paste_gives_each_cursor_its_line(cx: &mut TestAppContext) {
    let (editor, cx) = editor("a\nb", cx);
    cx.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            let (first, second) = (1..1, 3..3);
            editor.select([first, second], cx);
            EntityInputHandler::paste(editor, ClipboardItem::new_string("1\n2".into()), window, cx);
            assert_eq!(editor.text(), "a1\nb2");
        })
    });
}

#[gpui::test]
fn only_a_focused_editor_blinks(cx: &mut TestAppContext) {
    let (editor, cx) = editor("a\nb", cx);
    let redraws = Rc::new(Cell::new(0));
    let counted = redraws.clone();
    let _count = cx.update(|_, cx| cx.observe(&editor, move |_, _| counted.set(counted.get() + 1)));
    editor.update(cx, |editor, cx| {
        let second = 2..2;
        editor.select([second], cx);
    });
    cx.run_until_parked();
    redraws.set(0);
    cx.executor().advance_clock(Duration::from_secs(3));
    cx.run_until_parked();
    assert_eq!(redraws.get(), 0, "an unfocused editor keeps still");
    cx.update(|window, cx| {
        window.activate_window();
        let focus = editor.read(cx).focus.clone();
        focus.focus(window, cx);
    });
    cx.run_until_parked();
    redraws.set(0);
    cx.executor().advance_clock(Duration::from_secs(3));
    cx.run_until_parked();
    assert!(redraws.get() > 2, "a focused one blinks");
}

#[gpui::test]
fn escape_in_the_find_query_closes_the_box(cx: &mut TestAppContext) {
    use gpui::{
        AppContext as _, Focusable as _, IntoElement, ParentElement as _, Render, Styled as _,
        Window, div,
    };

    use crate::forms::TextInput;

    struct Host {
        query: Entity<TextInput>,
        closed: Rc<Cell<bool>>,
    }
    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let closed = self.closed.clone();
            let find = super::FindWidget::new("find", &self.query, None, 0)
                .on_close(move |_, _| closed.set(true));
            div().size_full().child(find)
        }
    }
    cx.update(Theme::init);
    let closed = Rc::new(Cell::new(false));
    let shut = closed.clone();
    let (host, cx) = cx.add_window_view(move |window, cx| Host {
        query: cx.new(|cx| TextInput::new(window, cx)),
        closed: shut,
    });
    let field = host.read_with(cx, |host, cx| host.query.focus_handle(cx));
    cx.update(|window, cx| window.focus(&field, cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    assert!(closed.get(), "escape closes the find box");
}

/// Bytes of text all undo and redo steps hold.
fn held(editor: &CodeEditor) -> usize {
    editor.history.held(|step| step.text.len())
}

#[gpui::test]
fn compositions_keep_undo_within_its_budget(cx: &mut TestAppContext) {
    let (editor, cx) = editor(&"x".repeat(100), cx);
    editor.update_in(cx, |editor, window, cx| {
        editor.history_bytes = 250;
        for word in ["a", "b", "c", "d"] {
            editor.replace_and_mark_text_in_range(None, word, None, window, cx);
            editor.unmark_text(window, cx);
        }
        assert!(held(editor) <= 250, "{} bytes held", held(editor));
        assert!(editor.history.can_undo(), "the nearest steps stay");
    });
}

#[gpui::test]
fn undo_keeps_redo_within_its_budget(cx: &mut TestAppContext) {
    let (editor, cx) = editor("small", cx);
    editor.update(cx, |editor, cx| {
        editor.history_bytes = 50;
        editor.edit([(0..5, "y".repeat(80))], cx);
        editor.undo(cx);
        assert_eq!(editor.text(), "small");
        assert!(!editor.history.can_redo(), "a redo past the budget went");
    });
}
