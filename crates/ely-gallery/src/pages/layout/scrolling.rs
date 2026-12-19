use ely_gpui_component::{
    layout::{ScrollArea, ScrollShadow, ScrollToTop, Scrollbar, ScrollbarVisibility, StickyHeader},
    theme::{ActiveTheme, Radius, TextSize},
};
use gpui::{
    App, Axis, FontWeight, InteractiveElement, IntoElement, ParentElement, ScrollHandle,
    SharedString, StatefulInteractiveElement, Styled, UniformListScrollHandle, Window, div, px,
    uniform_list,
};

use crate::{probe::probe, ui::section};

fn lines(count: usize, cx: &App) -> impl Iterator<Item = gpui::Div> + '_ {
    let theme = cx.theme();
    (1..=count).map(move |ix| {
        div()
            .px_3()
            .py_2()
            .border_b_1()
            .border_color(theme.colors.border)
            .text_size(theme.text_size(TextSize::Sm))
            .child(SharedString::from(format!(
                "Line {ix:02} · quiet content that scrolls"
            )))
    })
}

fn well(cx: &App) -> gpui::Div {
    let theme = cx.theme();
    div()
        .relative()
        .w(px(320.0))
        .h(px(200.0))
        .rounded(theme.radius(Radius::Lg))
        .border_1()
        .border_color(theme.colors.border)
        .overflow_hidden()
}

pub fn scroll_area(cx: &App) -> impl IntoElement + use<> {
    section(
        "ScrollArea",
        "Overlay scrollbars appear while scrolling or hovered.",
        cx,
    )
    .child(probe(
        "scroll-area",
        well(cx).child(
            ScrollArea::new("scroll-area")
                .size_full()
                .children(lines(24, cx)),
        ),
    ))
}

fn handle(window: &mut Window, cx: &mut App, key: &'static str) -> ScrollHandle {
    window
        .use_keyed_state(key, cx, |_, _| ScrollHandle::new())
        .read(cx)
        .clone()
}

fn uniform_handle(window: &mut Window, cx: &mut App, key: &'static str) -> UniformListScrollHandle {
    window
        .use_keyed_state(key, cx, |_, _| UniformListScrollHandle::new())
        .read(cx)
        .clone()
}

pub fn scrollbar(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let scroll = handle(window, cx, "bar-handle");
    section(
        "Scrollbar",
        "Any ScrollHandle can wear one. Drag the thumb.",
        cx,
    )
    .child(probe(
        "scrollbar",
        well(cx)
            .child(
                div()
                    .id("bar-body")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .children(lines(30, cx)),
            )
            .child(Scrollbar::new("bar", &scroll, Axis::Vertical)),
    ))
}

fn shape_panel(
    key: &'static str,
    label: &'static str,
    rounded: bool,
    inset: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let scroll = handle(window, cx, key);
    let theme = cx.theme();
    div()
        .flex()
        .flex_col()
        .gap_2()
        .w(px(400.))
        .child(
            div()
                .text_size(theme.text_size(TextSize::Sm))
                .text_color(theme.colors.fg_muted)
                .child(label),
        )
        .child(
            div()
                .relative()
                .w_full()
                .h(px(130.))
                .rounded(theme.radius(Radius::Lg))
                .border_1()
                .border_color(theme.colors.border)
                .overflow_hidden()
                .child(
                    div()
                        .id(key)
                        .size_full()
                        .overflow_scroll()
                        .track_scroll(&scroll)
                        .child(
                            div()
                                .w(px(620.))
                                .h(px(320.))
                                .p_3()
                                .text_size(theme.text_size(TextSize::Sm))
                                .text_color(theme.colors.fg_muted)
                                .child("Scroll both axes to compare thumb ends and track inset."),
                        ),
                )
                .child(
                    Scrollbar::new(format!("{key}-x"), &scroll, Axis::Horizontal)
                        .rounded(rounded)
                        .inset(inset)
                        .visibility(ScrollbarVisibility::Always),
                )
                .child(
                    Scrollbar::new(format!("{key}-y"), &scroll, Axis::Vertical)
                        .rounded(rounded)
                        .inset(inset)
                        .visibility(ScrollbarVisibility::Always),
                ),
        )
}

pub fn scrollbar_shape(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    section(
        "Scrollbar / Shape",
        "`rounded` and `inset` set the thumb's ends and track width; both default on, and inset off sets a thin track flush with the outer edge.",
        cx,
    )
    .child(
        div().w(px(840.)).flex().flex_col().gap_4().child(
            div().flex().items_stretch().gap_4()
                .child(shape_panel("shape-rounded-inset", "Rounded, inset (default)", true, true, window, cx))
                .child(shape_panel("shape-square-inset", "Square, inset", false, true, window, cx)),
        ).child(
            div().flex().items_stretch().gap_4()
                .child(shape_panel("shape-rounded-flush", "Rounded, flush", true, false, window, cx))
                .child(shape_panel("shape-square-flush", "Square, flush", false, false, window, cx)),
        ),
    )
}

pub fn uniform_list_scrollbar(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let scroll = uniform_handle(window, cx, "uniform-bar-handle");
    let theme = cx.theme();
    let text = theme.text_size(TextSize::Sm);
    let border = theme.colors.border;
    section(
        "Scrollbar (UniformList)",
        "A uniform_list tracks its base ScrollHandle, so one Scrollbar follows and drags it.",
        cx,
    )
    .child(probe(
        "uniform-scrollbar",
        well(cx)
            .child(
                uniform_list("uniform-bar-rows", 200, move |range, _, _| {
                    range
                        .map(|ix| {
                            div()
                                .w_full()
                                .px_3()
                                .py_2()
                                .border_b_1()
                                .border_color(border)
                                .text_size(text)
                                .child(format!("Row {:02} · uniform_list", ix + 1))
                        })
                        .collect::<Vec<_>>()
                })
                .track_scroll(&scroll)
                .size_full(),
            )
            .child(Scrollbar::new("uniform-bar", &scroll, Axis::Vertical)),
    ))
}

pub fn scroll_shadow(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let scroll = handle(window, cx, "shadow-handle");
    section(
        "ScrollShadow",
        "A soft edge wherever more content waits.",
        cx,
    )
    .child(
        well(cx)
            .child(
                div()
                    .id("shadow-body")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .children(lines(30, cx)),
            )
            .child(ScrollShadow::new(&scroll)),
    )
}

pub fn scroll_to_top(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let scroll = handle(window, cx, "top-handle");
    section(
        "ScrollToTop",
        "Past half a screen, a button eases back up.",
        cx,
    )
    .child(
        well(cx)
            .child(
                div()
                    .id("top-body")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .children(lines(40, cx)),
            )
            .child(ScrollToTop::new("to-top", &scroll)),
    )
}

pub fn sticky_header(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let scroll = handle(window, cx, "sticky-handle");
    let groups = ["Today", "Yesterday", "Earlier"];
    section(
        "StickyHeader",
        "Each group's header pins until the next pushes it off.",
        cx,
    )
    .child(probe(
        "sticky",
        well(cx)
            .child(
                div()
                    .id("sticky-body")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .children(groups.iter().enumerate().map(|(ix, group)| {
                        let title = SharedString::from(*group);
                        StickyHeader::new(("sticky", ix), &scroll, move |_, cx| {
                            let theme = cx.theme();
                            div()
                                .px_3()
                                .py_1p5()
                                .bg(theme.colors.sunken)
                                .border_b_1()
                                .border_color(theme.colors.border)
                                .text_size(theme.text_size(TextSize::Xs))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.colors.fg_muted)
                                .child(title.clone())
                                .into_any_element()
                        })
                        .children(lines(8, cx))
                    })),
            )
            .child(Scrollbar::new("sticky-bar", &scroll, Axis::Vertical)),
    ))
}
