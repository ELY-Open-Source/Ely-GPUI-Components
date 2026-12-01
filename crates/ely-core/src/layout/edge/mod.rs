use gpui::{
    AnyElement, App, DispatchPhase, ElementId, Entity, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, MouseExitEvent, MouseMoveEvent, ParentElement, Rems, RenderOnce,
    Role, SharedString, StatefulInteractiveElement, Styled, Window, canvas, div,
    prelude::FluentBuilder,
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
    panel: FocusHandle,
    restore: Option<FocusHandle>,
}

/// A panel hidden at a window edge: hovering or pressing its strip shows it over the page.
///
/// The panel takes focus while shown; it goes when the pointer moves off it or leaves the
/// window, or on Escape, and focus returns where it was.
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
            panel: cx.focus_handle(),
            restore: None,
        });
        let strip_focus = window
            .use_keyed_state((self.id.clone(), "strip"), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        let (open, panel_focus) = {
            let peek = state.read(cx);
            (peek.open, peek.panel.clone())
        };
        let theme = cx.theme();
        let colors = &theme.colors;
        let width = self.width.unwrap_or(theme.sidebar_width(false));
        let (pointer, clicker, opener, keys) =
            (state.clone(), state.clone(), state.clone(), state.clone());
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
            .on_mouse_move(move |_: &MouseMoveEvent, window, cx| show(&pointer, window, cx))
            .on_click(move |_, window, cx| show(&clicker, window, cx))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    show(&opener, window, cx);
                    cx.stop_propagation();
                }
            });
        let panel = open.then(|| {
            let (leave, escape) = (keys.clone(), keys);
            let watch = canvas(
                |bounds, _, _| bounds,
                move |_, bounds, window, _| {
                    let (moved, exited) = (leave.clone(), leave);
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                        if phase == DispatchPhase::Bubble && !bounds.contains(&event.position) {
                            hide(&moved, window, cx);
                        }
                    });
                    window.on_mouse_event(move |_: &MouseExitEvent, phase, window, cx| {
                        if phase == DispatchPhase::Bubble {
                            hide(&exited, window, cx);
                        }
                    });
                },
            )
            .absolute()
            .inset_0();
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
                .occlude()
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" {
                        hide(&escape, window, cx);
                        cx.stop_propagation();
                    }
                })
                .child(watch)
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

fn show(state: &Entity<Peek>, window: &mut Window, cx: &mut App) {
    let restore = window.focused(cx);
    state.update(cx, |peek, cx| {
        if !peek.open {
            log::info!("layout: edge panel shown");
            peek.open = true;
            peek.restore = restore;
            cx.notify();
        }
    });
    let panel = state.read(cx).panel.clone();
    if !panel.contains_focused(window, cx) {
        window.focus(&panel, cx);
    }
}

fn hide(state: &Entity<Peek>, window: &mut Window, cx: &mut App) {
    let Some(restore) = state.update(cx, |peek, cx| {
        peek.open.then(|| {
            log::info!("layout: edge panel hidden");
            peek.open = false;
            cx.notify();
            peek.restore.take()
        })
    }) else {
        return;
    };
    let panel = state.read(cx).panel.clone();
    if panel.contains_focused(window, cx) {
        match restore {
            Some(restore) => window.focus(&restore, cx),
            None => window.blur(cx),
        }
    }
}

#[cfg(all(test, feature = "test-support"))]
mod tests;
