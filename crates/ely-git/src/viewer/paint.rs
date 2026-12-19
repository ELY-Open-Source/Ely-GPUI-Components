use gpui::{
    AnyElement, App, ElementId, Entity, Hsla, InteractiveElement, IntoElement, ParentElement,
    Pixels, Role, Styled, canvas, div, prelude::*, relative,
};

use crate::{
    i18n,
    split::{self, SplitBounds},
    typography::Ellipsis,
};

pub(super) fn gutter(
    at: String,
    nested: bool,
    gutter_strip: bool,
    hairline: Pixels,
    sunken: Hsla,
) -> gpui::Div {
    let gutter = div().flex_none().self_stretch();
    let reach = if nested { hairline * 2.0 } else { hairline };
    let gutter = if gutter_strip {
        gutter
            .mt(-reach)
            .mb(-reach)
            .when(nested, |gutter| gutter.ml(-hairline))
    } else {
        gutter
    };
    gutter
        .flex()
        .items_center()
        .gap_2()
        .when(gutter_strip, |gutter| gutter.pl_2().bg(sunken))
        .debug_selector(move || format!("diff-gutter-{at}"))
}

pub(super) fn note(id: &ElementId, at: String, color: Hsla, cx: &App) -> AnyElement {
    let said = i18n::text(cx, "git.diff.no_newline", &[]);
    div()
        .flex_1()
        .min_w_0()
        .id((id.clone(), format!("note-{at}")))
        .debug_selector(move || format!("diff-note-{at}"))
        .role(Role::Label)
        .aria_label(said.clone())
        .text_color(color)
        .child(Ellipsis::new(said))
        .into_any_element()
}

pub(super) fn pair_background(
    ix: usize,
    split_ratio: f32,
    divider_width: Pixels,
    hairline: Pixels,
    left_wash: Option<Hsla>,
    right_wash: Option<Hsla>,
) -> AnyElement {
    let left_selector = format!("diff-wash-left-{ix}");
    let right_selector = format!("diff-wash-right-{ix}");
    div()
        .absolute()
        .inset_0()
        .top(-hairline)
        .bottom(-hairline)
        .flex()
        .child(
            div()
                .debug_selector(move || left_selector)
                .flex_grow(split_ratio)
                .flex_shrink_1()
                .flex_basis(relative(0.))
                .when_some(left_wash, |side, wash| side.bg(wash)),
        )
        .child(div().flex_none().w(divider_width))
        .child(
            div()
                .debug_selector(move || right_selector)
                .flex_grow(1.0 - split_ratio)
                .flex_shrink_1()
                .flex_basis(relative(0.))
                .when_some(right_wash, |side, wash| side.bg(wash)),
        )
        .into_any_element()
}

pub(super) fn divider_canvas(split_bounds: Entity<SplitBounds>) -> AnyElement {
    canvas(
        move |bounds, window, cx| {
            if split::moves_divider(split_bounds.read(cx).row, bounds) {
                split_bounds.update(cx, |split, cx| {
                    split.row = bounds;
                    cx.notify();
                });
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
    .into_any_element()
}
