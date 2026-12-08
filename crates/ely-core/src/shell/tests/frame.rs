use gpui::{
    Context, Decorations, IntoElement, ParentElement, Render, TestAppContext, Tiling,
    VisualContext as _, Window,
};

use crate::shell::{ColumnShell, ResizeBorder, ShellColumn};
use crate::theme::Theme;

struct Framed;

impl Render for Framed {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        ResizeBorder::new()
            .child(ColumnShell::new("shell").column(ShellColumn::new("main").title("main")))
    }
}

/// gpui clips to a rectangle, so a floating frame's ground rounds its own corners inside the border's.
#[gpui::test]
fn a_floating_frames_ground_keeps_inside_its_rounded_border(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (_, cx) = cx.add_window_view(|_, _| Framed);
    let floating = Decorations::Client {
        tiling: Tiling::default(),
    };
    let window = cx.window_handle();
    cx.simulate_window_decorations_change(window, floating);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let shell = cx.debug_bounds("column-shell").expect("the shell");
    let (scale, quads) = cx.update(|window, _| (window.scale_factor(), window.painted_quads()));
    let pane = quads
        .iter()
        .find(|quad| quad.border_widths.top.0 > 0.0)
        .expect("the border");
    let ground = quads
        .iter()
        .find(|quad| quad.bounds == shell.scale(scale))
        .expect("the ground");
    let (outer, inner) = (pane.corner_radii, ground.corner_radii);
    assert!(outer.top_left.0 > 0.0, "the border rounds: {outer:?}");
    for (outer, inner, width) in [
        (outer.top_left, inner.top_left, pane.border_widths.left),
        (outer.top_right, inner.top_right, pane.border_widths.right),
        (outer.bottom_left, inner.bottom_left, pane.border_widths.left),
        (outer.bottom_right, inner.bottom_right, pane.border_widths.right),
    ] {
        assert!(
            inner.0 >= outer.0 - width.0,
            "the ground's corner {inner:?} pokes past the border's {outer:?}"
        );
    }
}
