use std::{cell::Cell, rc::Rc};

use gpui::{
    Context, FocusHandle, InteractiveElement, IntoElement, Modifiers, MouseButton, MouseExitEvent,
    ParentElement, Render, Styled, TestAppContext, VisualTestContext, Window, div, point, px,
};

use super::{Edge, EdgePanel};
use crate::theme::Theme;

/// A page whose body counts presses, beside a right edge panel.
struct Page {
    body: FocusHandle,
    pressed: Rc<Cell<u32>>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let pressed = self.pressed.clone();
        div()
            .size_full()
            .flex()
            .child(
                div()
                    .track_focus(&self.body)
                    .flex_1()
                    .h_full()
                    .on_mouse_down(MouseButton::Left, move |_, _, _| {
                        pressed.set(pressed.get() + 1)
                    }),
            )
            .child(EdgePanel::new("tools", Edge::Right, "Tools").child(div().h(px(40.0))))
    }
}

fn shown(cx: &mut TestAppContext) -> (&mut VisualTestContext, FocusHandle, Rc<Cell<u32>>) {
    cx.update(|cx| {
        Theme::init(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
    });
    let pressed = Rc::new(Cell::new(0));
    let count = pressed.clone();
    let (page, cx) = cx.add_window_view(move |_, cx| Page {
        body: cx.focus_handle(),
        pressed: count,
    });
    let body = cx.update(|_, cx| page.read(cx).body.clone());
    cx.update(|window, cx| window.focus(&body, cx));
    cx.run_until_parked();
    (cx, body, pressed)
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

#[gpui::test]
fn hovering_the_strip_shows_the_panel_and_leaving_hides_it(cx: &mut TestAppContext) {
    let (cx, body, _) = shown(cx);
    assert!(!open(cx), "hidden at first");
    hover_open(cx);
    let panel = cx.debug_bounds("edge-panel").expect("the panel");
    cx.simulate_mouse_move(panel.center(), None, Modifiers::none());
    assert!(open(cx), "the pointer inside keeps it");
    cx.simulate_mouse_move(point(px(5.0), panel.center().y), None, Modifiers::none());
    assert!(!open(cx), "moving off it hides it");
    assert!(
        cx.update(|window, _| body.is_focused(window)),
        "focus returns to the page"
    );
}

#[gpui::test]
fn leaving_the_window_from_the_strip_hides_the_panel(cx: &mut TestAppContext) {
    let (cx, _, _) = shown(cx);
    hover_open(cx);
    let strip = cx.debug_bounds("edge-strip").expect("the strip");
    cx.simulate_event(MouseExitEvent {
        position: strip.center(),
        pressed_button: None,
        modifiers: Modifiers::none(),
    });
    assert!(
        !open(cx),
        "the window's pointer exit hides it, and the strip does not reopen it"
    );
}

#[gpui::test]
fn typing_with_the_pointer_on_it_keeps_it(cx: &mut TestAppContext) {
    let (cx, _, _) = shown(cx);
    hover_open(cx);
    let panel = cx.debug_bounds("edge-panel").expect("the panel");
    cx.simulate_mouse_move(panel.center(), None, Modifiers::none());
    cx.simulate_keystrokes("a b");
    assert!(open(cx), "keys do not hide it");
}

#[gpui::test]
fn a_press_on_the_panel_does_not_reach_the_page(cx: &mut TestAppContext) {
    let (cx, _, pressed) = shown(cx);
    hover_open(cx);
    let panel = cx.debug_bounds("edge-panel").expect("the panel");
    cx.simulate_click(
        point(panel.left() + px(4.0), panel.bottom() - px(4.0)),
        Modifiers::none(),
    );
    assert_eq!(pressed.get(), 0, "the page under the panel hears nothing");
}

#[gpui::test]
fn escape_after_hovering_hides_it_and_returns_focus(cx: &mut TestAppContext) {
    let (cx, body, _) = shown(cx);
    hover_open(cx);
    cx.simulate_keystrokes("escape");
    assert!(!open(cx), "Escape hides it");
    assert!(
        cx.update(|window, _| body.is_focused(window)),
        "focus returns to the page"
    );
}

#[gpui::test]
fn a_click_on_the_strip_shows_it(cx: &mut TestAppContext) {
    let (cx, _, _) = shown(cx);
    let strip = cx.debug_bounds("edge-strip").expect("the strip");
    cx.simulate_click(strip.center(), Modifiers::none());
    assert!(
        open(cx),
        "the strip's click, which assistive technology invokes, shows it"
    );
}

#[gpui::test]
fn the_keyboard_opens_it_and_escape_returns_to_the_strip(cx: &mut TestAppContext) {
    let (cx, _, _) = shown(cx);
    cx.update(|window, cx| window.focus_next(cx));
    cx.simulate_keystrokes("enter");
    assert!(open(cx), "Enter on the strip shows it");
    cx.simulate_keystrokes("escape");
    assert!(!open(cx), "Escape hides it");
}
