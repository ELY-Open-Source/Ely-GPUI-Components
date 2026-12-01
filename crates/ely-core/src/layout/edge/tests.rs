use gpui::{
    Context, IntoElement, Modifiers, MouseExitEvent, ParentElement, Render, Styled, TestAppContext,
    VisualTestContext, Window, div, point, px,
};

use super::{Edge, EdgePanel};
use crate::theme::Theme;

/// Content beside a right edge panel.
struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .child(div().flex_1().h_full())
            .child(EdgePanel::new("tools", Edge::Right, "Tools").child(div().h(px(40.0))))
    }
}

fn shown(cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        Theme::init(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
    });
    let (_, cx) = cx.add_window_view(|_, _| Page);
    cx.run_until_parked();
    cx
}

fn open(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    cx.debug_bounds("edge-panel").is_some()
}

#[gpui::test]
fn hovering_the_strip_shows_the_panel_and_leaving_hides_it(cx: &mut TestAppContext) {
    let cx = shown(cx);
    assert!(!open(cx), "hidden at first");
    let strip = cx.debug_bounds("edge-strip").expect("the strip");
    cx.simulate_mouse_move(strip.center(), None, Modifiers::none());
    assert!(open(cx), "the strip's hover shows it");
    let panel = cx.debug_bounds("edge-panel").expect("the panel");
    cx.simulate_mouse_move(panel.center(), None, Modifiers::none());
    assert!(open(cx), "the pointer inside keeps it");
    cx.simulate_mouse_move(point(px(5.0), panel.center().y), None, Modifiers::none());
    assert!(!open(cx), "leaving it hides it");
}

#[gpui::test]
fn leaving_the_window_hides_the_panel(cx: &mut TestAppContext) {
    let cx = shown(cx);
    let strip = cx.debug_bounds("edge-strip").expect("the strip");
    cx.simulate_mouse_move(strip.center(), None, Modifiers::none());
    let panel = cx.debug_bounds("edge-panel").expect("the panel");
    cx.simulate_mouse_move(panel.center(), None, Modifiers::none());
    assert!(open(cx));
    cx.simulate_event(MouseExitEvent {
        position: panel.center(),
        pressed_button: None,
        modifiers: Modifiers::none(),
    });
    assert!(!open(cx), "the window's pointer exit hides it");
}

#[gpui::test]
fn the_keyboard_opens_it_and_escape_returns_to_the_strip(cx: &mut TestAppContext) {
    let cx = shown(cx);
    cx.update(|window, cx| window.focus_next(cx));
    cx.simulate_keystrokes("enter");
    assert!(open(cx), "Enter on the strip shows it");
    cx.simulate_keystrokes("escape");
    assert!(!open(cx), "Escape hides it");
}
