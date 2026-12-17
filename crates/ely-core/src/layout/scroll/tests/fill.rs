use gpui::{
    Context, Hsla, IntoElement, Modifiers, MouseButton, ParentElement, Render, Styled,
    TestAppContext, VisualTestContext, Window, div, hsla, point, px,
};

use super::super::{
    ScrollArea,
    thumb::{BUSY, IDLE, shown, thumb_fills},
};
use crate::theme::{ActiveTheme, Mode, Theme};

/// A tall area over a white page.
struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        ScrollArea::new("page")
            .vertical()
            .over(hsla(0.0, 0.0, 1.0, 1.0))
            .w(px(300.))
            .h(px(200.))
            .child(div().h(px(2000.)))
    }
}

/// The fill the last frame painted the thumb with.
fn painted(cx: &mut VisualTestContext) -> Hsla {
    let thumb = cx.debug_bounds("scrollbar-thumb").expect("a shown thumb");
    let (scale, quads) = cx.update(|window, _| (window.scale_factor(), window.painted_quads()));
    let thumb = thumb.scale(scale);
    let near = |a: f32, b: f32| (a - b).abs() < 0.5;
    quads
        .iter()
        .rev()
        .find(|quad| {
            near(quad.bounds.origin.x.0, thumb.origin.x.0)
                && near(quad.bounds.origin.y.0, thumb.origin.y.0)
                && near(quad.bounds.size.width.0, thumb.size.width.0)
                && near(quad.bounds.size.height.0, thumb.size.height.0)
        })
        .and_then(|quad| quad.background.as_solid())
        .expect("a painted thumb")
}

#[gpui::test]
fn an_area_over_a_white_page_in_the_dark_paints_its_thumb_for_the_page(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    cx.update(|cx| Theme::set_mode_now(Mode::Dark, cx));
    let (_, cx) = cx.add_window_view(|_, _| Page);
    let white = hsla(0.0, 0.0, 1.0, 1.0);
    let (idle, busy) = cx.update(|_, cx| thumb_fills(&cx.theme().colors, Some(white)));
    cx.simulate_mouse_move(point(px(150.), px(100.)), None, Modifiers::none());
    let rest = painted(cx);
    assert_eq!(rest, idle, "at rest");
    assert!(shown(rest, white) >= IDLE, "{} at rest", shown(rest, white));
    let thumb = cx.debug_bounds("scrollbar-thumb").expect("a shown thumb");
    cx.simulate_mouse_move(thumb.center(), None, Modifiers::none());
    let hover = painted(cx);
    assert_eq!(hover, busy, "hovered");
    assert!(
        shown(hover, white) >= BUSY,
        "{} hovered",
        shown(hover, white)
    );
}

#[gpui::test]
fn a_dragged_thumb_paints_its_busy_fill(cx: &mut TestAppContext) {
    let (_, cx, thumb) = super::hovered(cx);
    let (idle, busy) = cx.update(|_, cx| thumb_fills(&cx.theme().colors, None));
    assert_eq!(painted(cx), idle, "at rest before the drag");
    let grip = thumb.center();
    cx.simulate_mouse_move(grip, None, Modifiers::none());
    cx.simulate_mouse_down(grip, MouseButton::Left, Modifiers::none());
    for down in [10., 20., 80.] {
        cx.simulate_mouse_move(
            grip + point(px(0.), px(down)),
            MouseButton::Left,
            Modifiers::none(),
        );
        assert_eq!(painted(cx), busy, "busy {down} px into the drag");
    }
    cx.simulate_mouse_up(
        grip + point(px(0.), px(80.)),
        MouseButton::Left,
        Modifiers::none(),
    );
}
