use std::{cell::RefCell, ops::Range, rc::Rc};

use gpui::{
    ClipboardItem, Context, HighlightStyle, IntoElement, Modifiers, MouseButton, Render,
    RenderOnce, TestAppContext, VisualTestContext, Window, div, point, prelude::*, px,
};

use super::RightPress;
use crate::{render::MarkdownRenderer, theme::Theme};

/// Selectable `source`, its right presses kept.
struct Body {
    source: &'static str,
    presses: Rc<RefCell<Vec<RightPress>>>,
}

impl Render for Body {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let presses = self.presses.clone();
        div().w(px(400.0)).child(
            div().debug_selector(|| "body".into()).child(
                MarkdownRenderer::new("body", self.source)
                    .selectable(move |press, _, _| presses.borrow_mut().push(press)),
            ),
        )
    }
}

fn opened<'a>(
    cx: &'a mut TestAppContext,
    source: &'static str,
) -> (gpui::Entity<Body>, &'a mut VisualTestContext) {
    cx.update(Theme::init);
    let presses = Rc::default();
    let (body, cx) = cx.add_window_view(|_, _| Body { source, presses });
    cx.run_until_parked();
    (body, cx)
}

fn copied(cx: &mut VisualTestContext) -> Option<String> {
    cx.write_to_clipboard(ClipboardItem::new_string("before".into()));
    cx.simulate_keystrokes("secondary-c");
    cx.read_from_clipboard()
        .and_then(|item| item.text())
        .filter(|text| text != "before")
}

fn drag(
    cx: &mut VisualTestContext,
    from: gpui::Point<gpui::Pixels>,
    to: gpui::Point<gpui::Pixels>,
) {
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
}

const TWO: &str = "One two\n\n三 four\n";

#[gpui::test]
fn select_all_copies_every_block_on_its_line(cx: &mut TestAppContext) {
    let (_, cx) = opened(cx, TWO);
    let body = cx.debug_bounds("body").expect("drawn");
    cx.simulate_click(body.origin + point(px(2.0), px(4.0)), Modifiers::none());
    assert_eq!(copied(cx), None, "a click selects nothing");
    cx.simulate_keystrokes("secondary-a");
    assert_eq!(copied(cx).as_deref(), Some("One two\n三 four"));
}

#[gpui::test]
fn a_drag_selects_forward_and_back(cx: &mut TestAppContext) {
    let (_, cx) = opened(cx, TWO);
    let body = cx.debug_bounds("body").expect("drawn");
    let start = body.origin + point(px(0.0), px(4.0));
    drag(
        cx,
        start,
        point(body.right() - px(1.0), body.top() + px(4.0)),
    );
    assert_eq!(
        copied(cx).as_deref(),
        Some("One two"),
        "the first line's end"
    );
    drag(
        cx,
        point(body.right() - px(1.0), body.bottom() - px(1.0)),
        start,
    );
    assert_eq!(
        copied(cx).as_deref(),
        Some("One two\n三 four"),
        "back from the last line's end"
    );
}

#[gpui::test]
fn new_text_drops_the_selection(cx: &mut TestAppContext) {
    let (view, cx) = opened(cx, TWO);
    let body = cx.debug_bounds("body").expect("drawn");
    cx.simulate_click(body.origin + point(px(2.0), px(4.0)), Modifiers::none());
    cx.simulate_keystrokes("secondary-a");
    cx.update(|_, app| {
        view.update(app, |body, cx| {
            body.source = "Another mail\n";
            cx.notify();
        })
    });
    cx.run_until_parked();
    assert_eq!(copied(cx), None, "nothing of the old text");
}

#[gpui::test]
fn a_right_press_names_the_link_and_the_selection(cx: &mut TestAppContext) {
    let (view, cx) = opened(cx, "[site](https://example.com/) and more\n");
    let body = cx.debug_bounds("body").expect("drawn");
    let on_link = body.origin + point(px(2.0), px(4.0));
    cx.simulate_click(on_link, Modifiers::none());
    cx.simulate_keystrokes("secondary-a");
    cx.simulate_mouse_down(on_link, MouseButton::Right, Modifiers::none());
    cx.run_until_parked();
    let presses = cx.update(|_, app| view.read(app).presses.borrow().clone());
    let [press] = presses.as_slice() else {
        panic!("one press: {presses:?}")
    };
    assert_eq!(press.link.as_deref(), Some("https://example.com/"));
    assert_eq!(press.selected.as_deref(), Some("site and more"));
    assert_eq!(press.image, None);
}

#[gpui::test]
fn a_right_press_on_a_picture_names_it(cx: &mut TestAppContext) {
    let (view, cx) = opened(cx, "![a cat](https://example.com/cat.png)\n");
    let body = cx.debug_bounds("body").expect("drawn");
    cx.simulate_mouse_down(body.center(), MouseButton::Right, Modifiers::none());
    cx.run_until_parked();
    let presses = cx.update(|_, app| view.read(app).presses.borrow().clone());
    let [press] = presses.as_slice() else {
        panic!("one press: {presses:?}")
    };
    assert_eq!(press.image.as_deref(), Some("https://example.com/cat.png"));
    assert_eq!(press.selected, None);
}

#[gpui::test]
fn shorter_text_in_as_many_blocks_drops_the_selection(cx: &mut TestAppContext) {
    let long = "Long first paragraph here\n\n很长的第二段文字在这里\n";
    let (view, cx) = opened(cx, long);
    let body = cx.debug_bounds("body").expect("drawn");
    cx.simulate_click(body.origin + point(px(2.0), px(4.0)), Modifiers::none());
    cx.simulate_keystrokes("secondary-a");
    cx.update(|_, app| {
        view.update(app, |body, cx| {
            body.source = "x\n\n字\n";
            cx.notify();
        })
    });
    cx.run_until_parked();
    assert_eq!(copied(cx), None, "the old span fits no new text");
    cx.simulate_keystrokes("secondary-a");
    assert_eq!(copied(cx).as_deref(), Some("x\n字"));
}

#[gpui::test]
fn lists_copy_with_their_markers(cx: &mut TestAppContext) {
    let (_, cx) = opened(cx, "3. first\n4. second\n   - inner\n\n- [x] done\n");
    let body = cx.debug_bounds("body").expect("drawn");
    cx.simulate_click(body.origin + point(px(2.0), px(4.0)), Modifiers::none());
    cx.simulate_keystrokes("secondary-a");
    assert_eq!(
        copied(cx).as_deref(),
        Some("3. first\n4. second\n  ◦ inner\n[x] done")
    );
}

#[test]
fn a_span_ending_at_an_items_start_takes_no_marker() {
    let item = |lead: &str, text: &str| super::Drawn {
        lead: lead.into(),
        text: text.into(),
        layout: Some(gpui::TextLayout::default()),
        links: Vec::new(),
        seat: None,
    };
    let texts = [item("• ", "first"), item("• ", "second")];
    let at = |text, at| super::Spot { text, at };
    let span = |from, to| super::copied(&texts, (from, to));
    assert_eq!(
        span(at(0, 5), at(1, 0)).as_deref(),
        Some("\n"),
        "the break alone"
    );
    assert_eq!(span(at(0, 0), at(1, 3)).as_deref(), Some("• first\n• sec"));
    assert_eq!(span(at(0, 2), at(1, 6)).as_deref(), Some("rst\n• second"));
}

/// How the test's code block draws.
#[derive(Clone, Copy)]
enum Look {
    Code,
    Upper,
    Placeholder,
    Hidden,
    /// Fills a second time in the same render, with other text.
    Twice,
}

/// What the drawn code saw: each fill's wash, every seat handed out, the
/// frames drawn, and the washes of fills the owner made after a draw.
#[derive(Default)]
struct Seen {
    washes: Vec<Vec<(Range<usize>, HighlightStyle)>>,
    seats: Vec<super::CodeSelect>,
    frames: usize,
    late: Vec<Vec<(Range<usize>, HighlightStyle)>>,
}

/// A code block drawn elsewhere, seated in the body's selection.
#[derive(IntoElement)]
struct Code {
    text: String,
    seat: super::CodeSelect,
    seen: Rc<RefCell<Seen>>,
    twice: bool,
}

impl RenderOnce for Code {
    fn render(self, _: &mut Window, cx: &mut gpui::App) -> impl IntoElement {
        let drawn = gpui::StyledText::new(self.text.clone());
        let wash = self.seat.fill(&self.text, drawn.layout().clone(), cx);
        if self.twice {
            let again = self.seat.fill("other", gpui::TextLayout::default(), cx);
            self.seen.borrow_mut().late.push(again);
        }
        self.seen.borrow_mut().washes.push(wash.clone());
        let seat = self.seat.clone();
        div()
            .on_children_prepainted(move |_, _, cx| seat.prepainted(cx))
            .debug_selector(|| "code".into())
            .child(drawn.with_highlights(wash))
    }
}

/// Selectable `source`, its code drawn through the `code` hand-off.
struct Seated {
    source: &'static str,
    look: Look,
    seen: Rc<RefCell<Seen>>,
    shown: bool,
    /// Queues, while rendering, a refill of the last seat that runs after the draw.
    late: bool,
}

impl Render for Seated {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.seen.borrow_mut().frames += 1;
        if self.late {
            let seen = self.seen.clone();
            cx.defer(move |app| {
                let seat = seen.borrow().seats.last().cloned();
                let Some(seat) = seat else {
                    return;
                };
                let same = seat.fill(CODE, gpui::TextLayout::default(), app);
                seat.prepainted(app);
                let other = seat.fill("other", gpui::TextLayout::default(), app);
                seen.borrow_mut().late.extend([same, other]);
            });
        }
        let (look, seen) = (self.look, self.seen.clone());
        div()
            .w(px(400.0))
            .when(!self.shown, |root| root.hidden())
            .child(
                div().debug_selector(|| "body".into()).child(
                    MarkdownRenderer::new("body", self.source)
                        .selectable(|_, _, _| {})
                        .selectable_code(move |_, _, code, seat| {
                            seen.borrow_mut().seats.push(seat.clone());
                            let text = code.trim_end_matches('\n');
                            let text = match look {
                                Look::Code | Look::Hidden | Look::Twice => text.to_owned(),
                                Look::Upper => text.to_uppercase(),
                                Look::Placeholder => {
                                    return div().h(px(40.0)).into_any_element();
                                }
                            };
                            let (seat, seen) = (seat.clone(), seen.clone());
                            let twice = matches!(look, Look::Twice);
                            let code = Code {
                                text,
                                seat,
                                seen,
                                twice,
                            };
                            match look {
                                Look::Hidden => div().hidden().child(code).into_any_element(),
                                _ => code.into_any_element(),
                            }
                        }),
                ),
            )
    }
}

const SEATED: &str = "Before\n\n```rust\nlet x = 1;\nlet y = 2;\n```\n\nAfter\n";
const CODE: &str = "let x = 1;\nlet y = 2;";
const ALL: &str = "Before\nlet x = 1;\nlet y = 2;\nAfter";

fn seated(cx: &mut TestAppContext) -> (gpui::Entity<Seated>, &mut VisualTestContext) {
    cx.update(Theme::init);
    let (view, cx) = cx.add_window_view(|_, _| Seated {
        source: SEATED,
        look: Look::Code,
        seen: Rc::default(),
        shown: true,
        late: false,
    });
    cx.run_until_parked();
    (view, cx)
}

fn change(
    view: &gpui::Entity<Seated>,
    cx: &mut VisualTestContext,
    change: impl FnOnce(&mut Seated),
) {
    cx.update(|_, app| {
        view.update(app, |body, cx| {
            change(body);
            cx.notify();
        })
    });
    cx.run_until_parked();
}

fn set_source(view: &gpui::Entity<Seated>, source: &'static str, cx: &mut VisualTestContext) {
    change(view, cx, |body| body.source = source);
}

/// A drag from the body's first byte to its last.
fn drag_all(cx: &mut VisualTestContext) {
    let body = cx.debug_bounds("body").expect("drawn");
    let end = point(body.right() - px(1.0), body.bottom() - px(1.0));
    drag(cx, body.origin + point(px(0.0), px(4.0)), end);
}

#[gpui::test]
fn a_drag_from_prose_across_drawn_code_copies_the_code(cx: &mut TestAppContext) {
    let (_, cx) = seated(cx);
    let body = cx.debug_bounds("body").expect("drawn");
    let code = cx.debug_bounds("code").expect("code drawn");
    let start = body.origin + point(px(0.0), px(4.0));
    drag(
        cx,
        start,
        point(code.right() - px(1.0), code.bottom() - px(4.0)),
    );
    assert_eq!(
        copied(cx).as_deref(),
        Some("Before\nlet x = 1;\nlet y = 2;"),
        "the drag ends on the code's last byte"
    );
    drag(
        cx,
        start,
        point(body.right() - px(1.0), body.bottom() - px(1.0)),
    );
    assert_eq!(
        copied(cx).as_deref(),
        Some("Before\nlet x = 1;\nlet y = 2;\nAfter"),
        "across the code to the prose past it"
    );
}

#[gpui::test]
fn other_code_as_long_drops_the_selection(cx: &mut TestAppContext) {
    let (view, cx) = seated(cx);
    let body = cx.debug_bounds("body").expect("drawn");
    let code = cx.debug_bounds("code").expect("code drawn");
    let end = point(code.right() - px(1.0), code.bottom() - px(4.0));
    drag(cx, body.origin + point(px(0.0), px(4.0)), end);
    set_source(
        &view,
        "Before\n\n```rust\nlet a = 9;\nlet b = 8;\n```\n\nAfter\n",
        cx,
    );
    assert_eq!(copied(cx), None, "nothing of the new code");
}

#[gpui::test]
fn shorter_code_leaves_no_spot_past_its_end(cx: &mut TestAppContext) {
    let (view, cx) = seated(cx);
    let body = cx.debug_bounds("body").expect("drawn");
    let code = cx.debug_bounds("code").expect("code drawn");
    let end = point(code.right() - px(1.0), code.bottom() - px(4.0));
    drag(cx, end, body.origin + point(px(0.0), px(4.0)));
    assert_eq!(
        copied(cx).as_deref(),
        Some("Before\nlet x = 1;\nlet y = 2;")
    );
    set_source(&view, "Before\n\n```rust\nlet x = 1;\n```\n\nAfter\n", cx);
    assert_eq!(copied(cx), None, "the old span fits no new code");
    let body = cx.debug_bounds("body").expect("drawn");
    let past = point(body.right() - px(1.0), body.bottom() - px(1.0));
    cx.simulate_click(past, Modifiers::shift());
    cx.run_until_parked();
    assert_eq!(
        copied(cx).as_deref(),
        Some("Before\nlet x = 1;\nAfter"),
        "a shift press reaches from the top, not from a spot past the code"
    );
}

#[gpui::test]
fn a_seat_left_unfilled_copies_no_code(cx: &mut TestAppContext) {
    let (view, cx) = seated(cx);
    change(&view, cx, |body| body.look = Look::Placeholder);
    drag_all(cx);
    assert_eq!(copied(cx).as_deref(), Some("Before\nAfter"), "a drag");
    cx.simulate_keystrokes("secondary-a");
    assert_eq!(copied(cx).as_deref(), Some("Before\nAfter"), "select all");
}

#[gpui::test]
fn a_seat_kept_past_its_frame_writes_nothing(cx: &mut TestAppContext) {
    let (view, cx) = seated(cx);
    let stale = cx.update(|_, app| view.read(app).seen.borrow().seats.last().cloned());
    let stale = stale.expect("a seat handed out");
    set_source(&view, "Before\n\nOther\n\nAfter\n", cx);
    let body = cx.debug_bounds("body").expect("drawn");
    cx.simulate_click(body.origin + point(px(2.0), px(4.0)), Modifiers::none());
    cx.simulate_keystrokes("secondary-a");
    // No frame comes between the stale fill and the copy.
    let wash = cx.update(|_, app| {
        let layout = gpui::TextLayout::default();
        stale.fill("let x = 1;\nlet y = 2;", layout, app)
    });
    assert_eq!(wash, Vec::new(), "a stale seat washes nothing");
    assert_eq!(
        copied(cx).as_deref(),
        Some("Before\nOther\nAfter"),
        "the text now at its place stays"
    );
}

#[gpui::test]
fn changed_code_draws_no_old_wash(cx: &mut TestAppContext) {
    let (view, cx) = seated(cx);
    drag_all(cx);
    let last = |view: &gpui::Entity<Seated>, cx: &mut VisualTestContext| {
        cx.update(|_, app| view.read(app).seen.borrow().washes.last().cloned())
    };
    let wash = last(&view, cx).expect("filled");
    assert_eq!(wash.first().map(|(range, _)| range.clone()), Some(0..21));
    change(&view, cx, |body| body.look = Look::Upper);
    assert_eq!(last(&view, cx), Some(Vec::new()), "no wash on the new code");
    assert_eq!(copied(cx), None, "the selection went with the old code");
}

#[gpui::test]
fn a_selection_inside_code_drawn_empty_copies_nothing(cx: &mut TestAppContext) {
    let (view, cx) = seated(cx);
    let code = cx.debug_bounds("code").expect("code drawn");
    let end = point(code.right() - px(1.0), code.bottom() - px(4.0));
    drag(cx, code.origin + point(px(0.0), px(4.0)), end);
    assert_eq!(copied(cx).as_deref(), Some("let x = 1;\nlet y = 2;"));
    change(&view, cx, |body| body.look = Look::Placeholder);
    cx.write_to_clipboard(ClipboardItem::new_string("before".into()));
    cx.simulate_keystrokes("secondary-c");
    assert_eq!(
        cx.read_from_clipboard(),
        Some(ClipboardItem::new_string("before".into())),
        "the clipboard keeps what it held"
    );
    cx.simulate_keystrokes("secondary-a");
    assert_eq!(
        copied(cx).as_deref(),
        Some("Before\nAfter"),
        "the prose still copies"
    );
}

#[gpui::test]
fn a_selection_dropped_while_drawing_draws_once_more(cx: &mut TestAppContext) {
    let (view, cx) = seated(cx);
    drag_all(cx);
    let frames = |view: &gpui::Entity<Seated>, cx: &mut VisualTestContext| {
        cx.update(|_, app| view.read(app).seen.borrow().frames)
    };
    cx.update(|window, app| window.simulate_next_frame(app));
    cx.run_until_parked();
    let before = frames(&view, cx);
    change(&view, cx, |body| body.look = Look::Upper);
    assert_eq!(
        frames(&view, cx),
        before + 1,
        "the frame that changed the code"
    );
    let asked = cx.update(|window, app| window.simulate_next_frame(app));
    cx.run_until_parked();
    assert_eq!(asked, 1, "that frame asked for another");
    assert_eq!(
        frames(&view, cx),
        before + 2,
        "one more frame, no input, drawn without the old span"
    );
    assert_eq!(copied(cx), None);
}

#[gpui::test]
fn code_under_a_hidden_parent_takes_no_press_or_copy(cx: &mut TestAppContext) {
    let (view, cx) = seated(cx);
    change(&view, cx, |body| body.look = Look::Hidden);
    drag_all(cx);
    assert_eq!(copied(cx).as_deref(), Some("Before\nAfter"), "a drag");
    cx.simulate_keystrokes("secondary-a");
    assert_eq!(copied(cx).as_deref(), Some("Before\nAfter"), "select all");
}

#[gpui::test]
fn a_second_fill_in_one_frame_is_refused(cx: &mut TestAppContext) {
    let (view, cx) = seated(cx);
    drag_all(cx);
    assert_eq!(copied(cx).as_deref(), Some(ALL));
    change(&view, cx, |body| body.look = Look::Twice);
    let late = cx.update(|_, app| view.read(app).seen.borrow().late.clone());
    assert!(
        late.iter().all(Vec::is_empty),
        "a second fill washes nothing"
    );
    assert_eq!(copied(cx).as_deref(), Some(ALL), "the first fill stands");
}

#[gpui::test]
fn an_owner_refill_deferred_past_the_draw_changes_nothing(cx: &mut TestAppContext) {
    let (view, cx) = seated(cx);
    drag_all(cx);
    assert_eq!(copied(cx).as_deref(), Some(ALL));
    change(&view, cx, |body| body.late = true);
    let late = cx.update(|_, app| view.read(app).seen.borrow().late.clone());
    assert_eq!(
        late,
        vec![Vec::new(), Vec::new()],
        "both late fills wash nothing"
    );
    assert_eq!(copied(cx).as_deref(), Some(ALL), "its text and span stay");
    let code = cx.debug_bounds("code").expect("code drawn");
    let end = point(code.right() - px(1.0), code.bottom() - px(4.0));
    drag(cx, code.origin + point(px(0.0), px(4.0)), end);
    assert_eq!(
        copied(cx).as_deref(),
        Some(CODE),
        "its layout stays the drawn one"
    );
}

#[gpui::test]
fn an_owner_refill_of_a_hidden_body_changes_nothing(cx: &mut TestAppContext) {
    let (view, cx) = seated(cx);
    drag_all(cx);
    assert_eq!(copied(cx).as_deref(), Some(ALL));
    change(&view, cx, |body| {
        body.shown = false;
        body.late = true;
    });
    let late = cx.update(|_, app| view.read(app).seen.borrow().late.clone());
    assert_eq!(
        late,
        vec![Vec::new(), Vec::new()],
        "the hidden frame's seat takes no late fill"
    );
    change(&view, cx, |body| {
        body.shown = true;
        body.late = false;
    });
    assert_eq!(
        copied(cx).as_deref(),
        Some(ALL),
        "the selection comes back whole"
    );
}

#[gpui::test]
fn a_prepaint_before_a_fill_lays_nothing(cx: &mut TestAppContext) {
    let (view, cx) = seated(cx);
    change(&view, cx, |body| body.look = Look::Placeholder);
    let seat = cx.update(|_, app| view.read(app).seen.borrow().seats.last().cloned());
    let seat = seat.expect("a seat handed out");
    cx.update(|_, app| seat.prepainted(app));
    drag_all(cx);
    assert_eq!(
        copied(cx).as_deref(),
        Some("Before\nAfter"),
        "no press reads an unfilled seat"
    );
}
