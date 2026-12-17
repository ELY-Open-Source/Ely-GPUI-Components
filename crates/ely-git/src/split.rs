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

/// Everything one split row's divider needs to draw and answer presses.
pub(super) struct DividerSpec<'a> {
    pub(super) id: &'a ElementId,
    pub(super) ix: usize,
    pub(super) split_ratio: f32,
    pub(super) label: &'a SharedString,
    pub(super) hover: Hsla,
    pub(super) divider_width: Pixels,
    pub(super) draggable: bool,
    pub(super) focusable: bool,
    pub(super) focus: &'a FocusHandle,
    pub(super) drag_owner: EntityId,
    pub(super) key_handler: Option<OnSplitRatio>,
}

/// One split row's divider: its hit target, accessible name and drag payload.
pub(super) fn divider_handle(spec: DividerSpec<'_>, cx: &App) -> AnyElement {
    let DividerSpec {
        id,
        ix,
        split_ratio,
        label,
        hover,
        divider_width,
        draggable,
        focusable,
        focus,
        drag_owner,
        key_handler,
    } = spec;
    let focus = focus.clone();
    let handle = div()
        .id((id.clone(), format!("divider-{ix}")))
        .debug_selector(move || format!("diff-divider-{ix}"))
        .flex_none()
        .w(divider_width)
        .when(draggable, |handle| {
            handle
                .cursor_ew_resize()
                .hover(|handle| handle.bg(hover))
                .on_drag(SplitDrag { owner: drag_owner }, |_, _, _, cx| {
                    cx.new(|_| EmptyView)
                })
                .when(focusable, |handle| {
                    handle
                        .role(Role::Splitter)
                        .aria_label(label.clone())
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
                            if (next - split_ratio).abs() > f32::EPSILON
                                && let Some(handler) = &key_handler
                            {
                                handler(next, window, cx);
                            }
                        })
                })
        });
    handle.into_any_element()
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
