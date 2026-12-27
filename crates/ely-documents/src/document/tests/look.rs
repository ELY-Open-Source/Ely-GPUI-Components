use gpui::{TestAppContext, px, rems};

use super::{MarkdownMode, frames, open};
use crate::DocumentLook;
use crate::document::edit::Landing;

/// Sixty short paragraphs, each its own block.
fn long() -> String {
    (0..60).map(|n| format!("Paragraph {n}.\n\n")).collect()
}

#[gpui::test]
fn the_measure_narrows_the_column(cx: &mut TestAppContext) {
    let (document, cx) = open("A paragraph.\n", MarkdownMode::Visual, cx);
    let look = DocumentLook {
        measure: Some(rems(20.)),
        ..DocumentLook::default()
    };
    document.update(cx, |document, cx| document.set_look(look, cx));
    frames(cx);
    let block = cx.debug_bounds("markdown-block-0").expect("drawn");
    assert!(block.size.width <= px(320.0), "{:?}", block.size);
}

#[gpui::test]
fn typewriter_keeps_the_open_block_mid_view(cx: &mut TestAppContext) {
    let (document, cx) = open(&long(), MarkdownMode::Visual, cx);
    let look = DocumentLook {
        typewriter: true,
        ..DocumentLook::default()
    };
    document.update_in(cx, |document, window, cx| {
        document.set_look(look, cx);
        document.open(Some(40), Landing::End, true, window, cx);
        document.list.scroll_to_reveal_item(40);
    });
    frames(cx);
    let (block, view) = document.read_with(cx, |document, _| {
        (
            document.list.bounds_for_item(40),
            document.list.viewport_bounds(),
        )
    });
    let block = block.expect("block 40 is laid out");
    let off = (block.center().y - view.center().y).abs();
    assert!(off < px(4.0), "{off:?} from the middle");
}

#[gpui::test]
fn typewriter_keeps_the_source_caret_mid_view(cx: &mut TestAppContext) {
    let (document, cx) = open(&long(), MarkdownMode::Source, cx);
    let look = DocumentLook {
        typewriter: true,
        ..DocumentLook::default()
    };
    document.update(cx, |document, cx| {
        document.set_look(look, cx);
        document.set_caret(90, 0, cx);
    });
    frames(cx);
    let before = document.read_with(cx, |document, cx| document.top_line(cx));
    let editor = document.read_with(cx, |document, _| document.editor().clone());
    let focus = editor.read_with(cx, gpui::Focusable::focus_handle);
    cx.update(|window, cx| window.focus(&focus, cx));
    cx.simulate_input(
        "









",
    );
    frames(cx);
    let after = document.read_with(cx, |document, cx| document.top_line(cx));
    assert_eq!(after, before + 10, "the view follows the caret");
}

#[gpui::test]
fn the_scale_sizes_source_lines(cx: &mut TestAppContext) {
    let (document, cx) = open("a\n", MarkdownMode::Source, cx);
    let editor = document.read_with(cx, |document, _| document.editor().clone());
    frames(cx);
    let plain = editor.read_with(cx, |editor, _| editor.metrics().line);
    let look = DocumentLook {
        scale: 2.0,
        ..DocumentLook::default()
    };
    document.update(cx, |document, cx| document.set_look(look, cx));
    frames(cx);
    let large = editor.read_with(cx, |editor, _| editor.metrics().line);
    assert!(large > plain * 1.8, "{plain:?} to {large:?}");
}

#[gpui::test]
fn focus_counts_the_open_block_as_the_readers(cx: &mut TestAppContext) {
    let (document, cx) = open(&long(), MarkdownMode::Visual, cx);
    document.update_in(cx, |document, window, cx| {
        document.open(Some(3), Landing::End, true, window, cx)
    });
    assert_eq!(
        document.read_with(cx, |document, cx| document.current_block(cx)),
        3
    );
}

fn typewriter() -> DocumentLook {
    DocumentLook {
        typewriter: true,
        ..DocumentLook::default()
    }
}

/// How far block `ix` sits from mid-view.
fn off_middle(
    document: &gpui::Entity<super::MarkdownDocument>,
    ix: usize,
    cx: &mut gpui::VisualTestContext,
) -> gpui::Pixels {
    document.read_with(cx, |document, _| {
        let mut block = document.list.bounds_for_item(ix).expect("laid out");
        if ix == 0 {
            block.origin.y += document.room;
            block.size.height -= document.room;
        }
        if ix == document.parsed.blocks.len() {
            block.size.height -= document.room;
        }
        (block.center().y - document.list.viewport_bounds().center().y).abs()
    })
}

#[gpui::test]
fn an_open_block_takes_the_scale(cx: &mut TestAppContext) {
    let (document, cx) = open("A paragraph.\n", MarkdownMode::Visual, cx);
    document.update_in(cx, |document, window, cx| {
        document.open(Some(0), Landing::End, true, window, cx)
    });
    frames(cx);
    let plain = document
        .read_with(cx, |document, _| document.list.bounds_for_item(0))
        .expect("laid out");
    let large = DocumentLook {
        scale: 2.0,
        ..DocumentLook::default()
    };
    document.update(cx, |document, cx| document.set_look(large, cx));
    frames(cx);
    let scaled = document
        .read_with(cx, |document, _| document.list.bounds_for_item(0))
        .expect("laid out");
    assert!(
        scaled.size.height > plain.size.height * 1.5,
        "{plain:?} to {scaled:?}"
    );
}

#[gpui::test]
fn a_resize_centers_the_block_again(cx: &mut TestAppContext) {
    let (document, cx) = open(&long(), MarkdownMode::Visual, cx);
    document.update_in(cx, |document, window, cx| {
        document.set_look(typewriter(), cx);
        document.open(Some(40), Landing::End, true, window, cx);
        document.list.scroll_to_reveal_item(40);
    });
    frames(cx);
    cx.simulate_resize(gpui::size(px(1000.0), px(400.0)));
    frames(cx);
    assert!(off_middle(&document, 40, cx) < px(4.0));
}

#[gpui::test]
fn the_first_and_last_blocks_center(cx: &mut TestAppContext) {
    let (document, cx) = open(&long(), MarkdownMode::Visual, cx);
    document.update_in(cx, |document, window, cx| {
        document.set_look(typewriter(), cx);
        document.open(Some(0), Landing::End, true, window, cx);
    });
    frames(cx);
    let first = off_middle(&document, 0, cx);
    assert!(first < px(4.0), "the first is {first:?} off");
    document.update_in(cx, |document, window, cx| {
        document.open(Some(59), Landing::End, true, window, cx);
        document.list.scroll_to_reveal_item(59);
    });
    frames(cx);
    assert!(off_middle(&document, 59, cx) < px(4.0), "the last");
}

#[gpui::test]
fn the_last_source_line_centers_and_a_resize_follows(cx: &mut TestAppContext) {
    let (document, cx) = open(&long(), MarkdownMode::Source, cx);
    document.update(cx, |document, cx| {
        document.set_look(typewriter(), cx);
        document.set_caret(119, 0, cx);
    });
    frames(cx);
    let top = document.read_with(cx, |document, cx| document.top_line(cx));
    assert!(
        top > 80,
        "top {top}: the last line is mid-view, not at the bottom"
    );
    cx.simulate_resize(gpui::size(px(1000.0), px(400.0)));
    frames(cx);
    let resized = document.read_with(cx, |document, cx| document.top_line(cx));
    let editor = document.read_with(cx, |document, _| document.editor().clone());
    let (line, height) = editor.read_with(cx, |editor, _| {
        (editor.metrics().line, editor.metrics().height)
    });
    let half = (height / line / 2.0).floor() as usize;
    let middle = 119 - half;
    assert!(
        resized.abs_diff(middle) <= 1,
        "top {top} to {resized}; mid-view is {middle}"
    );
}

/// Typewriter source, caret on line 60 of 120.
fn centered_source(
    cx: &mut TestAppContext,
) -> (
    gpui::Entity<super::MarkdownDocument>,
    &mut gpui::VisualTestContext,
) {
    let text: String = (0..120).map(|n| format!("Line {n}.\n")).collect();
    let (document, cx) = open(&text, MarkdownMode::Source, cx);
    document.update(cx, |document, cx| {
        document.set_look(typewriter(), cx);
        document.set_caret(60, 0, cx);
    });
    frames(cx);
    (document, cx)
}

#[gpui::test]
fn source_lines_below_the_center_draw(cx: &mut TestAppContext) {
    let (_, cx) = centered_source(cx);
    let caret = cx.debug_bounds("editor-line-60").expect("caret line");
    let next = cx.debug_bounds("editor-line-61").expect("the line below");
    assert!(next.top() >= caret.bottom() - px(1.0));
}

#[gpui::test]
fn platform_text_queries_meet_the_drawn_line(cx: &mut TestAppContext) {
    use gpui::EntityInputHandler as _;
    let (document, cx) = centered_source(cx);
    let drawn = cx.debug_bounds("editor-line-60").expect("caret line");
    let editor = document.read_with(cx, |document, _| document.editor().clone());
    let (anchor, line) = editor.update_in(cx, |editor, window, cx| {
        let at = editor.text()[..editor.primary().head]
            .encode_utf16()
            .count();
        let anchor = editor.bounds_for_range(at..at, gpui::Bounds::default(), window, cx);
        let point = gpui::point(editor.metrics().left, drawn.center().y);
        let index = editor.character_index_for_point(point, window, cx);
        let line = index.map(|at| editor.buffer().line_of(editor.byte_range(&(at..at)).start));
        (anchor.expect("anchor"), line)
    });
    assert!(
        (anchor.top() - drawn.top()).abs() < px(2.0),
        "{anchor:?} vs {drawn:?}"
    );
    assert_eq!(line, Some(60));
}

#[gpui::test]
fn switching_to_visual_centers_the_caret_block(cx: &mut TestAppContext) {
    let (document, cx) = open(&long(), MarkdownMode::Source, cx);
    document.update(cx, |document, cx| {
        document.set_look(typewriter(), cx);
        document.set_caret(100, 0, cx);
    });
    frames(cx);
    document.update_in(cx, |document, window, cx| {
        document.set_mode(MarkdownMode::Visual, window, cx)
    });
    frames(cx);
    let off = off_middle(&document, 50, cx);
    assert!(off < px(4.0), "{off:?} from the middle");
}

/// How far line 100 sits from mid-view.
fn source_off(
    document: &gpui::Entity<super::MarkdownDocument>,
    cx: &mut gpui::VisualTestContext,
) -> gpui::Pixels {
    let drawn = cx.debug_bounds("editor-line-100").expect("line drawn");
    let editor = document.read_with(cx, |document, _| document.editor().clone());
    let middle = editor.read_with(cx, |editor, _| {
        editor.metrics().top + editor.metrics().height / 2.0
    });
    (drawn.center().y - middle).abs()
}

/// Typewriter source, caret on line 100.
fn source_at_100(
    cx: &mut TestAppContext,
) -> (
    gpui::Entity<super::MarkdownDocument>,
    &mut gpui::VisualTestContext,
) {
    let (document, cx) = open(&long(), MarkdownMode::Source, cx);
    document.update(cx, |document, cx| {
        document.set_look(typewriter(), cx);
        document.set_caret(100, 0, cx);
    });
    frames(cx);
    (document, cx)
}

#[gpui::test]
fn a_mode_round_trip_centers_the_source_line(cx: &mut TestAppContext) {
    let (document, cx) = source_at_100(cx);
    for mode in [MarkdownMode::Visual, MarkdownMode::Source] {
        document.update_in(cx, |document, window, cx| {
            document.set_mode(mode, window, cx)
        });
        frames(cx);
    }
    let off = source_off(&document, cx);
    assert!(off < px(4.0), "{off:?} from the middle");
}

#[gpui::test]
fn revealing_the_caret_line_keeps_it_centered(cx: &mut TestAppContext) {
    let (document, cx) = source_at_100(cx);
    document.update_in(cx, |document, window, cx| document.reveal(100, window, cx));
    frames(cx);
    let off = source_off(&document, cx);
    assert!(off < px(4.0), "{off:?} from the middle");
}

#[gpui::test]
fn a_small_resize_centers_the_source_line(cx: &mut TestAppContext) {
    let (document, cx) = source_at_100(cx);
    cx.simulate_resize(gpui::size(px(1000.0), px(1070.0)));
    frames(cx);
    let off = source_off(&document, cx);
    assert!(off < px(4.0), "{off:?} from the middle");
}

#[gpui::test]
fn source_numbers_its_lines_when_asked(cx: &mut TestAppContext) {
    let (document, cx) = open("One\nTwo\n", MarkdownMode::Source, cx);
    let numbers = |cx: &mut gpui::VisualTestContext| {
        document.read_with(cx, |document, cx| document.editor.read(cx).numbers())
    };
    assert_eq!(
        numbers(cx),
        crate::editor::LineNumbers::Hidden,
        "off at first"
    );
    let look = DocumentLook {
        line_numbers: true,
        ..DocumentLook::default()
    };
    document.update(cx, |document, cx| document.set_look(look, cx));
    assert_eq!(numbers(cx), crate::editor::LineNumbers::Absolute);
    document.update(cx, |document, cx| {
        document.set_look(DocumentLook::default(), cx)
    });
    assert_eq!(numbers(cx), crate::editor::LineNumbers::Hidden);
}

#[gpui::test]
fn a_zoomed_task_box_matches_its_text(cx: &mut TestAppContext) {
    use crate::theme::{ActiveTheme, TextSize};
    let note = "a[^1]\n\n[^1]:\n    - above\n    - [ ] note\n";
    for (source, size) in [
        ("- above\n- [ ] body\n", TextSize::Base),
        (note, TextSize::Sm),
    ] {
        for mode in [MarkdownMode::Visual, MarkdownMode::Preview] {
            let (document, cx) = open(source, mode, &mut *cx);
            let look = DocumentLook {
                scale: 1.5,
                ..DocumentLook::default()
            };
            document.update(cx, |document, cx| document.set_look(look, cx));
            frames(cx);
            let text =
                cx.update(|window, cx| cx.theme().text_size(size).to_pixels(window.rem_size()));
            let task = cx.debug_bounds("markdown-task-1").expect("drawn");
            assert_eq!(task.size.width, text * 1.5, "{mode:?} {size:?}: {task:?}");
            // The first item's line scales with its text.
            let line = cx
                .debug_bounds("markdown-bullet-0")
                .expect("drawn")
                .size
                .height;
            let off = (line - text * 1.5 * crate::render::LINE).abs();
            assert!(off < px(0.5), "{mode:?} {size:?}: {line:?}");
        }
    }
}

/// Typewriter visual, the first block centered; block 4 below mid-view, and where to press it.
fn below_middle(
    cx: &mut TestAppContext,
) -> (
    gpui::Entity<super::MarkdownDocument>,
    &mut gpui::VisualTestContext,
    gpui::Point<gpui::Pixels>,
) {
    let (document, cx) = open(&long(), MarkdownMode::Visual, cx);
    document.update(cx, |document, cx| document.set_look(typewriter(), cx));
    frames(cx);
    let off = off_middle(&document, 4, cx);
    assert!(off > px(40.0), "block 4 is {off:?} off");
    let block = cx.debug_bounds("markdown-block-4").expect("drawn");
    let at = gpui::point(block.left() + px(4.0), block.top() + px(4.0));
    (document, cx, at)
}

/// Where block 4's top is drawn: a scroll moves it, a field growing below it does not.
fn top(cx: &mut gpui::VisualTestContext) -> gpui::Pixels {
    cx.debug_bounds("markdown-block-4")
        .or_else(|| cx.debug_bounds("markdown-open"))
        .expect("drawn")
        .top()
}

/// The open field's selection.
fn picked(
    document: &gpui::Entity<super::MarkdownDocument>,
    cx: &mut gpui::VisualTestContext,
) -> std::ops::Range<usize> {
    document.read_with(cx, |document, cx| {
        let open = document.open.as_ref().expect("a field is open");
        open.input.read(cx).selection()
    })
}

#[gpui::test]
fn a_held_press_centers_on_its_release(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton};
    let (document, cx, at) = below_middle(cx);
    let before = top(cx);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    frames(cx);
    let held = top(cx);
    assert!(
        (held - before).abs() < px(1.0),
        "{before:?} to {held:?} while held"
    );
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    frames(cx);
    let off = off_middle(&document, 4, cx);
    assert!(off < px(4.0), "{off:?} from the middle after the release");
    assert!(picked(&document, cx).is_empty(), "a click leaves a caret");
}

#[gpui::test]
fn a_drag_selection_stays_put_until_typing(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton};
    let (document, cx, at) = below_middle(cx);
    let before = top(cx);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    let next = cx.debug_bounds("markdown-block-6").expect("drawn").center();
    cx.simulate_mouse_move(next, MouseButton::Left, Modifiers::none());
    frames(cx);
    let held = top(cx);
    assert!(
        (held - before).abs() < px(1.0),
        "{before:?} to {held:?} while dragged"
    );
    cx.simulate_mouse_up(next, MouseButton::Left, Modifiers::none());
    frames(cx);
    assert!(!picked(&document, cx).is_empty(), "the drag selected");
    let lifted = top(cx);
    assert!(
        (lifted - before).abs() < px(1.0),
        "{before:?} to {lifted:?} after the drag"
    );
    cx.simulate_input("x");
    frames(cx);
    let typed = off_middle(&document, 4, cx);
    assert!(typed < px(4.0), "{typed:?} from the middle after typing");
}

#[gpui::test]
fn a_right_release_leaves_the_left_press_held(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton};
    let (_, cx, at) = below_middle(cx);
    let before = top(cx);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    frames(cx);
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    frames(cx);
    let held = top(cx);
    assert!((held - before).abs() < px(1.0), "{before:?} to {held:?}");
}

#[gpui::test]
fn a_mode_switch_ends_a_held_press(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton};
    let (document, cx, at) = below_middle(cx);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    frames(cx);
    document.update_in(cx, |document, window, cx| {
        document.set_mode(MarkdownMode::Source, window, cx)
    });
    frames(cx);
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    document.update_in(cx, |document, window, cx| {
        document.set_mode(MarkdownMode::Visual, window, cx)
    });
    frames(cx);
    let ix = document.read_with(cx, |document, cx| document.current_block(cx));
    let off = off_middle(&document, ix, cx);
    assert!(off < px(4.0), "block {ix} is {off:?} from the middle");
}

#[gpui::test]
fn a_kept_drag_lapses_once_another_block_opens(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton};
    let (document, cx, at) = below_middle(cx);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    let next = cx.debug_bounds("markdown-block-6").expect("drawn").center();
    cx.simulate_mouse_move(next, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(next, MouseButton::Left, Modifiers::none());
    frames(cx);
    assert!(!picked(&document, cx).is_empty(), "the drag selected");
    let kept = document.read_with(cx, |document, cx| document.current_block(cx));
    for ix in [kept + 8, kept] {
        document.update_in(cx, |document, window, cx| {
            document.open(Some(ix), Landing::End, true, window, cx)
        });
        frames(cx);
    }
    let off = off_middle(&document, kept, cx);
    assert!(
        off < px(4.0),
        "block {kept} is {off:?} from the middle on return"
    );
}

#[gpui::test]
fn a_held_press_lapses_once_the_keyboard_opens_another_block(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton};
    let (document, cx, at) = below_middle(cx);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    frames(cx);
    document.update_in(cx, |document, window, cx| {
        document.open(Some(12), Landing::End, true, window, cx)
    });
    frames(cx);
    let off = off_middle(&document, 12, cx);
    assert!(off < px(4.0), "block 12 is {off:?} from the middle");
}

#[gpui::test]
fn a_stray_release_keeps_no_keyboard_selection(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton};
    let (document, cx) = open(&long(), MarkdownMode::Visual, cx);
    document.update_in(cx, |document, window, cx| {
        document.open(Some(4), Landing::End, true, window, cx);
        let input = document.open.as_ref().expect("open").input.clone();
        input.update(cx, |input, cx| {
            let end = input.text().len();
            input.select_from(0, end, cx)
        });
    });
    frames(cx);
    let at = cx.debug_bounds("markdown-open").expect("drawn").center();
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    document.update(cx, |document, cx| document.set_look(typewriter(), cx));
    frames(cx);
    assert!(!picked(&document, cx).is_empty(), "the selection stays");
    let off = off_middle(&document, 4, cx);
    assert!(
        off < px(4.0),
        "{off:?} from the middle once typewriter is on"
    );
}

#[gpui::test]
fn a_move_after_a_right_click_leaves_the_left_press_held(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton};
    let (_, cx, at) = below_middle(cx);
    let before = top(cx);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    frames(cx);
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_move(at, None, Modifiers::none());
    frames(cx);
    let held = top(cx);
    assert!((held - before).abs() < px(1.0), "{before:?} to {held:?}");
}

#[gpui::test]
fn a_drag_upward_stays_put(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton};
    let (document, cx, _) = below_middle(cx);
    let block = cx.debug_bounds("markdown-block-6").expect("drawn");
    let at = gpui::point(block.left() + px(4.0), block.top() + px(4.0));
    let before = block.top();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    let up = cx.debug_bounds("markdown-block-4").expect("drawn").center();
    cx.simulate_mouse_move(up, MouseButton::Left, Modifiers::none());
    frames(cx);
    cx.simulate_mouse_up(up, MouseButton::Left, Modifiers::none());
    frames(cx);
    assert!(!picked(&document, cx).is_empty(), "the drag selected");
    let field = cx.debug_bounds("markdown-open").expect("drawn");
    let below = cx.debug_bounds("markdown-block-7").expect("drawn");
    assert!(
        field.top() < before && below.top() > before,
        "{field:?} {below:?} around {before:?}"
    );
    let off = off_middle(&document, 4, cx);
    assert!(off > px(40.0), "the field moved to the middle: {off:?} off");
}

#[gpui::test]
fn typing_during_a_held_press_centers(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton};
    let (document, cx, at) = below_middle(cx);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    frames(cx);
    cx.simulate_input("x");
    frames(cx);
    let off = off_middle(&document, 4, cx);
    assert!(off < px(4.0), "{off:?} from the middle after typing");
}

/// Types in block 8 of `source`, then holds a press on block 4; block 4's top before and while held.
fn held_after_typing<'a>(
    source: &str,
    cx: &'a mut TestAppContext,
) -> (
    gpui::Entity<super::MarkdownDocument>,
    &'a mut gpui::VisualTestContext,
    gpui::Point<gpui::Pixels>,
    [gpui::Pixels; 2],
) {
    use gpui::{Modifiers, MouseButton};
    let (document, cx) = open(source, MarkdownMode::Visual, cx);
    document.update_in(cx, |document, window, cx| {
        document.set_look(typewriter(), cx);
        document.open(Some(8), Landing::End, true, window, cx);
    });
    frames(cx);
    cx.simulate_input("x");
    frames(cx);
    let off = off_middle(&document, 4, cx);
    assert!(off > px(40.0), "block 4 is {off:?} off");
    let block = cx.debug_bounds("markdown-block-4").expect("drawn");
    let at = gpui::point(block.left() + px(4.0), block.top() + px(4.0));
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    frames(cx);
    let written = document.read_with(cx, |document, cx| {
        document.editor.read(cx).text().contains("Paragraph 8.x")
    });
    assert!(written, "the press wrote block 8 back");
    let ix = document.read_with(cx, |document, cx| {
        assert!(document.open.is_some(), "the pressed block opened");
        document.current_block(cx)
    });
    assert_eq!(ix, 4);
    let held = top(cx);
    (document, cx, at, [block.top(), held])
}

#[gpui::test]
fn a_press_that_writes_a_block_back_stays_held(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton};
    let (document, cx, at, [before, held]) = held_after_typing(&long(), cx);
    assert!((held - before).abs() < px(1.0), "{before:?} to {held:?}");
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    frames(cx);
    let off = off_middle(&document, 4, cx);
    assert!(off < px(4.0), "{off:?} from the middle after the release");
}

#[gpui::test]
fn a_press_that_waits_for_a_long_read_stays_held(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton};
    // Past `AT_ONCE` the pressed block opens once the write-back is read.
    let code = "x".repeat(super::super::AT_ONCE);
    let source = format!("{}```\n{code}\n```\n", long());
    let (document, cx, at, [before, held]) = held_after_typing(&source, cx);
    assert!((held - before).abs() < px(1.0), "{before:?} to {held:?}");
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    frames(cx);
    let off = off_middle(&document, 4, cx);
    assert!(off < px(4.0), "{off:?} from the middle after the release");
}

#[gpui::test]
fn a_refused_write_counts_no_change(cx: &mut TestAppContext) {
    let (document, cx) = open(&long(), MarkdownMode::Visual, cx);
    let to_come = |document: &gpui::Entity<super::MarkdownDocument>,
                   cx: &mut gpui::VisualTestContext| {
        cx.run_until_parked();
        document.read_with(cx, |document, _| document.version() - document.edits)
    };
    document.update_in(cx, |document, window, cx| {
        document.open(Some(8), Landing::End, true, window, cx);
        let input = document.open.as_ref().expect("open").input.clone();
        // What is left opens the text it stood for.
        input.update(cx, |input, cx| input.set_text("Paragraph", cx));
        document
            .editor
            .update(cx, |editor, cx| editor.set_read_only(true, cx));
        assert!(document.commit(cx).is_none(), "refused");
    });
    assert_eq!(to_come(&document, cx), 0, "a refused write-back");
    document.update(cx, |document, cx| {
        document.replace(vec![(0..9, "Section".to_string())], cx)
    });
    assert_eq!(to_come(&document, cx), 0, "a refused replacement");
    assert_eq!(super::text(&document, cx), long());
}
