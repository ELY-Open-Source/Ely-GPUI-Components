use gpui::{
    Bounds, Context, Corners, Decorations, IntoElement, ParentElement, Quad, Render, ScaledPixels,
    TestAppContext, Tiling, VisualContext as _, Window, point, size,
};

use crate::shell::{ColumnShell, ResizeBorder, ShellColumn};
use crate::theme::{Platform, Theme};

/// A shell, alone or in a frame, with or without a forced platform.
struct Framed {
    framed: bool,
    platform: Option<Platform>,
}

impl Render for Framed {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let shell = ColumnShell::new("shell").column(ShellColumn::new("main").title("main"));
        let shell = match self.platform {
            Some(platform) => shell.platform(platform),
            None => shell,
        };
        if self.framed {
            ResizeBorder::new().child(shell).into_any_element()
        } else {
            shell.into_any_element()
        }
    }
}

/// Opens `view` in a floating window with client-drawn decorations; the shell's bounds and the quads painted.
fn floating(view: Framed, cx: &mut TestAppContext) -> (Bounds<ScaledPixels>, Vec<Quad>) {
    cx.update(Theme::init);
    let (_, cx) = cx.add_window_view(|_, _| view);
    let floating = Decorations::Client {
        tiling: Tiling::default(),
    };
    let window = cx.window_handle();
    cx.simulate_window_decorations_change(window, floating);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let shell = cx.debug_bounds("column-shell").expect("the shell");
    let (scale, quads) = cx.update(|window, _| (window.scale_factor(), window.painted_quads()));
    (shell.scale(scale), quads)
}

/// Whether the point lies inside `bounds` rounded by `radii`.
fn within(bounds: Bounds<ScaledPixels>, radii: Corners<ScaledPixels>, x: f32, y: f32) -> bool {
    let (left, top) = (bounds.left().0, bounds.top().0);
    let (right, bottom) = (bounds.right().0, bounds.bottom().0);
    if x < left || x > right || y < top || y > bottom {
        return false;
    }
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

/// Whether `quad` paints the point: inside its content mask and its rounded corners.
fn paints(quad: &Quad, x: f32, y: f32) -> bool {
    quad.content_mask
        .bounds
        .contains(&point(ScaledPixels(x), ScaledPixels(y)))
        && within(quad.bounds, quad.corner_radii, x, y)
}

/// Every device pixel of the shell's corner squares that its ground paints lies inside the border's inner curve.
fn assert_ground_inside_border(shell: Bounds<ScaledPixels>, quads: &[Quad]) {
    let pane = quads
        .iter()
        .find(|quad| quad.border_widths.top.0 > 0.0 && quad.bounds.contains(&shell.origin))
        .expect("the border");
    let (width, outer) = (pane.border_widths.top.0, pane.corner_radii.top_left.0);
    assert!(outer > width, "the border rounds: {pane:?}");
    let inset = ScaledPixels(width);
    let curve = Bounds {
        origin: point(pane.bounds.origin.x + inset, pane.bounds.origin.y + inset),
        size: size(
            pane.bounds.size.width - inset - inset,
            pane.bounds.size.height - inset - inset,
        ),
    };
    let inner = Corners::all(ScaledPixels(outer - width));
    let grounds: Vec<_> = quads.iter().filter(|quad| quad.bounds == shell).collect();
    assert!(!grounds.is_empty(), "no ground at {shell:?}");
    let (left, top) = (shell.left().0, shell.top().0);
    let (right, bottom) = (shell.right().0, shell.bottom().0);
    let span = outer.ceil() as usize;
    for (dx, dy) in (0..span).flat_map(|x| (0..span).map(move |y| (x, y))) {
        let (dx, dy) = (dx as f32 + 0.5, dy as f32 + 0.5);
        for (x, y) in [
            (left + dx, top + dy),
            (right - dx, top + dy),
            (left + dx, bottom - dy),
            (right - dx, bottom - dy),
        ] {
            if within(curve, inner, x, y) {
                continue;
            }
            let painter = grounds.iter().find(|quad| paints(quad, x, y));
            assert!(
                painter.is_none(),
                "the ground paints ({x}, {y}): {painter:?}"
            );
        }
    }
}

/// gpui clips to a rectangle, so a floating frame's ground rounds inside the border's corners.
#[gpui::test]
fn a_floating_frames_ground_keeps_inside_its_rounded_border(cx: &mut TestAppContext) {
    let view = Framed {
        framed: true,
        platform: None,
    };
    let (shell, quads) = floating(view, cx);
    assert_ground_inside_border(shell, &quads);
}

/// A forced platform picks the window controls alone; the frame still rounds the ground.
#[gpui::test]
fn a_framed_shell_with_a_platform_keeps_inside_its_border(cx: &mut TestAppContext) {
    let view = Framed {
        framed: true,
        platform: Some(Platform::Linux),
    };
    let (shell, quads) = floating(view, cx);
    assert_ground_inside_border(shell, &quads);
}

/// Outside a frame nothing rounds the window, so the ground keeps its square corners.
#[gpui::test]
fn a_lone_shell_keeps_square_corners(cx: &mut TestAppContext) {
    let view = Framed {
        framed: false,
        platform: None,
    };
    let (shell, quads) = floating(view, cx);
    let (left, top) = (shell.left().0 + 0.5, shell.top().0 + 0.5);
    let (right, bottom) = (shell.right().0 - 0.5, shell.bottom().0 - 0.5);
    for (x, y) in [(left, top), (right, top), (left, bottom), (right, bottom)] {
        let painted = quads
            .iter()
            .any(|quad| quad.bounds == shell && paints(quad, x, y));
        assert!(painted, "the ground leaves ({x}, {y}) bare");
    }
}
