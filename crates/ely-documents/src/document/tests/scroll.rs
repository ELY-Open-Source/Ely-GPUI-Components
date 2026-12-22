//! A long document's bar shows its place and moves it.

use gpui::{Modifiers, MouseButton, ScrollDelta, ScrollEvent, TestAppContext, point, px};

use super::{MarkdownMode, frames, open};

fn long() -> String {
    (0..300).map(|n| format!("Paragraph {n}.\n\n")).collect()
}

fn the_thumb_follows_and_drags(mode: MarkdownMode, cx: &mut TestAppContext) {
    let (document, cx) = open(&long(), mode, cx);
    frames(cx);
    let view = cx.update(|window, _| window.viewport_size());
    let before = cx.debug_bounds("scrollbar-thumb").expect("a thumb");
    assert!(
        before.size.height < view.height / 2.0,
        "{before:?} in {view:?}"
    );
    cx.simulate_event(ScrollEvent {
        position: point(view.width / 2.0, view.height / 2.0),
        delta: ScrollDelta::Pixels(point(px(0.), px(-800.))),
        ..Default::default()
    });
    frames(cx);
    let wheeled = cx.debug_bounds("scrollbar-thumb").expect("a thumb");
    assert!(wheeled.top() > before.top(), "{wheeled:?} after {before:?}");
    let top = |cx: &mut gpui::VisualTestContext| {
        document.read_with(cx, |document, cx| match mode {
            MarkdownMode::Source => document.editor.read(cx).scroll_handle().offset().y,
            _ => document.list.scroll_px_offset_for_scrollbar().y,
        })
    };
    let at = top(cx);
    let grip = wheeled.center();
    cx.simulate_mouse_down(grip, MouseButton::Left, Modifiers::none());
    // The first move starts the drag, the next anchor it.
    for down in [10., 20., 140.] {
        let to = grip + point(px(0.), px(down));
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    }
    let to = grip + point(px(0.), px(140.));
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    frames(cx);
    assert!(
        top(cx) < at - px(400.),
        "dragging the thumb down scrolls: {:?} then {at:?}",
        top(cx)
    );
}

#[gpui::test]
fn visual_has_a_bar(cx: &mut TestAppContext) {
    the_thumb_follows_and_drags(MarkdownMode::Visual, cx);
}

#[gpui::test]
fn source_has_a_bar(cx: &mut TestAppContext) {
    the_thumb_follows_and_drags(MarkdownMode::Source, cx);
}

/// Presses the thumb and drags it `downs` below.
fn drag_thumb(downs: &[f32], cx: &mut gpui::VisualTestContext) {
    let grip = cx
        .debug_bounds("scrollbar-thumb")
        .expect("a thumb")
        .center();
    cx.simulate_mouse_move(grip, None, Modifiers::none());
    frames(cx);
    cx.simulate_mouse_down(grip, MouseButton::Left, Modifiers::none());
    for down in downs {
        let to = grip + point(px(0.), px(*down));
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        frames(cx);
    }
    let last = downs.last().copied().unwrap_or(0.);
    cx.simulate_mouse_up(
        grip + point(px(0.), px(last)),
        MouseButton::Left,
        Modifiers::none(),
    );
    frames(cx);
}

#[gpui::test]
fn a_short_document_has_no_bar(cx: &mut TestAppContext) {
    let (_, cx) = open("Short paragraph.", MarkdownMode::Preview, cx);
    frames(cx);
    assert!(cx.debug_bounds("scrollbar-thumb").is_none());
}

#[gpui::test]
fn dragging_past_the_end_shows_a_tall_last_block_whole(cx: &mut TestAppContext) {
    let lines: String = (0..300).map(|n| format!("Line {n}\n")).collect();
    let text = format!("{}\n```text\n{lines}```\n", long());
    let (document, cx) = open(&text, MarkdownMode::Preview, cx);
    frames(cx);
    drag_thumb(&[10., 20., 60., 240., 900., 1600.], cx);
    document.read_with(cx, |document, _| {
        let list = &document.list;
        let tail = (0..list.item_count())
            .rev()
            .find_map(|ix| list.bounds_for_item(ix).filter(|b| b.size.height > px(0.)))
            .expect("the code block measured");
        let view = list.viewport_bounds();
        assert!(
            tail.bottom() <= view.bottom() + px(1.),
            "{tail:?} past {view:?}"
        );
    });
}

#[gpui::test]
fn the_thumb_leaves_the_source_selection(cx: &mut TestAppContext) {
    let (document, cx) = open(&long(), MarkdownMode::Source, cx);
    frames(cx);
    let before = document.read_with(cx, |document, cx| document.editor.read(cx).primary());
    drag_thumb(&[10., 20., 140.], cx);
    let after = document.read_with(cx, |document, cx| document.editor.read(cx).primary());
    assert_eq!(after, before);
}

#[gpui::test]
fn pressing_the_thumb_opens_no_block(cx: &mut TestAppContext) {
    let (document, cx) = open(&long(), MarkdownMode::Visual, cx);
    frames(cx);
    drag_thumb(&[], cx);
    document.read_with(cx, |document, _| assert!(document.open.is_none()));
}

/// How strongly the thumb under the pointer is painted.
fn hovered_alpha(cx: &mut gpui::VisualTestContext) -> f32 {
    let thumb = cx.debug_bounds("scrollbar-thumb").expect("a thumb");
    cx.simulate_mouse_move(thumb.center(), None, Modifiers::none());
    frames(cx);
    cx.update(|window, _| {
        let bounds = thumb.scale(window.scale_factor());
        let quads = window.painted_quads().into_iter();
        let ours = quads.filter(|quad| quad.bounds == bounds);
        let colors = ours.filter_map(|quad| quad.background.as_solid());
        colors.map(|color| color.a).fold(0.0, f32::max)
    })
}

#[gpui::test]
fn the_thumb_shows_under_the_pointer(cx: &mut TestAppContext) {
    let (_, cx) = open(&long(), MarkdownMode::Source, cx);
    frames(cx);
    let alpha = hovered_alpha(cx);
    assert!(alpha > 0.1, "alpha {alpha}");
}

#[gpui::test]
fn a_drag_up_from_a_tall_blocks_end_moves(cx: &mut TestAppContext) {
    let lines: String = (0..300).map(|n| format!("Line {n}\n")).collect();
    let (document, cx) = open(&format!("```text\n{lines}```\n"), MarkdownMode::Preview, cx);
    frames(cx);
    drag_thumb(&[10., 20., 60., 240., 900., 1600.], cx);
    let top = |cx: &mut gpui::VisualTestContext| {
        document.read_with(cx, |document, _| {
            document.list.scroll_px_offset_for_scrollbar().y
        })
    };
    let bottom = top(cx);
    drag_thumb(&[-10., -20., -120.], cx);
    assert!(top(cx) > bottom + px(200.), "{:?} from {bottom:?}", top(cx));
}

#[gpui::test]
fn a_held_drag_turns_back_up_from_a_tall_blocks_end(cx: &mut TestAppContext) {
    let lines: String = (0..300).map(|n| format!("Line {n}\n")).collect();
    let (document, cx) = open(&format!("```text\n{lines}```\n"), MarkdownMode::Preview, cx);
    frames(cx);
    let grip = cx
        .debug_bounds("scrollbar-thumb")
        .expect("a thumb")
        .center();
    cx.simulate_mouse_move(grip, None, Modifiers::none());
    frames(cx);
    cx.simulate_mouse_down(grip, MouseButton::Left, Modifiers::none());
    let low =
        document.read_with(cx, |document, _| document.list.viewport_bounds().bottom()) - px(100.);
    for y in [grip.y + px(10.), grip.y + px(20.), low, low - px(120.)] {
        cx.simulate_mouse_move(point(grip.x, y), MouseButton::Left, Modifiers::none());
        frames(cx);
    }
    let top = document.read_with(cx, |document, _| {
        document.list.scroll_px_offset_for_scrollbar().y
    });
    let end = document.read_with(cx, |document, _| {
        -document.list.max_offset_for_scrollbar().y
    });
    cx.simulate_mouse_up(
        point(grip.x, low - px(120.)),
        MouseButton::Left,
        Modifiers::none(),
    );
    assert!(top > end + px(200.), "{top:?} still at the end {end:?}");
}

#[gpui::test]
fn the_range_holds_after_the_end_is_visited(cx: &mut TestAppContext) {
    let (document, cx) = open(&long(), MarkdownMode::Preview, cx);
    frames(cx);
    let before = cx.debug_bounds("scrollbar-thumb").expect("a thumb");
    drag_thumb(&[10., 20., 1600.], cx);
    drag_thumb(&[-10., -20., -1600.], cx);
    let after = cx.debug_bounds("scrollbar-thumb").expect("a thumb");
    assert!(
        (after.size.height - before.size.height).abs() <= px(2.),
        "{before:?} became {after:?}"
    );
    let travel = document.read_with(cx, |document, _| {
        document.list.viewport_bounds().size.height
    }) - after.size.height;
    drag_thumb(&[10., 20., 20. + f32::from(travel) / 2.], cx);
    let (middle, end) = document.read_with(cx, |document, _| {
        let list = &document.list;
        (list.logical_scroll_top().item_ix, list.item_count())
    });
    // Halfway sits near the middle of what scrolls.
    assert!(
        middle.abs_diff(end * 44 / 100) <= end / 20,
        "item {middle} of {end}"
    );
}

/// Pad pixels, mouse lines, two text sizes.
const WHEELS: [(f32, ScrollDelta); 3] = [
    (1.0, ScrollDelta::Pixels(point(px(0.), px(-200.)))),
    (1.0, ScrollDelta::Lines(point(0., -3.))),
    (2.0, ScrollDelta::Lines(point(0., -3.))),
];

/// Wheels over the left margin, the column, then the bar.
fn the_margins_scroll_once(
    mode: MarkdownMode,
    wheels: &[(f32, ScrollDelta)],
    cx: &mut TestAppContext,
) {
    let (document, cx) = open(&long(), mode, cx);
    let view = cx.update(|window, _| window.viewport_size());
    let top = |cx: &mut gpui::VisualTestContext| {
        document.read_with(cx, |document, cx| match mode {
            MarkdownMode::Source => document.editor.read(cx).scroll_handle().offset().y,
            _ => document.list.scroll_px_offset_for_scrollbar().y,
        })
    };
    for &(scale, delta) in wheels {
        document.update(cx, |document, cx| {
            let look = crate::DocumentLook {
                measure: Some(gpui::rems(20.)),
                scale,
                ..document.look.clone()
            };
            document.set_look(look, cx)
        });
        frames(cx);
        let mut at = top(cx);
        let mut moved = Vec::new();
        for x in [px(8.), view.width / 2.0, view.width - px(4.)] {
            cx.simulate_event(ScrollEvent {
                position: point(x, view.height / 2.0),
                delta,
                ..Default::default()
            });
            frames(cx);
            let now = top(cx);
            moved.push(at - now);
            at = now;
        }
        let said = format!("{delta:?} at {scale}x: {moved:?}");
        assert!(moved[0] > px(0.), "a margin scrolls: {said}");
        assert_eq!(
            moved[1], moved[0],
            "the column scrolls once, as far: {said}"
        );
        assert_eq!(moved[2], moved[0], "the bar scrolls as far: {said}");
    }
}

#[gpui::test]
fn visual_margins_scroll(cx: &mut TestAppContext) {
    the_margins_scroll_once(MarkdownMode::Visual, &WHEELS, cx);
}

#[gpui::test]
fn source_margins_scroll(cx: &mut TestAppContext) {
    // Shift and the wheel: the code scrolls down.
    let sideways = (1.0, ScrollDelta::Lines(point(-3., 0.)));
    let wheels = [WHEELS[0], WHEELS[1], WHEELS[2], sideways];
    the_margins_scroll_once(MarkdownMode::Source, &wheels, cx);
}

fn scrolls_by_pixels_between_its_ends(mode: MarkdownMode, cx: &mut TestAppContext) {
    let (document, cx) = open(&long(), mode, cx);
    frames(cx);
    let at = |cx: &mut gpui::VisualTestContext| {
        frames(cx);
        document.read_with(cx, |document, cx| document.scrolled(cx))
    };
    let by = |down: f32, cx: &mut gpui::VisualTestContext| {
        document.update(cx, |document, cx| document.scroll_by(px(down), cx))
    };
    let caret = document.read_with(cx, |document, cx| document.caret(cx));
    let (top, most) = at(cx);
    assert!(top == px(0.) && most > px(100.), "{top:?} of {most:?}");
    by(-50., cx);
    assert_eq!(at(cx).0, px(0.), "nothing above the top");
    by(120., cx);
    by(30., cx);
    assert_eq!(at(cx).0, px(150.), "two steps before one frame add up");
    by(-40., cx);
    assert_eq!(at(cx).0, px(110.));
    // Blocks are measured as they near.
    for _ in 0..200 {
        by(400., cx);
        let (now, most) = at(cx);
        if most - now < px(0.5) {
            break;
        }
    }
    let end = at(cx);
    assert!(end.1 - end.0 < px(0.5), "the end is reached: {end:?}");
    let shown = document.read_with(cx, |document, cx| document.top_line(cx));
    assert!(shown > 500, "the last paragraphs show: line {shown}");
    for _ in 0..3 {
        by(40., cx);
        assert_eq!(at(cx), end, "and holds, to the last bit");
    }
    by(-40., cx);
    let up = at(cx);
    assert!(
        (end.0 - up.0 - px(40.)).abs() < px(0.5),
        "{up:?} from {end:?}"
    );
    let after = document.read_with(cx, |document, cx| document.caret(cx));
    assert_eq!(after, caret, "the caret stays");
}

#[gpui::test]
fn visual_scrolls_by_pixels(cx: &mut TestAppContext) {
    scrolls_by_pixels_between_its_ends(MarkdownMode::Visual, cx);
}

#[gpui::test]
fn source_scrolls_by_pixels(cx: &mut TestAppContext) {
    scrolls_by_pixels_between_its_ends(MarkdownMode::Source, cx);
}

#[gpui::test]
fn one_long_step_stays_within_the_measured_text(cx: &mut TestAppContext) {
    let (document, cx) = open(&long(), MarkdownMode::Visual, cx);
    frames(cx);
    let line = |cx: &mut gpui::VisualTestContext| {
        frames(cx);
        document.read_with(cx, |document, cx| document.top_line(cx))
    };
    document.update(cx, |document, cx| document.scroll_by(px(10_000.), cx));
    let first = line(cx);
    assert!(first > 0 && first < 200, "no jump to the end: line {first}");
    document.update(cx, |document, cx| document.scroll_by(px(10_000.), cx));
    assert!(line(cx) > first, "the next step goes on");
    // Measured anew from the middle: no step goes the other way.
    document.update_in(cx, |document, window, cx| {
        document.set_top_line(400, window, cx)
    });
    let middle = line(cx);
    document.update(cx, |document, cx| {
        document.list.remeasure();
        document.scroll_by(px(10.), cx);
    });
    assert!(line(cx) >= middle, "down is never up");
    document.update(cx, |document, cx| document.scroll_by(px(-10_000.), cx));
    let up = line(cx);
    assert!(up < middle, "up from {middle} to {up}");
    for _ in 0..60 {
        document.update(cx, |document, cx| document.scroll_by(px(-10_000.), cx));
        frames(cx);
    }
    assert_eq!(line(cx), 0, "and up to the first line");
}

#[gpui::test]
fn split_tells_and_scrolls_nothing(cx: &mut TestAppContext) {
    let (document, cx) = open(&long(), MarkdownMode::Split, cx);
    frames(cx);
    document.update(cx, |document, cx| document.scroll_by(px(300.), cx));
    frames(cx);
    let (told, top) = document.read_with(cx, |document, cx| {
        (document.scrolled(cx), document.top_line(cx))
    });
    assert_eq!((told, top), ((px(0.), px(0.)), 0));
}
