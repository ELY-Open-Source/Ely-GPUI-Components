use gpui::{
    App, Bounds, InteractiveElement, IntoElement, ParentElement, PathBuilder, Pixels, RenderOnce,
    Styled, Window, canvas, div, point, prelude::FluentBuilder as _, size,
};

use crate::{
    graph::{GraphRow, Half},
    theme::{ActiveTheme, ControlSize, IconSize},
};

/// One commit row's graph lanes, `span` wide so rows line up.
///
/// ```
/// use ely_git::{CommitGraph, lanes};
/// use gpui::px;
///
/// let row = lanes([("a1b2c3d", &[][..])]).remove(0);
/// let graph = CommitGraph::new(row, 1).width(px(24.0)).height(px(32.0));
/// ```
#[derive(IntoElement)]
pub struct CommitGraph {
    row: GraphRow,
    span: usize,
    width: Option<Pixels>,
    height: Option<Pixels>,
    capped: bool,
}

impl CommitGraph {
    /// Paints `row`'s lanes across `span` lanes.
    pub fn new(row: GraphRow, span: usize) -> Self {
        Self {
            row,
            span,
            width: None,
            height: None,
            capped: false,
        }
    }

    /// Sets the total width; defaults to one medium icon per lane.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    /// Sets the row height; defaults to a large control's height.
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = Some(height);
        self
    }

    /// Keeps it to a quarter of the row it shares with a commit's text.
    pub(crate) fn capped(mut self) -> Self {
        self.capped = true;
        self
    }
}

impl RenderOnce for CommitGraph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let rem = window.rem_size();
        let palette = theme.colors.chart;
        let stroke = theme.chart().hairline * 1.5;
        let Self {
            row,
            span,
            width,
            height,
            capped,
        } = self;
        let width =
            width.unwrap_or_else(|| theme.icon_size(IconSize::Md).to_pixels(rem) * span as f32);
        let height = height.unwrap_or_else(|| theme.control_height(ControlSize::Lg).to_pixels(rem));
        div()
            .debug_selector(|| "commit-graph".into())
            .flex_none()
            .w(width)
            .when(capped, |row| row.max_w(gpui::relative(0.25)))
            .h(height)
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds: Bounds<Pixels>, _, window, _| {
                        let lane = bounds.size.width / span.max(1) as f32;
                        let x = |at: usize| bounds.origin.x + lane * (at as f32 + 0.5);
                        let (top, middle, bottom) = (
                            bounds.origin.y,
                            bounds.origin.y + height / 2.0,
                            bounds.origin.y + height,
                        );
                        for piece in &row.strokes {
                            let (from, to) = match piece.half {
                                Half::Top => {
                                    (point(x(piece.from), top), point(x(piece.to), middle))
                                }
                                Half::Bottom => {
                                    (point(x(piece.from), middle), point(x(piece.to), bottom))
                                }
                                Half::Through => {
                                    (point(x(piece.from), top), point(x(piece.to), bottom))
                                }
                            };
                            let color = palette[piece.from.max(piece.to) % palette.len()];
                            let mut path = PathBuilder::stroke(stroke);
                            path.move_to(from);
                            path.line_to(to);
                            match path.build() {
                                Ok(path) => window.paint_path(path, color),
                                Err(_) => {
                                    crate::error!("commit graph: a stroke failed to build")
                                }
                            }
                        }
                        let dot = lane * 0.45;
                        let center = point(x(row.lane), middle);
                        window.paint_quad(
                            gpui::fill(
                                Bounds::new(center - point(dot / 2.0, dot / 2.0), size(dot, dot)),
                                palette[row.lane % palette.len()],
                            )
                            .corner_radii(dot / 2.0),
                        );
                    },
                )
                .size_full(),
            )
    }
}
