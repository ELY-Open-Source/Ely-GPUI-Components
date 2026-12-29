//! Per-pane scrollbars and shared horizontal offsets for [`DiffViewer`].

use std::cell::Cell;
use std::rc::Rc;

use ely_core::layout::{ScrollModel, ScrollPlace, ScrollSource, Scrollbar, ScrollbarVisibility};
use gpui::{
    Axis, ElementId, Entity, Hsla, ParentElement, Pixels, Point, UniformListScrollHandle, Window,
    div, point, prelude::*,
};

use super::*;

#[derive(Clone, Copy)]
pub(super) struct ScrollbarStyle {
    pub(super) rounded: bool,
    pub(super) inset: bool,
    pub(super) visibility: ScrollbarVisibility,
}

impl ScrollbarStyle {
    pub(super) fn track(self, window: &Window, cx: &App) -> Pixels {
        let thickness = cx
            .theme()
            .scrollbar_thickness()
            .to_pixels(window.rem_size());
        if self.inset {
            cx.theme()
                .scrollbar_track()
                .to_pixels(window.rem_size())
                .max(thickness)
        } else {
            thickness
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Geometry {
    pub(super) split: bool,
    pub(super) row_left: Pixels,
    pub(super) row_width: Pixels,
    pub(super) divider_width: Pixels,
    pub(super) split_ratio: f32,
}

pub(super) fn geometry(
    bounds: &Entity<SplitBounds>,
    split: bool,
    divider_width: Pixels,
    split_ratio: f32,
    window: &Window,
    cx: &App,
) -> Geometry {
    let state = bounds.read(cx);
    let area_width = if state.area.size.width > Pixels::ZERO {
        state.area.size.width
    } else {
        window.viewport_size().width
    };
    let (row_left, row_width) = if split && state.row.size.width > Pixels::ZERO {
        (state.row.left() - state.area.left(), state.row.size.width)
    } else {
        (Pixels::ZERO, area_width)
    };
    Geometry {
        split,
        row_left,
        row_width,
        divider_width,
        split_ratio,
    }
}

#[derive(Default)]
pub(super) struct HorizontalState {
    desired: Cell<Pixels>,
    max: [Cell<Pixels>; 3],
    viewport: [Cell<Pixels>; 3],
}

impl HorizontalState {
    pub(super) fn configure(&self, layout: &measure::ScrollLayout, split: bool) {
        for slot in 0..3 {
            self.max[slot].set(layout.max_x[slot]);
            self.viewport[slot].set(layout.viewport[slot]);
        }
        let active = if split {
            layout.max_x[1].max(layout.max_x[2])
        } else {
            layout.max_x[0]
        };
        self.desired
            .set(self.desired.get().clamp(Pixels::ZERO, active));
    }

    pub(super) fn current(&self, slot: usize) -> Pixels {
        self.desired.get().clamp(Pixels::ZERO, self.max[slot].get())
    }

    pub(super) fn offset_x(&self, slot: usize) -> Pixels {
        -self.current(slot)
    }

    fn set_ratio(&self, slot: usize, ratio: f32) -> bool {
        let max = self.max[slot].get();
        if max <= Pixels::ZERO {
            return false;
        }
        let current = self.current(slot);
        let next = (max * ratio.clamp(0.0, 1.0)).clamp(Pixels::ZERO, max);
        if next == current {
            return false;
        }
        self.desired.set(next);
        true
    }

    pub(super) fn scroll_by(&self, slot: usize, delta: Pixels) -> bool {
        let max = self.max[slot].get();
        if max <= Pixels::ZERO {
            return false;
        }
        let current = self.current(slot);
        let next = (current + delta).clamp(Pixels::ZERO, max);
        if next == current {
            return false;
        }
        self.desired.set(next);
        true
    }
}

pub(super) fn wheel_handler(
    state: Rc<HorizontalState>,
    geometry: Geometry,
    bounds: Entity<SplitBounds>,
) -> impl Fn(&gpui::ScrollEvent, &mut Window, &mut App) + 'static {
    move |event, window, cx| {
        let delta_x = match event.delta {
            gpui::ScrollDelta::Pixels(delta) => delta.x,
            gpui::ScrollDelta::Lines(lines) => window.line_height() * lines.x,
        };
        if delta_x == Pixels::ZERO {
            return;
        }
        let slot = if geometry.split {
            let area = bounds.read(cx).area;
            let local_x = event.position.x - area.left();
            let divider = geometry.row_left
                + (geometry.row_width - geometry.divider_width) * geometry.split_ratio
                + geometry.divider_width * 0.5;
            if local_x < divider { 1 } else { 2 }
        } else {
            0
        };
        if state.scroll_by(slot, -delta_x) {
            cx.refresh_windows();
        }
    }
}

#[derive(Clone)]
struct PaneScroll {
    state: Rc<HorizontalState>,
    slot: usize,
}

impl ScrollModel for PaneScroll {
    fn place(&self, axis: Axis, _cx: &App) -> Option<ScrollPlace> {
        if axis != Axis::Horizontal {
            return None;
        }
        let max = self.state.max[self.slot].get();
        let viewport = self.state.viewport[self.slot].get();
        (max > Pixels::ZERO && viewport > Pixels::ZERO).then(|| ScrollPlace {
            span: viewport,
            shown: (viewport / (viewport + max)).clamp(0.0, 1.0),
            passed: (self.state.current(self.slot) / max).clamp(0.0, 1.0),
        })
    }

    fn span(&self, axis: Axis, _cx: &App) -> Option<Pixels> {
        (axis == Axis::Horizontal)
            .then(|| self.state.viewport[self.slot].get())
            .filter(|span| *span > Pixels::ZERO)
    }

    fn set(&self, axis: Axis, ratio: f32, cx: &mut App) {
        if axis == Axis::Horizontal && self.state.set_ratio(self.slot, ratio) {
            cx.refresh_windows();
        }
    }

    fn offset(&self, _cx: &App) -> Point<Pixels> {
        point(-self.state.current(self.slot), Pixels::ZERO)
    }
}

fn bar(
    id: ElementId,
    source: impl Into<ScrollSource>,
    axis: Axis,
    style: ScrollbarStyle,
) -> AnyElement {
    Scrollbar::new(id, source, axis)
        .visibility(style.visibility)
        .rounded(style.rounded)
        .inset(style.inset)
        .into_any_element()
}

fn vertical_bar(
    id: ElementId,
    scroll: &UniformListScrollHandle,
    style: ScrollbarStyle,
) -> AnyElement {
    bar(id, scroll, Axis::Vertical, style)
}

fn horizontal_bar(
    id: ElementId,
    state: Rc<HorizontalState>,
    slot: usize,
    style: ScrollbarStyle,
) -> AnyElement {
    bar(
        id,
        ScrollSource::Model(Rc::new(PaneScroll { state, slot })),
        Axis::Horizontal,
        style,
    )
}

fn vertical_overlay(
    id: &ElementId,
    scroll: &UniformListScrollHandle,
    style: ScrollbarStyle,
    track: Pixels,
    geometry: Geometry,
) -> AnyElement {
    let cell = |slot: usize, left: Pixels| -> AnyElement {
        let id = (
            id.clone(),
            SharedString::from(format!("diff-scrollbar-y-{slot}")),
        );
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(left)
            .w(track)
            .debug_selector(move || format!("diff-scrollbar-y-{slot}"))
            .child(vertical_bar(id.into(), scroll, style))
            .into_any_element()
    };
    let overlay = div().absolute().top_0().left_0().right_0().bottom(track);
    if !geometry.split {
        return overlay
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right_0()
                    .w(track)
                    .debug_selector(|| "diff-scrollbar-y-0".to_owned())
                    .child(vertical_bar(
                        (id.clone(), SharedString::from("diff-scrollbar-y-0")).into(),
                        scroll,
                        style,
                    )),
            )
            .into_any_element();
    }
    let available = (geometry.row_width - geometry.divider_width).max(Pixels::ZERO);
    let left_x = geometry.row_left + available * geometry.split_ratio - track;
    let right_x = geometry.row_left + geometry.row_width - track;
    overlay
        .child(cell(1, left_x))
        .child(cell(2, right_x))
        .into_any_element()
}

#[derive(Clone, Copy)]
pub(super) struct GutterStrip {
    visible: bool,
    widths: [Pixels; 3],
    unified_offset: Pixels,
    color: Hsla,
}

impl GutterStrip {
    pub(super) fn new(
        visible: bool,
        track: Pixels,
        hairline: Pixels,
        gap: Pixels,
        widths: [Pixels; 3],
        color: Hsla,
    ) -> Self {
        let unified_offset = hairline
            + if track > Pixels::ZERO {
                Pixels::ZERO
            } else {
                gap
            };
        Self {
            visible,
            widths,
            unified_offset,
            color,
        }
    }
}

pub(super) fn gutter_backdrop(
    geometry: Geometry,
    track: Pixels,
    gutter: GutterStrip,
) -> AnyElement {
    let backdrop = div().absolute().top_0().bottom(track).left_0().right_0();
    if !gutter.visible {
        return backdrop.into_any_element();
    }
    if geometry.split {
        let available = (geometry.row_width - geometry.divider_width).max(Pixels::ZERO);
        let left_total = available * geometry.split_ratio;
        let right_left = geometry.row_left + left_total + geometry.divider_width;
        backdrop
            .child(
                div()
                    .debug_selector(|| "diff-gutter-backdrop-left".into())
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(geometry.row_left)
                    .w(gutter.widths[1])
                    .bg(gutter.color),
            )
            .child(
                div()
                    .debug_selector(|| "diff-gutter-backdrop-right".into())
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(right_left)
                    .w(gutter.widths[2])
                    .bg(gutter.color),
            )
            .into_any_element()
    } else {
        backdrop
            .child(
                div()
                    .debug_selector(|| "diff-gutter-backdrop-unified".into())
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(gutter.unified_offset)
                    .w(gutter.widths[0])
                    .bg(gutter.color),
            )
            .into_any_element()
    }
}

fn bottom_row(
    id: &ElementId,
    state: Rc<HorizontalState>,
    style: ScrollbarStyle,
    track: Pixels,
    geometry: Geometry,
    text_left: [Pixels; 3],
    gutter: GutterStrip,
) -> AnyElement {
    let horizontal_cell = |slot: usize| -> AnyElement {
        let id = (
            id.clone(),
            SharedString::from(format!("diff-scrollbar-x-{slot}")),
        );
        div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .debug_selector(move || format!("diff-scrollbar-x-{slot}"))
            .child(horizontal_bar(id.into(), state.clone(), slot, style))
            .into_any_element()
    };
    let corner = || div().flex_none().w(track).h_full();
    let gutter_cell =
        |total: Pixels, offset: Pixels, width: Pixels, slot: &'static str| -> AnyElement {
            let cell = div().relative().flex_none().w(total).h_full();
            let cell = if gutter.visible && width > Pixels::ZERO {
                cell.child(
                    div()
                        .debug_selector(move || format!("diff-gutter-fill-{slot}"))
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(offset)
                        .w(width)
                        .bg(gutter.color),
                )
            } else {
                cell
            };
            cell.into_any_element()
        };
    if !geometry.split {
        return div()
            .flex()
            .flex_none()
            .h(track)
            .min_h_0()
            .w_full()
            .child(gutter_cell(
                text_left[0],
                gutter.unified_offset,
                gutter.widths[0],
                "unified",
            ))
            .child(horizontal_cell(0))
            .child(corner())
            .into_any_element();
    }
    let available = (geometry.row_width - geometry.divider_width).max(Pixels::ZERO);
    let left_total = available * geometry.split_ratio;
    let left_grid = left_total;
    let gap = geometry.divider_width;
    let left = div()
        .flex()
        .flex_none()
        .w(left_grid)
        .h_full()
        .child(gutter_cell(
            text_left[1],
            Pixels::ZERO,
            gutter.widths[1],
            "left",
        ))
        .child(horizontal_cell(1))
        .child(corner());
    let divider = div().flex_none().w(gap).h_full();
    let right = div()
        .flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .child(gutter_cell(
            text_left[2],
            Pixels::ZERO,
            gutter.widths[2],
            "right",
        ))
        .child(horizontal_cell(2))
        .child(corner());
    div()
        .relative()
        .flex_none()
        .h(track)
        .min_h_0()
        .w_full()
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(geometry.row_left)
                .w(geometry.row_width)
                .flex()
                .child(left)
                .child(divider)
                .child(right),
        )
        .into_any_element()
}

pub(super) struct Chrome<'a> {
    pub(super) id: &'a ElementId,
    pub(super) content: AnyElement,
    pub(super) scroll: &'a UniformListScrollHandle,
    pub(super) state: Rc<HorizontalState>,
    pub(super) style: Option<ScrollbarStyle>,
    pub(super) track: Pixels,
    pub(super) geometry: Geometry,
    pub(super) text_left: [Pixels; 3],
    pub(super) gutter: GutterStrip,
}

pub(super) fn frame(chrome: Chrome<'_>) -> (AnyElement, Option<AnyElement>) {
    let Some(style) = chrome.style.filter(|_| chrome.track > Pixels::ZERO) else {
        return (chrome.content, None);
    };
    let overlay = vertical_overlay(
        chrome.id,
        chrome.scroll,
        style,
        chrome.track,
        chrome.geometry,
    );
    let bottom = bottom_row(
        chrome.id,
        chrome.state,
        style,
        chrome.track,
        chrome.geometry,
        chrome.text_left,
        chrome.gutter,
    );
    let body = div()
        .size_full()
        .flex()
        .flex_col()
        .child(div().relative().flex_1().min_h_0().child(chrome.content))
        .child(bottom)
        .into_any_element();
    (body, Some(overlay))
}

#[cfg(test)]
mod tests {
    use gpui::{Pixels, px};

    use super::HorizontalState;
    use crate::viewer::measure::ScrollLayout;

    #[test]
    fn horizontal_desired_offset_clamps_per_pane() {
        let state = HorizontalState::default();
        state.configure(
            &ScrollLayout {
                max_x: [Pixels::ZERO, px(100.0), px(500.0)],
                viewport: [Pixels::ZERO, px(200.0), px(200.0)],
                text_left: [px(0.0), px(0.0), px(0.0)],
            },
            true,
        );
        assert!(state.set_ratio(2, 0.5));
        assert_eq!(state.current(1), px(100.0));
        assert_eq!(state.current(2), px(250.0));
        assert_eq!(state.offset_x(2), px(-250.0));
        assert!(state.set_ratio(1, 0.25));
        assert_eq!(state.current(1), px(25.0));
        assert_eq!(state.current(2), px(25.0));
        assert!(state.set_ratio(1, 1.0));
        assert_eq!(state.current(1), px(100.0));
        assert_eq!(state.current(2), px(100.0));
        assert!(state.set_ratio(2, 1.0));
        assert_eq!(state.current(1), px(100.0));
        assert_eq!(state.current(2), px(500.0));
        assert!(!state.scroll_by(1, px(10.0)));
        assert!(state.scroll_by(1, px(-10.0)));
        assert_eq!(state.current(1), px(90.0));
        assert_eq!(state.current(2), px(90.0));
    }
}
