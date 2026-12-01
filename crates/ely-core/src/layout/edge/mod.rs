use gpui::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Rems, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled,
    Window, div, prelude::FluentBuilder,
};
use smallvec::SmallVec;

use crate::{
    primitives::{FocusRing, raise},
    theme::{ActiveTheme, Elevation},
};

/// The window edge an [`EdgePanel`] waits at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    /// The left edge.
    Left,
    /// The right edge.
    Right,
}

struct Peek {
    open: bool,
    strip: FocusHandle,
    panel: FocusHandle,
}

/// A panel hidden at a window edge: hovering or pressing its strip shows it over the page.
///
/// The panel goes when the pointer leaves it or the window, or on Escape.
///
/// ```
/// use ely_core::layout::{Edge, EdgePanel};
/// use gpui::ParentElement;
///
/// let tools = EdgePanel::new("tools", Edge::Right, "Tools").child("Format");
/// ```
#[derive(IntoElement)]
pub struct EdgePanel {
    id: ElementId,
    side: Edge,
    name: SharedString,
    width: Option<Rems>,
    body: SmallVec<[AnyElement; 2]>,
}

impl EdgePanel {
    /// A panel under `id` at `side`; `name` names its strip and panel.
    pub fn new(id: impl Into<ElementId>, side: Edge, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            side,
            name: name.into(),
            width: None,
            body: SmallVec::new(),
        }
    }

    /// The shown panel's width; the theme's sidebar width without it.
    pub fn width(mut self, width: Rems) -> Self {
        self.width = Some(width);
        self
    }
}

impl ParentElement for EdgePanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

impl RenderOnce for EdgePanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| Peek {
            open: false,
            strip: cx.focus_handle().tab_stop(true),
            panel: cx.focus_handle(),
        });
        let (open, strip_focus, panel_focus) = {
            let peek = state.read(cx);
            (peek.open, peek.strip.clone(), peek.panel.clone())
        };
        let theme = cx.theme();
        let colors = &theme.colors;
        let width = self.width.unwrap_or(theme.sidebar_width(false));
        let (hover, opener, keys) = (state.clone(), state.clone(), state.clone());
        let id = self.id.clone();
        let strip = div()
            .id((id.clone(), "strip"))
            .debug_selector(|| "edge-strip".into())
            .track_focus(&strip_focus)
            .role(Role::Button)
            .aria_label(self.name.clone())
            .aria_expanded(open)
            .tab_index(0)
            .focus_ring(cx)
            .flex_none()
            .w_3()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .child(div().w_0p5().h_12().rounded_full().bg(colors.border))
            .on_hover(move |hovered, _, cx| {
                if *hovered {
                    set(&hover, true, cx);
                }
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    set(&opener, true, cx);
                    let panel = opener.read(cx).panel.clone();
                    window.focus(&panel, cx);
                    cx.stop_propagation();
                }
            });
        let panel = open.then(|| {
            let (leave, escape) = (keys.clone(), keys);
            let panel = div()
                .id((id.clone(), "panel"))
                .debug_selector(|| "edge-panel".into())
                .track_focus(&panel_focus)
                .role(Role::Group)
                .aria_label(self.name.clone())
                .absolute()
                .top_0()
                .h_full()
                .w(width)
                .flex()
                .flex_col()
                .overflow_hidden()
                .bg(colors.surface)
                .border_color(colors.border)
                .shadow(theme.elevation(Elevation::Floating))
                .map(|panel| match self.side {
                    Edge::Left => panel.left_0().border_r_1(),
                    Edge::Right => panel.right_0().border_l_1(),
                })
                .on_hover(move |hovered, _, cx| {
                    if !*hovered {
                        set(&leave, false, cx);
                    }
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" {
                        set(&escape, false, cx);
                        let strip = escape.read(cx).strip.clone();
                        window.focus(&strip, cx);
                        cx.stop_propagation();
                    }
                })
                .children(self.body);
            raise((id.clone(), "raised"), panel)
        });
        div()
            .relative()
            .flex_none()
            .h_full()
            .child(strip)
            .children(panel)
    }
}

fn set(state: &gpui::Entity<Peek>, open: bool, cx: &mut App) {
    state.update(cx, |peek, cx| {
        if peek.open != open {
            log::info!(
                "layout: edge panel {}",
                if open { "shown" } else { "hidden" }
            );
            peek.open = open;
            cx.notify();
        }
    });
}

#[cfg(all(test, feature = "test-support"))]
mod tests;
