use gpui::{
    AnyElement, App, Bounds, Corners, CursorStyle, Decorations, HitboxBehavior, IntoElement,
    MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement, Pixels, Point, RenderOnce,
    ResizeEdge, Size, Styled, Tiling, Window, canvas, div, point, prelude::*, size,
};
use smallvec::SmallVec;

use crate::{
    primitives::{Scoped, scoped},
    theme::{ActiveTheme, Radius},
};

const PANE_RADIUS: Radius = Radius::Lg;

/// The radius inside a floating frame's hairline, in scope while the frame's content lays out.
#[derive(Clone)]
struct InnerRadius(Pixels);

/// The radius inside the enclosing floating `ResizeBorder`'s hairline; `None` outside one, or when it is tiled, glass or server-drawn.
///
/// gpui clips to a rectangle rather than a rounded box, so a full-bleed ground inside the frame
/// rounds by this radius, or it shows past the border's corners.
pub(super) fn inner_radius(cx: &App) -> Option<Pixels> {
    scoped::current::<InnerRadius>(cx).map(|radius| radius.0)
}

/// The untiled edge or corner `pos` grabs, within `inset`.
fn resize_edge(
    pos: Point<Pixels>,
    inset: Pixels,
    size: Size<Pixels>,
    tiling: Tiling,
) -> Option<ResizeEdge> {
    let (top, bottom) = (
        !tiling.top && pos.y < inset,
        !tiling.bottom && pos.y >= size.height - inset,
    );
    let (left, right) = (
        !tiling.left && pos.x < inset,
        !tiling.right && pos.x >= size.width - inset,
    );
    Some(match (top, bottom, left, right) {
        (true, _, true, _) => ResizeEdge::TopLeft,
        (true, _, _, true) => ResizeEdge::TopRight,
        (true, ..) => ResizeEdge::Top,
        (_, true, true, _) => ResizeEdge::BottomLeft,
        (_, true, _, true) => ResizeEdge::BottomRight,
        (_, true, ..) => ResizeEdge::Bottom,
        (.., true, _) => ResizeEdge::Left,
        (.., true) => ResizeEdge::Right,
        _ => return None,
    })
}

/// The bands, `inset` deep, along the untiled edges of a `size` window, where a press resizes it.
fn grips(inset: Pixels, window: Size<Pixels>, tiling: Tiling) -> Vec<Bounds<Pixels>> {
    let (width, height) = (window.width, window.height);
    [
        (
            tiling.top,
            point(Pixels::ZERO, Pixels::ZERO),
            size(width, inset),
        ),
        (
            tiling.bottom,
            point(Pixels::ZERO, height - inset),
            size(width, inset),
        ),
        (
            tiling.left,
            point(Pixels::ZERO, Pixels::ZERO),
            size(inset, height),
        ),
        (
            tiling.right,
            point(width - inset, Pixels::ZERO),
            size(inset, height),
        ),
    ]
    .into_iter()
    .filter(|(tiled, ..)| !tiled)
    .map(|(_, origin, extent)| Bounds::new(origin, extent))
    .collect()
}

fn cursor(edge: ResizeEdge) -> CursorStyle {
    match edge {
        ResizeEdge::Top | ResizeEdge::Bottom => CursorStyle::ResizeUpDown,
        ResizeEdge::Left | ResizeEdge::Right => CursorStyle::ResizeLeftRight,
        ResizeEdge::TopLeft | ResizeEdge::BottomRight => CursorStyle::ResizeUpLeftDownRight,
        ResizeEdge::TopRight | ResizeEdge::BottomLeft => CursorStyle::ResizeUpRightDownLeft,
    }
}

/// Resize margin, hairline and shadow for a client-drawn window; else a plain box.
///
/// The bands along the untiled edges resize the window over whatever lies beneath them.
///
/// ```
/// use ely_core::shell::ResizeBorder;
/// use gpui::{ParentElement, div};
///
/// let frame = ResizeBorder::new().child(div());
/// ```
#[derive(IntoElement, Default)]
pub struct ResizeBorder {
    children: SmallVec<[AnyElement; 2]>,
    glass: bool,
}

impl ResizeBorder {
    /// An empty border.
    pub fn new() -> Self {
        Self::default()
    }

    /// Leaves a see-through window to its content, edge to edge: no margin, ground, hairline nor shadow; the edges still resize it.
    pub fn glass(mut self) -> Self {
        self.glass = true;
        self
    }
}

impl ParentElement for ResizeBorder {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ResizeBorder {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Decorations::Client { tiling } = window.window_decorations() else {
            return div().size_full().children(self.children).into_any_element();
        };
        let theme = cx.theme();
        let inset = theme.window_inset().to_pixels(window.rem_size());
        let glass = self.glass;
        window.set_client_inset(if glass { Pixels::ZERO } else { inset });
        let radius = theme.radius(PANE_RADIUS);
        let floating = !tiling.is_tiled() && !glass;
        let rem = window.rem_size();
        let corner = if floating {
            radius.to_pixels(rem)
        } else {
            Pixels::ZERO
        };
        window.set_client_corner_radii(Corners::all(corner));
        let shadow = theme.window_shadow(rem);
        let inner =
            InnerRadius((radius.to_pixels(window.rem_size()) - theme.hairline()).max(Pixels::ZERO));
        let children = self.children.into_iter().map(|child| {
            if floating {
                Scoped::new(inner.clone(), child).into_any_element()
            } else {
                child
            }
        });
        let margin = if glass { Pixels::ZERO } else { inset };
        div()
            .id("resize-border")
            .size_full()
            .when(!tiling.top, |edge| edge.pt(margin))
            .when(!tiling.bottom, |edge| edge.pb(margin))
            .when(!tiling.left, |edge| edge.pl(margin))
            .when(!tiling.right, |edge| edge.pr(margin))
            .child(
                div()
                    .size_full()
                    .overflow_hidden()
                    .cursor(CursorStyle::Arrow)
                    .when(!glass, |pane| pane.bg(theme.colors.bg))
                    .when(floating, |pane| {
                        pane.rounded(radius)
                            .border_1()
                            .border_color(theme.colors.border_strong)
                            .shadow(shadow)
                    })
                    .children(children),
            )
            .child(
                canvas(
                    // Not `window_bounds`: maximized, it holds the restore size.
                    move |_, window, _| {
                        grips(inset, window.viewport_size(), tiling)
                            .into_iter()
                            .map(|band| window.insert_hitbox(band, HitboxBehavior::BlockMouse))
                            .collect::<Vec<_>>()
                    },
                    move |_, bands, window, _| {
                        let (at, size) = (window.mouse_position(), window.viewport_size());
                        let hovered = bands.iter().find(|band| band.is_hovered(window));
                        if let (Some(band), Some(edge)) =
                            (hovered, resize_edge(at, inset, size, tiling))
                        {
                            window.set_cursor_style(cursor(edge), band);
                        }
                        let pressed = bands.clone();
                        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                            let size = window.viewport_size();
                            if !phase.bubble()
                                || event.button != MouseButton::Left
                                || !pressed.iter().any(|band| band.is_hovered(window))
                            {
                                return;
                            }
                            if let Some(edge) = resize_edge(event.position, inset, size, tiling) {
                                crate::info!("window: resize from {:?}", edge);
                                cx.stop_propagation();
                                window.start_window_resize(edge);
                            }
                        });
                        // A move within one band can cross from an edge to a corner.
                        window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, _| {
                            if phase.bubble() && bands.iter().any(|band| band.is_hovered(window)) {
                                window.refresh();
                            }
                        });
                    },
                )
                .absolute()
                .size_full(),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Bounds, ResizeEdge, Tiling, point, px, size};

    use super::{grips, resize_edge};

    #[test]
    fn corners_win_over_edges_and_the_middle_is_free() {
        let window = size(px(400.0), px(300.0));
        let at =
            |x: f32, y: f32| resize_edge(point(px(x), px(y)), px(10.0), window, Tiling::default());
        assert_eq!(at(2.0, 2.0), Some(ResizeEdge::TopLeft));
        assert_eq!(at(398.0, 5.0), Some(ResizeEdge::TopRight));
        assert_eq!(at(200.0, 3.0), Some(ResizeEdge::Top));
        assert_eq!(at(1.0, 299.0), Some(ResizeEdge::BottomLeft));
        assert_eq!(at(395.0, 295.0), Some(ResizeEdge::BottomRight));
        assert_eq!(at(200.0, 295.0), Some(ResizeEdge::Bottom));
        assert_eq!(at(4.0, 150.0), Some(ResizeEdge::Left));
        assert_eq!(at(396.0, 150.0), Some(ResizeEdge::Right));
        assert_eq!(at(200.0, 150.0), None);
    }

    #[test]
    fn a_tiled_edge_grabs_nothing() {
        let window = size(px(400.0), px(300.0));
        let at =
            |x: f32, y: f32, tiling| resize_edge(point(px(x), px(y)), px(10.0), window, tiling);
        let left = Tiling {
            top: true,
            left: true,
            bottom: true,
            right: false,
        };
        assert_eq!(at(4.0, 150.0, left), None);
        assert_eq!(at(200.0, 3.0, left), None);
        assert_eq!(at(398.0, 5.0, left), Some(ResizeEdge::Right));
        assert_eq!(at(396.0, 295.0, left), Some(ResizeEdge::Right));
        // Maximized or full screen, every edge is tiled.
        for (x, y) in [(2.0, 2.0), (396.0, 150.0), (200.0, 295.0), (398.0, 298.0)] {
            assert_eq!(at(x, y, Tiling::tiled()), None);
        }
    }

    #[test]
    fn the_grips_line_the_untiled_edges() {
        let window = size(px(400.0), px(300.0));
        let band =
            |x: f32, y: f32, w: f32, h: f32| Bounds::new(point(px(x), px(y)), size(px(w), px(h)));
        assert_eq!(
            grips(px(10.0), window, Tiling::default()),
            [
                band(0.0, 0.0, 400.0, 10.0),
                band(0.0, 290.0, 400.0, 10.0),
                band(0.0, 0.0, 10.0, 300.0),
                band(390.0, 0.0, 10.0, 300.0),
            ]
        );
        let left = Tiling {
            top: true,
            left: true,
            bottom: true,
            right: false,
        };
        assert_eq!(
            grips(px(10.0), window, left),
            [band(390.0, 0.0, 10.0, 300.0)]
        );
        assert!(grips(px(10.0), window, Tiling::tiled()).is_empty());
    }

    #[test]
    fn a_point_lies_in_a_grip_exactly_when_it_resizes() {
        let (window, inset) = (size(px(40.0), px(30.0)), px(4.0));
        for bits in 0..16u8 {
            let tiling = Tiling {
                top: bits & 1 != 0,
                bottom: bits & 2 != 0,
                left: bits & 4 != 0,
                right: bits & 8 != 0,
            };
            let bands = grips(inset, window, tiling);
            for y in 0..60 {
                for x in 0..80 {
                    let at = point(px(x as f32 / 2.0), px(y as f32 / 2.0));
                    assert_eq!(
                        bands.iter().any(|band| band.contains(&at)),
                        resize_edge(at, inset, window, tiling).is_some(),
                        "{at:?} under {tiling:?}"
                    );
                }
            }
        }
    }
}
