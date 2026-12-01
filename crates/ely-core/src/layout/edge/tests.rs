use std::{cell::Cell, rc::Rc};

use gpui::{
    Context, FocusHandle, InteractiveElement, IntoElement, KeyBinding, KeyDownEvent, Modifiers,
    MouseButton, MouseExitEvent, NoAction, ParentElement, Render, Styled, TestAppContext,
    VisualTestContext, Window, actions, div, point, px,
};

use super::{Edge, EdgePanel};
use crate::{
    primitives::{give_back, raise, take_focus},
    theme::Theme,
};

actions!(edge_test, [Back]);

/// A page whose body takes focus and counts presses and Escape, beside a right edge panel
/// that holds a field whose first Escape is its own and a layer raised past its edge;
/// `menu` opens an overlay of the page's own that holds focus until Escape closes it.
struct Page {
    body: FocusHandle,
    aside: FocusHandle,
    field: FocusHandle,
    float: FocusHandle,
    pressed: Rc<Cell<u32>>,
    backs: Rc<Cell<u32>>,
    inner: Rc<Cell<u32>>,
    menu: Rc<Cell<bool>>,
}

impl Render for Page {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let menu = self.menu.get().then(|| {
            let takeover = take_focus("menu", window, cx);
            let focus = takeover.read(cx).focus.clone();
            let open = self.menu.clone();
            raise(
                "menu",
                div()
                    .key_context("Menu")
                    .track_focus(&focus)
                    .w(px(40.0))
                    .h(px(20.0))
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if event.keystroke.key == "escape" {
                            open.set(false);
                            give_back(&takeover, window, cx);
                            cx.stop_propagation();
                        }
                    }),
            )
        });
        let (pressed, backs, body) = (self.pressed.clone(), self.backs.clone(), self.body.clone());
        let inner = self.inner.clone();
        let field = div().track_focus(&self.field).h(px(20.0)).on_key_down(
            move |event: &KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" && inner.get() == 0 {
                    inner.set(1);
                    cx.stop_propagation();
                }
            },
        );
        let float = raise(
            "float",
            div()
                .debug_selector(|| "edge-float".into())
                .track_focus(&self.float)
                .ml(px(-120.0))
                .w(px(60.0))
                .h(px(30.0)),
        );
        div()
            .key_context("Page")
            .on_action(move |_: &Back, _, _| backs.set(backs.get() + 1))
            .size_full()
            .flex()
            .child(
                div()
                    .track_focus(&self.aside)
                    .w(px(20.0))
                    .h_full()
                    .children(menu),
            )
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
            .child(
                EdgePanel::new("tools", Edge::Right, "Tools")
                    .child(div().h(px(40.0)))
                    .child(field)
                    .child(div().child(float)),
            )
    }
}

struct Shown<'a> {
    cx: &'a mut VisualTestContext,
    body: FocusHandle,
    aside: FocusHandle,
    field: FocusHandle,
    float: FocusHandle,
    pressed: Rc<Cell<u32>>,
    backs: Rc<Cell<u32>>,
    inner: Rc<Cell<u32>>,
    menu: Rc<Cell<bool>>,
}

fn shown(cx: &mut TestAppContext) -> Shown<'_> {
    cx.update(|cx| {
        crate::init_for_tests(cx);
        Theme::update(cx, |theme| theme.reduced_motion = true);
        cx.bind_keys([
            KeyBinding::new("escape", Back, Some("Page")),
            KeyBinding::new("escape", NoAction, Some("Menu")),
        ]);
    });
    let counts = [(); 3].map(|_| Rc::new(Cell::new(0)));
    let [p, b, i] = counts.clone();
    let menu = Rc::new(Cell::new(false));
    let opened = menu.clone();
    let (page, cx) = cx.add_window_view(move |_, cx| Page {
        body: cx.focus_handle(),
        aside: cx.focus_handle(),
        field: cx.focus_handle(),
        float: cx.focus_handle(),
        pressed: p,
        backs: b,
        inner: i,
        menu: opened,
    });
    let handles = cx.update(|_, cx| {
        let page = page.read(cx);
        [&page.body, &page.aside, &page.field, &page.float].map(Clone::clone)
    });
    let [body, aside, field, float] = handles;
    cx.update(|window, cx| {
        window.activate_window();
        window.focus(&body, cx);
    });
    cx.run_until_parked();
    let [pressed, backs, inner] = counts;
    Shown {
        cx,
        body,
        aside,
        field,
        float,
        pressed,
        backs,
        inner,
        menu,
    }
}

/// Whether the last drawn frame shows it; nothing here forces a redraw.
fn open(cx: &mut VisualTestContext) -> bool {
    cx.run_until_parked();
    cx.debug_bounds("edge-panel").is_some()
}

fn hover_open(cx: &mut VisualTestContext) {
    let strip = cx.debug_bounds("edge-strip").expect("the strip");
    cx.simulate_mouse_move(strip.center(), None, Modifiers::none());
    assert!(open(cx), "the pointer on the strip shows it");
}

fn click_open(cx: &mut VisualTestContext) {
    let strip = cx.debug_bounds("edge-strip").expect("the strip");
    cx.simulate_click(strip.center(), Modifiers::none());
    assert!(open(cx), "a click on the strip shows it");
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

fn focus(cx: &mut VisualTestContext, handle: &FocusHandle) {
    cx.update(|window, cx| window.focus(handle, cx));
    cx.run_until_parked();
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
    cx.simulate_mouse_move(point(px(30.0), panel.center().y), None, Modifiers::none());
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
    click_open(cx);
    let panel = cx.debug_bounds("edge-panel").expect("the panel");
    cx.simulate_mouse_move(point(px(30.0), panel.center().y), None, Modifiers::none());
    assert!(
        open(cx),
        "a move off it, as onto a popover past its edge, keeps it"
    );
    cx.simulate_click(point(px(30.0), panel.center().y), Modifiers::none());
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

#[gpui::test]
fn focus_moving_to_the_page_takes_it_off_the_screen(cx: &mut TestAppContext) {
    let Shown { cx, body, .. } = shown(cx);
    click_open(cx);
    focus(cx, &body);
    assert!(!open(cx), "the next frame comes without another cause");
}

#[gpui::test]
fn a_layer_raised_inside_it_counts_as_inside(cx: &mut TestAppContext) {
    let Shown { cx, float, .. } = shown(cx);
    click_open(cx);
    focus(cx, &float);
    assert!(open(cx), "focus on its raised layer keeps it");
    let panel = cx.debug_bounds("edge-panel").expect("the panel");
    let layer = cx.debug_bounds("edge-float").expect("the raised layer");
    assert!(
        layer.left() < panel.left(),
        "it reaches past the panel: {layer:?} {panel:?}"
    );
    cx.simulate_mouse_move(layer.center(), None, Modifiers::none());
    assert!(open(cx), "the pointer on the layer keeps it");
}

#[gpui::test]
fn escape_goes_to_a_control_inside_before_the_panel(cx: &mut TestAppContext) {
    let Shown {
        cx,
        body,
        field,
        backs,
        inner,
        ..
    } = shown(cx);
    click_open(cx);
    focus(cx, &field);
    cx.simulate_keystrokes("escape");
    assert_eq!(inner.get(), 1, "the field takes its Escape");
    assert!(open(cx), "the panel stays");
    cx.simulate_keystrokes("escape");
    assert!(!open(cx), "the next Escape hides it");
    assert_eq!(backs.get(), 0, "the page's Escape action never runs");
    assert!(
        cx.update(|window, cx| window.focused(cx).is_some() && !body.is_focused(window)),
        "focus returns to the strip the click focused"
    );
}

#[gpui::test]
fn escape_hides_a_hovered_panel_wherever_focus_moves_on_the_page(cx: &mut TestAppContext) {
    let Shown {
        cx, aside, backs, ..
    } = shown(cx);
    hover_open(cx);
    focus(cx, &aside);
    cx.simulate_keystrokes("escape");
    assert!(!open(cx), "the hovered panel is the top layer");
    assert_eq!(backs.get(), 0, "the page's Escape action waits");
    cx.simulate_keystrokes("escape");
    assert_eq!(backs.get(), 1, "then Escape is the page's");
}

#[gpui::test]
fn entering_with_the_keyboard_after_a_hover_returns_to_the_strip(cx: &mut TestAppContext) {
    let Shown { cx, body, .. } = shown(cx);
    hover_open(cx);
    cx.update(|window, cx| window.focus_next(cx));
    let strip = cx
        .update(|window, cx| window.focused(cx))
        .expect("the strip");
    cx.simulate_keystrokes("enter");
    assert!(
        !focused(cx, &body) && !focused(cx, &strip),
        "focus moved in"
    );
    cx.simulate_keystrokes("escape");
    assert!(!open(cx), "Escape hides it");
    assert!(
        focused(cx, &strip),
        "focus returns to the strip, not the page"
    );
}

#[gpui::test]
fn the_strip_stays_pressable_beside_the_shown_panel(cx: &mut TestAppContext) {
    let Shown { cx, body, .. } = shown(cx);
    hover_open(cx);
    let strip = cx.debug_bounds("edge-strip").expect("the strip");
    let panel = cx.debug_bounds("edge-panel").expect("the panel");
    assert!(
        panel.right() <= strip.left(),
        "the panel leaves the strip uncovered: {panel:?} {strip:?}"
    );
    cx.simulate_click(strip.center(), Modifiers::none());
    assert!(open(cx), "it stays shown");
    assert!(
        cx.update(|window, cx| window.focused(cx).is_some() && !body.is_focused(window)),
        "the click moved focus in"
    );
}

#[gpui::test]
fn an_overlay_holding_focus_takes_escape_before_a_hovered_panel(cx: &mut TestAppContext) {
    let Shown {
        cx, menu, backs, ..
    } = shown(cx);
    menu.set(true);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    hover_open(cx);
    cx.simulate_keystrokes("escape");
    assert!(!menu.get(), "the overlay holding focus closes");
    assert!(open(cx), "the hovered panel stays");
    cx.simulate_keystrokes("escape");
    assert!(!open(cx), "the next Escape hides the panel");
    assert_eq!(backs.get(), 0, "the page's Escape action does not run");
}
