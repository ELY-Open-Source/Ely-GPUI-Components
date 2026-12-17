//! Split diff divider geometry and drag interaction.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ElementId, EmptyView, EntityId, FocusHandle, Hsla, Orientation,
    Pixels, Role, SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::*,
    transparent_black,
};

use crate::{i18n, primitives::FocusRing};

/// The least share of a split's width the old pane keeps.
pub(super) const SPLIT_MIN: f32 = 0.2;
/// The most share of a split's width the old pane keeps.
pub(super) const SPLIT_MAX: f32 = 0.8;

pub(super) type OnSplitRatio = Rc<dyn Fn(f32, &mut Window, &mut App)>;

pub(super) struct SplitDrag {
    pub(super) owner: EntityId,
}

#[derive(Default)]
pub(super) struct SplitBounds {
    pub(super) row: Bounds<Pixels>,
    pub(super) area: Bounds<Pixels>,
}

/// Clamps a host's split share, logging and defaulting a non-finite one.
pub(super) fn ratio(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(SPLIT_MIN, SPLIT_MAX)
    } else {
        log::error!("diff viewer: split ratio {value} is not finite; the default stays");
        0.5
    }
}

/// One split row's gap where the divider stands; the overlay above it takes presses.
pub(super) fn divider_gap(id: &ElementId, ix: usize, divider_width: Pixels) -> AnyElement {
    div()
        .id((id.clone(), format!("divider-{ix}")))
        .debug_selector(move || format!("diff-divider-{ix}"))
        .flex_none()
        .w(divider_width)
        .into_any_element()
}

/// Everything the divider over the whole split needs to draw and answer presses and keys.
pub(super) struct Splitter<'a> {
    pub(super) id: &'a ElementId,
    pub(super) left: Pixels,
    pub(super) split_ratio: f32,
    pub(super) label: SharedString,
    pub(super) hover: Hsla,
    pub(super) line: Hsla,
    pub(super) hairline: Pixels,
    pub(super) divider_width: Pixels,
    pub(super) focus: Option<FocusHandle>,
    pub(super) drag_owner: EntityId,
    pub(super) on_change: Option<OnSplitRatio>,
}

/// The divider's line over every row; with an owner's handler, its drag target and the one splitter Tab stop.
pub(super) fn splitter(spec: Splitter<'_>, cx: &App) -> AnyElement {
    let Splitter {
        id,
        left,
        split_ratio,
        label,
        hover,
        line,
        hairline,
        divider_width,
        focus,
        drag_owner,
        on_change,
    } = spec;
    div()
        .id((id.clone(), "splitter"))
        .debug_selector(|| "diff-splitter".to_owned())
        .absolute()
        .top_0()
        .bottom_0()
        .left(left)
        .w(divider_width)
        .flex()
        .justify_center()
        .when_some(on_change.zip(focus), |handle, (on_change, focus)| {
            handle
                .cursor_ew_resize()
                .hover(|handle| handle.bg(hover))
                .on_drag(SplitDrag { owner: drag_owner }, |_, _, _, cx| {
                    cx.new(|_| EmptyView)
                })
                .role(Role::Splitter)
                .aria_label(label)
                .aria_numeric_value(f64::from((split_ratio * 100.0).round()))
                .aria_min_numeric_value(f64::from((SPLIT_MIN * 100.0).round()))
                .aria_max_numeric_value(f64::from((SPLIT_MAX * 100.0).round()))
                .aria_orientation(Orientation::Horizontal)
                .track_focus(&focus)
                .border_1()
                .border_color(transparent_black())
                .focus_ring(cx)
                .on_key_down(move |event, window, cx| {
                    let next = match event.keystroke.key.as_str() {
                        "left" => split_ratio - 0.05,
                        "right" => split_ratio + 0.05,
                        "home" => SPLIT_MIN,
                        "end" => SPLIT_MAX,
                        _ => return,
                    }
                    .clamp(SPLIT_MIN, SPLIT_MAX);
                    cx.stop_propagation();
                    if (next - split_ratio).abs() > f32::EPSILON {
                        on_change(next, window, cx);
                    }
                })
        })
        .child(
            div()
                .w(hairline)
                .h_full()
                .bg(line)
                .debug_selector(|| "diff-divider-line".to_owned()),
        )
        .into_any_element()
}

/// Whether a row's measured bounds move the divider; rows differ only in height and place down the list.
pub(super) fn moves_divider(kept: Bounds<Pixels>, row: Bounds<Pixels>) -> bool {
    kept.origin.x != row.origin.x || kept.size.width != row.size.width
}

/// A pointer position as the old pane's share of the measured split content.
pub(super) fn ratio_at(x: Pixels, bounds: Bounds<Pixels>, divider_width: Pixels) -> Option<f32> {
    let travel = bounds.size.width - divider_width;
    (travel > Pixels::ZERO)
        .then(|| ((x - bounds.left() - divider_width * 0.5) / travel).clamp(SPLIT_MIN, SPLIT_MAX))
}

/// Text the splitter exposes to assistive technology.
pub(super) fn label(cx: &App) -> SharedString {
    i18n::text(cx, "git.diff.divider", &[])
}

#[cfg(test)]
mod tests {
    use gpui::{bounds, point, px, size};

    use super::moves_divider;

    #[test]
    fn only_a_rows_left_edge_or_width_moves_the_divider() {
        let kept = bounds(point(px(10.), px(0.)), size(px(300.), px(20.)));
        let lower = bounds(point(px(10.), px(40.)), size(px(300.), px(24.)));
        assert!(!moves_divider(kept, lower), "another row down the list");
        assert!(moves_divider(
            kept,
            bounds(point(px(12.), px(0.)), size(px(300.), px(20.)))
        ));
        assert!(moves_divider(
            kept,
            bounds(point(px(10.), px(0.)), size(px(280.), px(20.)))
        ));
    }
}
