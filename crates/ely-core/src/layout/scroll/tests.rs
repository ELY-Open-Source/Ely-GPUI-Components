use std::{cell::Cell, rc::Rc};

use gpui::{
    App, Axis, Context, InteractiveElement, IntoElement, Modifiers, MouseButton, ParentElement,
    Pixels, Point, Render, StatefulInteractiveElement, Styled, TestAppContext,
    UniformListScrollHandle, Window, div, point, px, uniform_list,
};

use super::{ScrollModel, ScrollPlace, ScrollSource, Scrollbar, ScrollbarVisibility};
use crate::theme::Theme;

/// A quarter shows; drags set `ratio`.
struct Owned {
    ratio: Cell<f32>,
    fits: bool,
}

impl ScrollModel for Owned {
    fn place(&self, _: Axis, _: &App) -> Option<ScrollPlace> {
        (!self.fits).then(|| ScrollPlace {
            span: px(400.),
            shown: 0.25,
            passed: self.ratio.get(),
        })
    }

    fn span(&self, axis: Axis, _: &App) -> Option<Pixels> {
        Some(match axis {
            Axis::Horizontal => px(400.),
            Axis::Vertical => px(200.),
        })
    }

    fn set(&self, _: Axis, ratio: f32, _: &mut App) {
        self.ratio.set(ratio);
    }

    fn offset(&self, _: &App) -> Point<Pixels> {
        point(px(self.ratio.get()), px(0.))
    }
}

struct Bar(Rc<Owned>, ScrollbarVisibility);

impl Render for Bar {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let source = ScrollSource::Model(self.0.clone());
        div()
            .relative()
            .w(px(400.))
            .h(px(40.))
            .child(Scrollbar::new("bar", source, Axis::Horizontal).visibility(self.1))
    }
}

fn opened_visibility(
    fits: bool,
    visibility: ScrollbarVisibility,
    cx: &mut TestAppContext,
) -> (Rc<Owned>, &mut gpui::VisualTestContext) {
    cx.update(Theme::init);
    let owned = Rc::new(Owned {
        ratio: Cell::new(0.),
        fits,
    });
    let held = owned.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Bar(held, visibility));
    cx.run_until_parked();
    (owned, cx)
}

fn opened(fits: bool, cx: &mut TestAppContext) -> (Rc<Owned>, &mut gpui::VisualTestContext) {
    opened_visibility(fits, ScrollbarVisibility::Overflow, cx)
}

#[gpui::test]
fn a_kept_scroll_sizes_its_thumb_and_takes_drags(cx: &mut TestAppContext) {
    let (owned, cx) = opened(false, cx);
    let thumb = cx.debug_bounds("scrollbar-thumb").expect("a thumb");
    assert_eq!(thumb.size.width, px(100.));
    assert_eq!(thumb.origin.x, px(0.));
    assert_eq!(thumb.origin.y, px(31.));
    let grip = thumb.center();
    cx.simulate_mouse_move(grip, None, Modifiers::none());
    cx.simulate_mouse_down(grip, MouseButton::Left, Modifiers::none());
    // The first move starts the drag, the next anchors it.
    for right in [10., 20., 170.] {
        cx.simulate_mouse_move(
            grip + point(px(right), px(0.)),
            MouseButton::Left,
            Modifiers::none(),
        );
    }
    cx.simulate_mouse_up(
        grip + point(px(170.), px(0.)),
        MouseButton::Left,
        Modifiers::none(),
    );
    cx.run_until_parked();
    let ratio = owned.ratio.get();
    assert!((ratio - 0.5).abs() < 0.01, "dragged to {ratio}");
}

#[gpui::test]
fn a_kept_scroll_that_fits_shows_no_thumb(cx: &mut TestAppContext) {
    let (_, cx) = opened(true, cx);
    assert!(cx.debug_bounds("scrollbar-thumb").is_none());
}

#[gpui::test]
fn an_always_scrollbar_shows_a_full_thumb_while_fitting(cx: &mut TestAppContext) {
    let (_, cx) = opened_visibility(true, ScrollbarVisibility::Always, cx);
    let thumb = cx
        .debug_bounds("scrollbar-thumb")
        .expect("always draws while fitting");
    assert_eq!(thumb.size.width, px(400.));
    assert_eq!(thumb.origin.x, px(0.));
    assert_eq!(thumb.origin.y, px(31.));
}

struct StyledBar {
    source: Rc<Owned>,
    rounded: bool,
    inset: bool,
}

impl Render for StyledBar {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let source = ScrollSource::Model(self.source.clone());
        div().relative().w(px(400.)).h(px(40.)).child(
            Scrollbar::new("styled", source, Axis::Horizontal)
                .visibility(ScrollbarVisibility::Always)
                .rounded(self.rounded)
                .inset(self.inset),
        )
    }
}

#[gpui::test]
fn a_square_flush_bar_touches_the_edge(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let source = Rc::new(Owned {
        ratio: Cell::new(0.),
        fits: true,
    });
    let held = source.clone();
    let (_, cx) = cx.add_window_view(move |_, _| StyledBar {
        source: held,
        rounded: false,
        inset: false,
    });
    cx.run_until_parked();
    let thumb = cx
        .debug_bounds("scrollbar-thumb")
        .expect("always draws while fitting");
    assert_eq!(thumb.origin.x, px(0.));
    assert_eq!(thumb.origin.y, px(34.));
    assert_eq!(thumb.size.width, px(400.));
    assert_eq!(thumb.size.height, px(6.));
}

struct Pair {
    source: Rc<Owned>,
    horizontal: ScrollbarVisibility,
    vertical: ScrollbarVisibility,
}

impl Render for Pair {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let source = ScrollSource::Model(self.source.clone());
        div()
            .relative()
            .w(px(400.))
            .h(px(200.))
            .child(
                Scrollbar::new("pair-x", source.clone(), Axis::Horizontal)
                    .visibility(self.horizontal),
            )
            .child(Scrollbar::new("pair-y", source, Axis::Vertical).visibility(self.vertical))
    }
}

struct HandleBar {
    handle: gpui::ScrollHandle,
    visibility: ScrollbarVisibility,
}

impl Render for HandleBar {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .w(px(300.))
            .h(px(200.))
            .child(
                div()
                    .id("handle-scroll")
                    .size_full()
                    .overflow_x_scroll()
                    .track_scroll(&self.handle)
                    .child(div().w(px(100.)).h(px(100.))),
            )
            .child(
                Scrollbar::new("handle-bar", &self.handle, Axis::Horizontal)
                    .visibility(self.visibility),
            )
    }
}

#[gpui::test]
fn an_always_bar_on_a_fitting_scroll_handle_shows_a_full_thumb(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (_, cx) = cx.add_window_view(|_, _| HandleBar {
        handle: gpui::ScrollHandle::new(),
        visibility: ScrollbarVisibility::Always,
    });
    cx.run_until_parked();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let thumb = cx
        .debug_bounds("scrollbar-thumb")
        .expect("always draws while fitting");
    assert_eq!(thumb.size.width, px(300.));
}

#[gpui::test]
fn horizontal_and_vertical_visibility_are_configured_independently(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let source = Rc::new(Owned {
        ratio: Cell::new(0.),
        fits: true,
    });
    let held = source.clone();
    let (view, cx) = cx.add_window_view(move |_, _| Pair {
        source: held,
        horizontal: ScrollbarVisibility::Always,
        vertical: ScrollbarVisibility::Overflow,
    });
    cx.run_until_parked();
    let thumb = cx
        .debug_bounds("scrollbar-thumb")
        .expect("horizontal always draws");
    assert_eq!(thumb.size.width, px(400.));
    assert!(thumb.size.height < px(400.));
    view.update(cx, |pair, cx| {
        pair.horizontal = ScrollbarVisibility::Overflow;
        pair.vertical = ScrollbarVisibility::Always;
        cx.notify();
    });
    cx.run_until_parked();
    let thumb = cx
        .debug_bounds("scrollbar-thumb")
        .expect("vertical always draws");
    assert_eq!(thumb.size.height, px(200.));
    assert!(thumb.size.width < px(200.));
    view.update(cx, |pair, cx| {
        pair.horizontal = ScrollbarVisibility::Overflow;
        pair.vertical = ScrollbarVisibility::Overflow;
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("scrollbar-thumb").is_none());
}

/// A tall area; its renders, bounded so a loop fails.
struct Tall(usize, gpui::ScrollHandle, f32);

impl Render for Tall {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0 += 1;
        assert!(self.0 < 100, "the area redraws without end");
        super::ScrollArea::new("tall")
            .track_scroll(&self.1)
            .vertical()
            .w(px(300.))
            .h(px(200.))
            .child(div().h(px(self.2)))
    }
}

/// A tall area, its thumb shown by hover.
fn hovered(
    cx: &mut TestAppContext,
) -> (
    gpui::Entity<Tall>,
    &mut gpui::VisualTestContext,
    gpui::Bounds<Pixels>,
) {
    cx.update(Theme::init);
    let (view, cx) = cx.add_window_view(|_, _| Tall(0, gpui::ScrollHandle::new(), 2000.));
    cx.simulate_mouse_move(point(px(150.), px(100.)), None, Modifiers::none());
    let thumb = cx.debug_bounds("scrollbar-thumb").expect("shown on hover");
    (view, cx, thumb)
}

#[gpui::test]
fn a_key_with_the_pointer_on_the_bar_keeps_it(cx: &mut TestAppContext) {
    let (_, cx, thumb) = hovered(cx);
    cx.simulate_mouse_move(thumb.center(), None, Modifiers::none());
    cx.simulate_keystrokes("ctrl-s");
    assert!(
        cx.debug_bounds("scrollbar-thumb").is_some(),
        "gone after a key"
    );
}

#[gpui::test]
fn a_thumb_drags_without_a_scroll_first(cx: &mut TestAppContext) {
    let (view, cx, thumb) = hovered(cx);
    let grip = thumb.center();
    cx.simulate_mouse_move(grip, None, Modifiers::none());
    cx.simulate_mouse_down(grip, MouseButton::Left, Modifiers::none());
    for down in [10., 20., 80.] {
        let at = grip + point(px(0.), px(down));
        cx.simulate_mouse_move(at, MouseButton::Left, Modifiers::none());
        assert!(
            cx.debug_bounds("scrollbar-thumb").is_some(),
            "gone at {down}"
        );
    }
    let offset = cx.update(|_, app| view.read(app).1.offset().y);
    assert!(offset < px(0.), "the drag scrolled to {offset:?}");
    cx.simulate_mouse_up(
        grip + point(px(0.), px(80.)),
        MouseButton::Left,
        Modifiers::none(),
    );
}

#[gpui::test]
fn a_bar_gone_under_the_pointer_lets_go(cx: &mut TestAppContext) {
    let (view, cx, thumb) = hovered(cx);
    cx.simulate_mouse_move(thumb.center(), None, Modifiers::none());
    let tall = |cx: &mut gpui::VisualTestContext, height| {
        cx.update(|_, app| {
            view.update(app, |view, cx| {
                view.2 = height;
                cx.notify();
            })
        });
        cx.run_until_parked();
        // The handle measures at paint, a frame late.
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    };
    tall(cx, 100.);
    assert!(
        cx.debug_bounds("scrollbar-thumb").is_none(),
        "nothing to scroll"
    );
    cx.simulate_mouse_move(point(px(600.), px(400.)), None, Modifiers::none());
    tall(cx, 2000.);
    assert!(
        cx.debug_bounds("scrollbar-thumb").is_none(),
        "held after it went"
    );
}

/// An area scrolling both ways; renders bounded.
struct Wide(usize, f32);

impl Render for Wide {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0 += 1;
        assert!(self.0 < 100, "the area redraws without end");
        super::ScrollArea::new("wide")
            .w(px(300.))
            .h(px(200.))
            .child(div().w(px(self.1)).h(px(2000.)))
    }
}

#[gpui::test]
fn one_bar_going_keeps_the_other_held(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (view, cx) = cx.add_window_view(|_, _| Wide(0, 2000.));
    cx.simulate_mouse_move(point(px(150.), px(100.)), None, Modifiers::none());
    cx.simulate_mouse_move(point(px(291.), px(10.)), None, Modifiers::none());
    cx.update(|_, app| {
        view.update(app, |view, cx| {
            view.1 = 100.;
            cx.notify();
        })
    });
    // Step by step: a frame without it is a flicker.
    for frame in 0..40 {
        cx.update(|window, _| window.refresh());
        cx.executor().tick();
        let shown = cx.debug_bounds("scrollbar-thumb").is_some();
        assert!(shown, "the down bar went at frame {frame}");
    }
}

#[gpui::test]
fn a_bar_stays_while_the_pointer_rests_on_it(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (_, cx) = cx.add_window_view(|_, _| Tall(0, gpui::ScrollHandle::new(), 2000.));
    cx.simulate_mouse_move(point(px(600.), px(400.)), None, Modifiers::none());
    assert!(
        cx.debug_bounds("scrollbar-thumb").is_none(),
        "hidden outside"
    );
    cx.simulate_mouse_move(point(px(150.), px(100.)), None, Modifiers::none());
    let thumb = cx.debug_bounds("scrollbar-thumb").expect("shown on hover");
    for step in 0..4 {
        let at = thumb.center() + point(px(0.), px(step as f32));
        cx.simulate_mouse_move(at, None, Modifiers::none());
        assert!(
            cx.debug_bounds("scrollbar-thumb").is_some(),
            "gone at move {step}"
        );
    }
    cx.simulate_mouse_move(point(px(600.), px(100.)), None, Modifiers::none());
    assert!(
        cx.debug_bounds("scrollbar-thumb").is_none(),
        "hidden once left"
    );
}

/// A uniform list with its scrollbar; renders bounded.
struct Rows(usize, UniformListScrollHandle);

impl Render for Rows {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0 += 1;
        assert!(self.0 < 100, "the list redraws without end");
        div()
            .relative()
            .w(px(320.))
            .h(px(200.))
            .child(
                uniform_list("rows", 100, |range, _, _| {
                    range
                        .map(|ix| {
                            div()
                                .debug_selector(move || format!("uniform-row-{ix}"))
                                .w_full()
                                .h(px(20.))
                                .child(format!("Row {ix}"))
                        })
                        .collect::<Vec<_>>()
                })
                .track_scroll(&self.1)
                .size_full(),
            )
            .child(Scrollbar::new("rows-bar", &self.1, Axis::Vertical))
    }
}

#[gpui::test]
fn a_uniform_list_scrollbar_shows_and_drags_its_base_handle(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (view, cx) = cx.add_window_view(|_, _| Rows(0, UniformListScrollHandle::new()));
    cx.run_until_parked();
    for _ in 0..4 {
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
    let thumb = cx.debug_bounds("scrollbar-thumb").expect("a thumb");
    assert!(thumb.size.height < px(200.), "thumb fits the list");
    let handle = cx.update(|_, app| view.read(app).1.clone());
    assert_eq!(handle.0.borrow().base_handle.offset().y, px(0.));
    let first = cx.debug_bounds("uniform-row-0").expect("the first row");
    let grip = thumb.center();
    cx.simulate_mouse_move(grip, None, Modifiers::none());
    cx.simulate_mouse_down(grip, MouseButton::Left, Modifiers::none());
    for down in [10., 20., 80.] {
        cx.simulate_mouse_move(
            grip + point(px(0.), px(down)),
            MouseButton::Left,
            Modifiers::none(),
        );
    }
    cx.simulate_mouse_up(
        grip + point(px(0.), px(80.)),
        MouseButton::Left,
        Modifiers::none(),
    );
    cx.run_until_parked();
    let offset = handle.0.borrow().base_handle.offset().y;
    assert!(offset < px(0.), "the drag scrolled to {offset:?}");
    let followed = cx
        .debug_bounds("uniform-row-0")
        .is_none_or(|bounds| bounds.top() < first.top());
    assert!(followed, "the uniform list followed the base handle");
    let moved = cx.debug_bounds("scrollbar-thumb").expect("still shown");
    assert!(moved.top() > thumb.top(), "the thumb followed");
}

mod fill;
mod gutter;
mod hold;

#[gpui::test]
fn an_area_shows_its_thumb_unhovered_when_bars_stay(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    cx.update(|cx| Theme::update(cx, |theme| theme.reduced_motion = false));
    let (_, cx) = cx.add_window_view(|_, _| Tall(0, gpui::ScrollHandle::new(), 2000.));
    cx.simulate_mouse_move(point(px(350.), px(250.)), None, Modifiers::none());
    // Past the hold and the fade.
    let later = |cx: &mut gpui::VisualTestContext| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(1500));
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        cx.debug_bounds("scrollbar-thumb").is_some()
    };
    assert!(!later(cx), "faded when nothing moves");
    cx.update(|_, cx| Theme::update(cx, |theme| theme.scrollbars_shown = true));
    assert!(later(cx), "shown with no hover");
}

#[gpui::test]
fn an_area_turned_to_stay_mid_hold_never_wakes(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    cx.update(|cx| Theme::update(cx, |theme| theme.reduced_motion = false));
    let (view, cx) = cx.add_window_view(|_, _| Tall(0, gpui::ScrollHandle::new(), 2000.));
    cx.simulate_event(gpui::ScrollEvent {
        position: point(px(150.), px(100.)),
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-200.))),
        ..Default::default()
    });
    cx.simulate_mouse_move(point(px(350.), px(250.)), None, Modifiers::none());
    cx.run_until_parked();
    cx.update(|_, cx| Theme::update(cx, |theme| theme.scrollbars_shown = true));
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let from = cx.update(|_, app| view.read(app).0);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(1500));
    cx.run_until_parked();
    assert_eq!(cx.update(|_, app| view.read(app).0), from, "no idle redraw");
}
