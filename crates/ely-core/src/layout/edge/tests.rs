use std::{cell::Cell, rc::Rc};

use gpui::{
    Context, FocusHandle, InteractiveElement, IntoElement, KeyBinding, Modifiers, MouseButton,
    MouseExitEvent, ParentElement, Render, Styled, TestAppContext, VisualTestContext, Window,
    actions, div, point, px,
};

use super::{Edge, EdgePanel};
use crate::theme::Theme;

actions!(edge_test, [Back]);

/// A page whose body takes focus and counts presses and Escape, beside a right edge panel.
struct Page {
    body: FocusHandle,
    pressed: Rc<Cell<u32>>,
    backs: Rc<Cell<u32>>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (pressed, backs, body) = (self.pressed.clone(), self.backs.clone(), self.body.clone());
        div()
            .key_context("Page")
            .on_action(move |_: &Back, _, _| backs.set(backs.get() + 1))
            .size_full()
            .flex()
            .child(
                div()
                    .track_focus(&self.body)
                    .flex_1()
                    .h_full()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        pressed.set(pressed.get() + 1);
                        window.focus(&body, cx);
                    }),
            )
            .child(EdgePanel::new("tools", Edge::Right, "Tools").child(div().h(px(40.0))))
    }
}

struct Shown<'a> {
    cx: &'a mut VisualTestContext,
    body: FocusHandle,
    pressed: Rc<Cell<u32>>,
    backs: Rc<Cell<u32>>,
}

fn shown(cx: &mut TestAppContext) -> Shown<'_> {
    cx.update(|cx| {
        Theme::init(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
        cx.bind_keys([KeyBinding::new("escape", Back, Some("Page"))]);
    });
    let (pressed, backs) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let (p, b) = (pressed.clone(), backs.clone());
    let (page, cx) = cx.add_window_view(move |_, cx| Page {
        body: cx.focus_handle(),
        pressed: p,
        backs: b,
    });
    let body = cx.update(|_, cx| page.read(cx).body.clone());
    cx.update(|window, cx| {
        window.activate_window();
        window.focus(&body, cx);
    });
    cx.run_until_parked();
    Shown {
        cx,
        body,
        pressed,
        backs,
    }
}

fn open(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    cx.debug_bounds("edge-panel").is_some()
}

fn hover_open(cx: &mut VisualTestContext) {
    let strip = cx.debug_bounds("edge-strip").expect("the strip");
    cx.simulate_mouse_move(strip.center(), None, Modifiers::none());
    assert!(open(cx), "the pointer on the strip shows it");
}

fn exit(cx: &mut VisualTestContext) {
    let strip = cx.debug_bounds("edge-strip").expect("the strip");
    cx.simulate_event(MouseExitEvent {
        position: strip.center(),
        pressed_button: None,
        modifiers: Modifiers::none(),
    });
}

fn focused(cx: &mut VisualTestContext, handle: &FocusHandle) -> bool {
    cx.update(|window, _| handle.is_focused(window))
}

#[gpui::test]
fn hovering_shows_it_without_taking_focus_and_leaving_hides_it(cx: &mut TestAppContext) {
    let Shown { cx, body, .. } = shown(cx);
    assert!(!open(cx), "hidden at first");
    hover_open(cx);
    assert!(focused(cx, &body), "hovering leaves focus on the page");
    let panel = cx.debug_bounds("edge-panel").expect("the panel");
    cx.simulate_mouse_move(panel.center(), None, Modifiers::none());
    assert!(open(cx), "the pointer inside keeps it");
    cx.simulate_mouse_move(point(px(5.0), panel.center().y), None, Modifiers::none());
    assert!(!open(cx), "moving off it hides it");
    assert!(focused(cx, &body), "focus stays on the page");
}

#[gpui::test]
fn leaving_the_window_from_the_strip_hides_the_panel(cx: &mut TestAppContext) {
    let Shown { cx, .. } = shown(cx);
    hover_open(cx);
    exit(cx);
    assert!(
        !open(cx),
        "the window's pointer exit hides it, and the strip does not reopen it"
    );
}

#[gpui::test]
fn entering_the_strip_and_leaving_the_window_at_once_hides_it(cx: &mut TestAppContext) {
    let Shown { cx, .. } = shown(cx);
    let strip = cx.debug_bounds("edge-strip").expect("the strip");
    cx.simulate_mouse_move(strip.center(), None, Modifiers::none());
    exit(cx);
    assert!(
        !open(cx),
        "an exit before the panel is drawn still hides it"
    );
}

#[gpui::test]
fn typing_with_the_pointer_on_it_keeps_it(cx: &mut TestAppContext) {
    let Shown { cx, .. } = shown(cx);
    hover_open(cx);
    let panel = cx.debug_bounds("edge-panel").expect("the panel");
    cx.simulate_mouse_move(panel.center(), None, Modifiers::none());
    cx.simulate_keystrokes("a b");
    assert!(open(cx), "keys do not hide it");
}

#[gpui::test]
fn a_press_on_the_panel_does_not_reach_the_page(cx: &mut TestAppContext) {
    let Shown { cx, pressed, .. } = shown(cx);
    hover_open(cx);
    let panel = cx.debug_bounds("edge-panel").expect("the panel");
    cx.simulate_click(
        point(panel.left() + px(4.0), panel.bottom() - px(4.0)),
        Modifiers::none(),
    );
    assert_eq!(pressed.get(), 0, "the page under the panel hears nothing");
}

#[gpui::test]
fn escape_after_hovering_hides_it_before_the_page_action(cx: &mut TestAppContext) {
    let Shown {
        cx, body, backs, ..
    } = shown(cx);
    hover_open(cx);
    cx.simulate_keystrokes("escape");
    assert!(!open(cx), "Escape hides it");
    assert_eq!(backs.get(), 0, "the page's Escape action does not run");
    assert!(focused(cx, &body), "focus stays on the page");
    cx.simulate_keystrokes("escape");
    assert_eq!(backs.get(), 1, "with it hidden, Escape is the page's again");
}

#[gpui::test]
fn a_click_on_the_strip_shows_it(cx: &mut TestAppContext) {
    let Shown { cx, .. } = shown(cx);
    let strip = cx.debug_bounds("edge-strip").expect("the strip");
    cx.simulate_click(strip.center(), Modifiers::none());
    assert!(
        open(cx),
        "the strip's click, which assistive technology invokes, shows it"
    );
}

#[gpui::test]
fn with_focus_inside_it_stays_until_focus_leaves(cx: &mut TestAppContext) {
    let Shown { cx, body, .. } = shown(cx);
    let strip = cx.debug_bounds("edge-strip").expect("the strip");
    cx.simulate_click(strip.center(), Modifiers::none());
    assert!(open(cx), "the click shows it");
    let panel = cx.debug_bounds("edge-panel").expect("the panel");
    cx.simulate_mouse_move(point(px(5.0), panel.center().y), None, Modifiers::none());
    assert!(
        open(cx),
        "a move off it, as onto a popover past its edge, keeps it"
    );
    cx.simulate_click(point(px(5.0), panel.center().y), Modifiers::none());
    assert!(!open(cx), "a press that moves focus to the page hides it");
    assert!(focused(cx, &body), "the page keeps the focus it took");
}

#[gpui::test]
fn the_keyboard_opens_it_and_escape_returns_to_the_strip(cx: &mut TestAppContext) {
    let Shown { cx, body, .. } = shown(cx);
    cx.update(|window, cx| window.focus_next(cx));
    cx.simulate_keystrokes("enter");
    assert!(open(cx), "Enter on the strip shows it");
    assert!(!focused(cx, &body), "focus moved into the panel");
    cx.simulate_keystrokes("escape");
    assert!(!open(cx), "Escape hides it");
    assert!(
        cx.update(|window, cx| window.focused(cx).is_some() && !body.is_focused(window)),
        "focus returns to the strip"
    );
}
