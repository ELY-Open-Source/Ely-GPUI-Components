use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Context, DispatchPhase, ElementId, Entity, FocusHandle,
    InteractiveElement, IntoElement, KeyBinding, KeyDownEvent, MouseExitEvent, MouseMoveEvent,
    NoAction, ParentElement, Pixels, Rems, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Subscription, Window, canvas, div, prelude::FluentBuilder,
};
use smallvec::SmallVec;

use crate::{
    primitives::{FocusRing, in_overlay, raise},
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

/// The shown panel's key context.
const CONTEXT: &str = "EdgePanel";

/// Escape inside the panel goes to its controls, then to it, not to the page's bindings.
pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", NoAction, Some(CONTEXT))]);
}

struct Peek {
    open: bool,
    panel: FocusHandle,
    strip: FocusHandle,
    restore: Option<FocusHandle>,
    seen: Rc<Cell<Option<Bounds<Pixels>>>>,
    _escape: Subscription,
    _blur: Subscription,
}

impl Peek {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let panel = cx.focus_handle();
        let me = cx.weak_entity();
        let home = window.window_handle();
        let escape = cx.intercept_keystrokes(move |event, window, cx| {
            if event.keystroke.key != "escape" || window.window_handle() != home {
                return;
            }
            let Some(me) = me.upgrade() else { return };
            let peek = me.read(cx);
            // Only while focus is where hovering found it, outside an overlay.
            if peek.open
                && !peek.panel.contains_focused(window, cx)
                && window.focused(cx) == peek.restore
                && !in_overlay(window, cx)
            {
                hide(&me, window, cx);
                cx.stop_propagation();
            }
        });
        let blur = cx.on_focus_out(&panel, window, |peek, _, window, cx| {
            if peek.open && !peek.strip.is_focused(window) {
                peek.close(cx);
                // A focus change draws no new frame.
                window.defer(cx, |window, _| window.refresh());
            }
        });
        Self {
            open: false,
            panel,
            strip: cx.focus_handle().tab_stop(true),
            restore: None,
            seen: Rc::default(),
            _escape: escape,
            _blur: blur,
        }
    }

    fn close(&mut self, cx: &mut Context<Self>) -> Option<FocusHandle> {
        log::info!("layout: edge panel hidden");
        self.open = false;
        self.seen.set(None);
        cx.notify();
        self.restore.take()
    }
}

/// A panel hidden at a window edge: hovering or pressing its strip shows it over the page.
///
/// Hovering shows it and leaves focus where it is; it goes when the pointer moves off it.
/// A click, Enter or Space moves focus in; it then stays until focus leaves it, layers
/// raised inside it counting as inside. Escape goes first to the control holding focus in it,
/// then hides it; after a hover it hides it while focus is still where the hover found it,
/// unless that is in another overlay, which gets Escape first. The panel shows beside its strip.
/// The pointer leaving the window always hides it, and focus inside returns where it was.
///
/// The window exit needs `MouseExitEvent`: on Windows that comes from the patched
/// `gpui-pre-windows` in this repository's `vendor/`, which a downstream build must patch in.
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
        let state = window.use_keyed_state(self.id.clone(), cx, Peek::new);
        let (open, panel_focus, strip_focus, seen) = {
            let peek = state.read(cx);
            (
                peek.open,
                peek.panel.clone(),
                peek.strip.clone(),
                peek.seen.clone(),
            )
        };
        let theme = cx.theme();
        let colors = &theme.colors;
        let width = self.width.unwrap_or(theme.sidebar_width(false));
        let (pointer, clicker, opener, closer, watcher) = (
            state.clone(),
            state.clone(),
            state.clone(),
            state.clone(),
            state,
        );
        let id = self.id.clone();
        let watch = canvas(
            |bounds, _, _| bounds,
            move |_, strip, window, _| {
                let (moved, exited) = (watcher.clone(), watcher);
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase != DispatchPhase::Bubble {
                        return;
                    }
                    let peek = moved.read(cx);
                    if !peek.open || peek.panel.contains_focused(window, cx) {
                        return;
                    }
                    let over = peek.seen.get().is_some_and(|b| b.contains(&event.position));
                    if !over && !strip.contains(&event.position) {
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
            .on_mouse_move(move |_: &MouseMoveEvent, window, cx| show(&pointer, false, window, cx))
            .on_click(move |_, window, cx| show(&clicker, true, window, cx))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    show(&opener, true, window, cx);
                    cx.stop_propagation();
                }
            });
        let panel = open.then(|| {
            let mark = canvas(move |bounds, _, _| seen.set(Some(bounds)), |_, _, _, _| {})
                .absolute()
                .inset_0();
            let panel = div()
                .id((id.clone(), "panel"))
                .debug_selector(|| "edge-panel".into())
                .track_focus(&panel_focus)
                .key_context(CONTEXT)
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
                // Beside the strip, which stays pressable.
                .map(|panel| match self.side {
                    Edge::Left => panel.left_3().border_r_1(),
                    Edge::Right => panel.right_3().border_l_1(),
                })
                .occlude()
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" {
                        hide(&closer, window, cx);
                        cx.stop_propagation();
                    }
                })
                .child(mark)
                .children(self.body);
            raise((id.clone(), "raised"), panel)
        });
        div()
            .relative()
            .flex_none()
            .h_full()
            .child(watch)
            .child(strip)
            .children(panel)
    }
}

fn show(state: &Entity<Peek>, focus: bool, window: &mut Window, cx: &mut App) {
    let focused = window.focused(cx);
    let panel = state.read(cx).panel.clone();
    let inside = panel.contains_focused(window, cx);
    state.update(cx, |peek, cx| {
        if !peek.open {
            log::info!("layout: edge panel shown");
            peek.open = true;
            cx.notify();
        }
        if !inside && (focus || peek.restore.is_none()) {
            peek.restore = focused;
        }
    });
    if focus && !inside {
        window.focus(&panel, cx);
    }
}

fn hide(state: &Entity<Peek>, window: &mut Window, cx: &mut App) {
    let Some(restore) = state.update(cx, |peek, cx| peek.open.then(|| peek.close(cx))) else {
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
