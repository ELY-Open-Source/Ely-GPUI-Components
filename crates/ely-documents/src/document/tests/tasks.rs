//! A press on a task box flips its mark alone.

use std::{cell::RefCell, rc::Rc};

use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext};

use super::{MarkdownDocument, MarkdownMode, frames, open, text, type_in};
use crate::DocumentEvent;

/// Presses at the middle of `selector`.
fn press_on(selector: &'static str, cx: &mut VisualTestContext) {
    let at = cx.debug_bounds(selector).expect("drawn").center();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
}

/// Presses task box `n` as drawn.
fn tick(n: usize, cx: &mut VisualTestContext) {
    press_on(
        Box::leak(format!("markdown-task-box-{n}").into_boxed_str()),
        cx,
    );
}

/// Counts the document's change events.
fn changes(document: &Entity<MarkdownDocument>, cx: &mut VisualTestContext) -> Rc<RefCell<usize>> {
    let changes = Rc::new(RefCell::new(0));
    let counted = changes.clone();
    cx.update(|_, cx| {
        cx.subscribe(document, move |_, event: &DocumentEvent, _| {
            if *event == DocumentEvent::Changed {
                *counted.borrow_mut() += 1;
            }
        })
        .detach()
    });
    changes
}

fn undo(document: &Entity<MarkdownDocument>, cx: &mut VisualTestContext) {
    document.update_in(cx, |document, window, cx| {
        document.history(false, window, cx)
    });
    cx.run_until_parked();
}

const PLAN: &str = "# Plan\n\n- [ ] one\n- [x] two\n";

#[gpui::test]
fn a_press_in_preview_flips_one_mark_as_one_step(cx: &mut TestAppContext) {
    let (document, cx) = open(PLAN, MarkdownMode::Preview, cx);
    let changed = changes(&document, cx);
    tick(0, cx);
    assert_eq!(text(&document, cx), "# Plan\n\n- [x] one\n- [x] two\n");
    assert!(*changed.borrow() > 0, "the owner hears the change");
    tick(1, cx);
    assert_eq!(text(&document, cx), "# Plan\n\n- [x] one\n- [ ] two\n");
    undo(&document, cx);
    assert_eq!(text(&document, cx), "# Plan\n\n- [x] one\n- [x] two\n");
    undo(&document, cx);
    assert_eq!(text(&document, cx), PLAN, "each press is one step");
}

#[gpui::test]
fn a_press_in_visual_flips_without_opening_the_block(cx: &mut TestAppContext) {
    let (document, cx) = open(PLAN, MarkdownMode::Visual, cx);
    tick(1, cx);
    assert_eq!(text(&document, cx), "# Plan\n\n- [ ] one\n- [ ] two\n");
    assert!(document.read_with(cx, |document, _| document.open.is_none()));
    undo(&document, cx);
    assert_eq!(text(&document, cx), PLAN);
}

#[gpui::test]
fn nested_and_ordered_boxes_flip_their_own_mark(cx: &mut TestAppContext) {
    let source = "1. [ ] a\n   - [x] b\n     - [ ] c\n2. [X] d\n";
    let (document, cx) = open(source, MarkdownMode::Preview, cx);
    tick(2, cx);
    assert_eq!(
        text(&document, cx),
        "1. [ ] a\n   - [x] b\n     - [x] c\n2. [X] d\n"
    );
    tick(3, cx);
    assert_eq!(
        text(&document, cx),
        "1. [ ] a\n   - [x] b\n     - [x] c\n2. [ ] d\n",
        "a capital X clears"
    );
    tick(1, cx);
    tick(0, cx);
    assert_eq!(
        text(&document, cx),
        "1. [x] a\n   - [ ] b\n     - [x] c\n2. [ ] d\n"
    );
}

#[gpui::test]
fn boxes_in_a_quote_and_an_alert_flip(cx: &mut TestAppContext) {
    for (source, flipped) in [
        (
            "> Quote\n>\n> - [ ] a\n> - [x] b\n",
            "> Quote\n>\n> - [ ] a\n> - [ ] b\n",
        ),
        (
            "> [!NOTE]\n> - [ ] a\n> - [x] b\n",
            "> [!NOTE]\n> - [ ] a\n> - [ ] b\n",
        ),
    ] {
        let (document, cx) = open(source, MarkdownMode::Visual, &mut *cx);
        tick(1, cx);
        assert_eq!(text(&document, cx), flipped);
    }
}

#[gpui::test]
fn a_press_keeps_typing_open_in_a_block_above(cx: &mut TestAppContext) {
    let (document, cx) = open("Intro\n\n- [ ] a\n", MarkdownMode::Visual, cx);
    type_in(&document, Some(0), Some("Intro grown"), cx);
    frames(cx);
    tick(0, cx);
    assert_eq!(text(&document, cx), "Intro grown\n\n- [x] a\n");
    assert!(document.read_with(cx, |document, _| document.open.is_some()));
}

#[gpui::test]
fn the_keyboard_flips_a_focused_box(cx: &mut TestAppContext) {
    let (document, cx) = open("- [ ] a\n", MarkdownMode::Preview, cx);
    let handle = document.read_with(cx, |document, cx| {
        gpui::Focusable::focus_handle(document, cx)
    });
    cx.update(|window, cx| window.focus(&handle, cx));
    cx.update(|window, cx| window.focus_next(cx));
    frames(cx);
    cx.simulate_keystrokes("space");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("space").expect("a key"),
    });
    frames(cx);
    assert_eq!(text(&document, cx), "- [x] a\n");
}

#[gpui::test]
fn a_read_only_document_leaves_its_boxes_alone(cx: &mut TestAppContext) {
    for mode in [MarkdownMode::Preview, MarkdownMode::Visual] {
        let (document, cx) = open(PLAN, mode, &mut *cx);
        let editor = document.read_with(cx, |document, _| document.editor().clone());
        editor.update(cx, |editor, cx| editor.set_read_only(true, cx));
        document.update(cx, |_, cx| cx.notify());
        frames(cx);
        assert!(cx.debug_bounds("markdown-task-box-0").is_none(), "{mode:?}");
        press_on("markdown-task-0", cx);
        assert_eq!(text(&document, cx), PLAN, "{mode:?}");
    }
}

#[gpui::test]
fn a_box_written_with_a_tab_flips(cx: &mut TestAppContext) {
    let (document, cx) = open("- [\t] a\n- [ ] b\n", MarkdownMode::Preview, cx);
    tick(0, cx);
    assert_eq!(text(&document, cx), "- [x] a\n- [ ] b\n");
}

#[gpui::test]
fn the_keyboard_undoes_a_flip_in_preview(cx: &mut TestAppContext) {
    let (document, cx) = open("- [ ] a\n", MarkdownMode::Preview, cx);
    let handle = document.read_with(cx, |document, cx| {
        gpui::Focusable::focus_handle(document, cx)
    });
    cx.update(|window, cx| window.focus(&handle, cx));
    cx.update(|window, cx| window.focus_next(cx));
    frames(cx);
    cx.simulate_keystrokes("space");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("space").expect("a key"),
    });
    frames(cx);
    assert_eq!(text(&document, cx), "- [x] a\n");
    cx.simulate_keystrokes("secondary-z");
    frames(cx);
    assert_eq!(text(&document, cx), "- [ ] a\n");
    cx.simulate_keystrokes("secondary-shift-z");
    frames(cx);
    assert_eq!(text(&document, cx), "- [x] a\n");
    document.update(cx, |document, cx| document.set_text("- [x] a\nmore\n", cx));
    frames(cx);
    cx.simulate_keystrokes("secondary-z");
    frames(cx);
    assert_eq!(
        text(&document, cx),
        "- [x] a\nmore\n",
        "another change is no flip to undo"
    );
}

/// Flips the first box by keyboard in Preview.
fn flip_by_key(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("space");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("space").expect("a key"),
    });
    frames(cx);
}

#[gpui::test]
fn preview_undo_skips_a_host_edit_that_left_the_same_text(cx: &mut TestAppContext) {
    let (document, cx) = open("- [ ] a\n", MarkdownMode::Preview, cx);
    let handle = document.read_with(cx, |document, cx| {
        gpui::Focusable::focus_handle(document, cx)
    });
    cx.update(|window, cx| window.focus(&handle, cx));
    cx.update(|window, cx| window.focus_next(cx));
    frames(cx);
    flip_by_key(cx);
    document.update(cx, |document, cx| document.set_text("- [x] a\nmore\n", cx));
    document.update(cx, |document, cx| document.set_text("- [x] a\n", cx));
    frames(cx);
    cx.simulate_keystrokes("secondary-z");
    frames(cx);
    assert_eq!(text(&document, cx), "- [x] a\n", "the host's step stays");
}

#[gpui::test]
fn a_stray_undo_or_redo_keeps_the_other_way(cx: &mut TestAppContext) {
    let (document, cx) = open("- [ ] a\n", MarkdownMode::Preview, cx);
    let handle = document.read_with(cx, |document, cx| {
        gpui::Focusable::focus_handle(document, cx)
    });
    cx.update(|window, cx| window.focus(&handle, cx));
    cx.update(|window, cx| window.focus_next(cx));
    frames(cx);
    flip_by_key(cx);
    cx.simulate_keystrokes("secondary-shift-z");
    frames(cx);
    cx.simulate_keystrokes("secondary-z");
    frames(cx);
    assert_eq!(
        text(&document, cx),
        "- [ ] a\n",
        "a stray redo keeps the undo"
    );
    cx.simulate_keystrokes("secondary-z");
    frames(cx);
    cx.simulate_keystrokes("secondary-shift-z");
    frames(cx);
    assert_eq!(
        text(&document, cx),
        "- [x] a\n",
        "a stray undo keeps the redo"
    );
}

#[gpui::test]
fn preview_undoes_and_redoes_flips_one_by_one(cx: &mut TestAppContext) {
    let (document, cx) = open("- [ ] a\n", MarkdownMode::Preview, cx);
    let handle = document.read_with(cx, |document, cx| {
        gpui::Focusable::focus_handle(document, cx)
    });
    cx.update(|window, cx| window.focus(&handle, cx));
    cx.update(|window, cx| window.focus_next(cx));
    frames(cx);
    flip_by_key(cx);
    flip_by_key(cx);
    assert_eq!(text(&document, cx), "- [ ] a\n", "two flips");
    for (key, expected) in [
        ("secondary-z", "- [x] a\n"),
        ("secondary-z", "- [ ] a\n"),
        ("secondary-shift-z", "- [x] a\n"),
        ("secondary-shift-z", "- [ ] a\n"),
    ] {
        cx.simulate_keystrokes(key);
        frames(cx);
        assert_eq!(text(&document, cx), expected, "{key}");
    }
}

/// Undoes, or redoes, through Preview's history.
fn preview_step(document: &Entity<MarkdownDocument>, redo: bool, cx: &mut VisualTestContext) {
    document.update_in(cx, |document, window, cx| {
        document.preview_history(redo, window, cx)
    });
    cx.run_until_parked();
}

#[gpui::test]
fn preview_counts_only_the_flips_the_editor_still_holds(cx: &mut TestAppContext) {
    // Every step holds the whole 2 MiB: 64 MiB of undo keeps 32 of 33 flips.
    let source = format!("- [ ] a\n\n{}\n", " ".repeat((2 << 20) - 10));
    let (document, cx) = open(&source, MarkdownMode::Preview, cx);
    for _ in 0..33 {
        tick(0, cx);
    }
    for _ in 0..33 {
        preview_step(&document, false, cx);
    }
    assert!(text(&document, cx).starts_with("- [x] a"), "one flip left");
    preview_step(&document, true, cx);
    assert!(
        text(&document, cx).starts_with("- [ ] a"),
        "an undo with no step left keeps the redo"
    );
}

#[gpui::test]
fn undo_after_a_press_takes_the_flip_before_the_typing_above(cx: &mut TestAppContext) {
    let (document, cx) = open("Intro\n\n- [ ] a\n", MarkdownMode::Visual, cx);
    type_in(&document, Some(0), Some("Intro grown"), cx);
    frames(cx);
    tick(0, cx);
    undo(&document, cx);
    assert_eq!(
        text(&document, cx),
        "Intro grown\n\n- [ ] a\n",
        "the flip first"
    );
    undo(&document, cx);
    assert_eq!(text(&document, cx), "Intro\n\n- [ ] a\n", "then the typing");
}

#[gpui::test]
fn a_preview_undo_while_read_only_keeps_the_flip_to_undo(cx: &mut TestAppContext) {
    let (document, cx) = open("- [ ] a\n", MarkdownMode::Preview, cx);
    tick(0, cx);
    let editor = document.read_with(cx, |document, _| document.editor().clone());
    editor.update(cx, |editor, cx| editor.set_read_only(true, cx));
    preview_step(&document, false, cx);
    assert_eq!(
        text(&document, cx),
        "- [x] a\n",
        "read only refuses the undo"
    );
    editor.update(cx, |editor, cx| editor.set_read_only(false, cx));
    preview_step(&document, false, cx);
    assert_eq!(text(&document, cx), "- [ ] a\n");
}
