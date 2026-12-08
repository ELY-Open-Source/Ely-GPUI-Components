use gpui::{
    Context, Decorations, IntoElement, ParentElement, Quad, Render, ScaledPixels, TestAppContext,
    Tiling, VisualContext as _, Window, point,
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

/// gpui clips to a rectangle, so a floating frame's ground rounds inside the border's corners.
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
    let shell = shell.scale(scale);
    let pane = quads
        .iter()
        .find(|quad| quad.border_widths.top.0 > 0.0 && quad.bounds.contains(&shell.origin))
        .expect("the border");
    assert!(pane.corner_radii.top_left.0 > 0.0, "the border rounds");
    let grounds: Vec<_> = quads.iter().filter(|quad| quad.bounds == shell).collect();
    assert!(!grounds.is_empty(), "no ground at {shell:?}");
    let (left, top) = (shell.left().0 + 0.5, shell.top().0 + 0.5);
    let (right, bottom) = (shell.right().0 - 0.5, shell.bottom().0 - 0.5);
    for (x, y) in [(left, top), (right, top), (left, bottom), (right, bottom)] {
        let painter = grounds.iter().find(|quad| paints(quad, x, y));
        assert!(
            painter.is_none(),
            "the ground paints ({x}, {y}): {painter:?}"
        );
    }
}

/// Whether `quad` paints the point: inside its content mask and its rounded corners.
fn paints(quad: &Quad, x: f32, y: f32) -> bool {
    let at = point(ScaledPixels(x), ScaledPixels(y));
    if !quad.content_mask.bounds.contains(&at) || !quad.bounds.contains(&at) {
        return false;
    }
    let (bounds, radii) = (quad.bounds, quad.corner_radii);
    let (left, top) = (bounds.left().0, bounds.top().0);
    let (right, bottom) = (bounds.right().0, bounds.bottom().0);
    let radius = match (x < (left + right) / 2.0, y < (top + bottom) / 2.0) {
        (true, true) => radii.top_left.0,
        (false, true) => radii.top_right.0,
        (true, false) => radii.bottom_left.0,
        (false, false) => radii.bottom_right.0,
    };
    let dx = (left + radius - x).max(x - (right - radius)).max(0.0);
    let dy = (top + radius - y).max(y - (bottom - radius)).max(0.0);
    dx * dx + dy * dy <= radius * radius
}
