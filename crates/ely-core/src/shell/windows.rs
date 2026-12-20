use gpui::{
    AnyView, AnyWindowHandle, App, AppContext, Bounds, Context, Entity, FocusHandle, Global,
    InteractiveElement, IntoElement, ParentElement, Pixels, Point, Render, SharedString, Size,
    Styled, Task, TitlebarOptions, Window, WindowBounds, WindowHandle, WindowKind, WindowOptions,
    div, point, prelude::*,
};

use super::drag_region;
use crate::{
    buttons::IconButton,
    primitives::{FocusScope, IconName},
    theme::{ActiveTheme, ControlSize, TextSize},
};

fn titlebar(title: SharedString, cx: &App) -> TitlebarOptions {
    TitlebarOptions {
        title: Some(title),
        appears_transparent: true,
        // AppKit answers on the main thread; tests run off it.
        traffic_light_position: (!cx.is_test()).then(|| cx.theme().traffic_light_origin()),
    }
}

/// A window whose content is one component. Escape closes it.
///
/// ```
/// use ely_core::shell::{AboutDialog, open_hosted};
/// use gpui::{App, TaskExt as _, px, size};
///
/// fn about(cx: &mut App) {
///     let about = AboutDialog::new("Ely", "0.1.1");
///     open_hosted("About", size(px(420.0), px(360.0)), px(16.0), about, cx).detach_and_log_err(cx);
/// }
/// ```
pub struct Hosted<T> {
    /// The component it shows.
    pub content: T,
    focus: FocusHandle,
}

impl<T> Hosted<T> {
    pub(crate) fn new(content: T, focus: FocusHandle) -> Self {
        Self { content, focus }
    }
}

impl<T: IntoElement + Clone + 'static> Render for Hosted<T> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bar = drag_region("hosted-bar", window, cx);
        let theme = cx.theme();
        div()
            .id("hosted")
            .size_full()
            .on_key_down(|event, window, _| {
                if event.keystroke.key == "escape" {
                    window.remove_window();
                }
            })
            .child(
                FocusScope::new(&self.focus)
                    .root()
                    .size_full()
                    .flex()
                    .flex_col()
                    .bg(theme.colors.bg)
                    .text_color(theme.colors.fg)
                    .font_family(theme.font_family.clone())
                    .child(bar.flex_none().h(theme.titlebar_height()))
                    .child(self.content.clone()),
            )
    }
}

/// `rem` if it is a usable rem size, else the theme's base rem, logging an error; with `size` scaled by it from the base rem.
pub(super) fn at_rem(rem: Pixels, size: Size<Pixels>, cx: &App) -> (Pixels, Size<Pixels>) {
    let base = cx.theme().base_rem();
    let rem = if f32::from(rem).is_finite() && f32::from(rem) > 0.0 {
        rem
    } else {
        crate::error!(
            "hosted window: rem {:?} is not a positive size; the base rem stays",
            rem
        );
        base
    };
    let scale = rem / base;
    (rem, size.map(|side| side * scale))
}

/// Opens `content` alone in a fixed-size window at `rem`, centered, once the task runs.
///
/// The first frame already draws at `rem`. `size` is the window's size at the base rem; it grows or shrinks with `rem / base_rem`, held to the display.
/// A `rem` that is not a positive size logs an error and the base rem stays.
pub fn open_hosted<T: IntoElement + Clone + 'static>(
    title: impl Into<SharedString>,
    size: Size<Pixels>,
    rem: Pixels,
    content: T,
    cx: &mut App,
) -> Task<anyhow::Result<WindowHandle<Hosted<T>>>> {
    let title = title.into();
    let (rem, size) = at_rem(rem, size, cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size, cx))),
        titlebar: Some(titlebar(title.clone(), cx)),
        is_resizable: false,
        is_minimizable: false,
        ..Default::default()
    };
    let opening = cx.open_window(options, move |window, cx| {
        window.set_rem_size(rem);
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        cx.new(|_| Hosted::new(content, focus))
    });
    cx.spawn(async move |_| {
        let handle = opening.await?;
        crate::info!("window: opened");
        Ok(handle)
    })
}

/// Windows opened through it, oldest first, with where each opened.
#[derive(Default)]
pub struct WindowManager {
    windows: Vec<(AnyWindowHandle, SharedString, Point<Pixels>)>,
    opening: Vec<(usize, Point<Pixels>)>,
    next: usize,
}

impl Global for WindowManager {}

impl WindowManager {
    /// Opens a window one title bar below and right of the newest, once the task runs.
    pub fn open<V: Render + 'static>(
        title: impl Into<SharedString>,
        size: Size<Pixels>,
        cx: &mut App,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
    ) -> Task<anyhow::Result<WindowHandle<V>>> {
        let title = title.into();
        Self::windows(cx);
        let theme = cx.theme();
        let step = theme.titlebar_height().to_pixels(theme.base_rem());
        let manager = cx.default_global::<WindowManager>();
        let newest = (manager.opening.last().map(|(_, at)| *at))
            .or_else(|| manager.windows.last().map(|(_, _, at)| *at));
        let bounds = match newest {
            Some(at) => Bounds::new(at + point(step, step), size),
            None => Bounds::centered(None, size, cx),
        };
        let manager = cx.default_global::<WindowManager>();
        let id = manager.next;
        manager.next += 1;
        manager.opening.push((id, bounds.origin));
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(titlebar(title.clone(), cx)),
            ..Default::default()
        };
        let opening = cx.open_window(options, build);
        cx.spawn(async move |cx| {
            let opened = opening.await;
            cx.update(|cx| {
                let manager = cx.default_global::<WindowManager>();
                manager.opening.retain(|(pending, _)| *pending != id);
                if let Ok(handle) = &opened {
                    let entry = ((*handle).into(), title.clone(), bounds.origin);
                    manager.windows.push(entry);
                }
            });
            let handle = opened?;
            crate::info!("window manager: opened a window");
            Ok(handle)
        })
    }

    /// Managed windows still open, oldest first.
    pub fn windows(cx: &mut App) -> Vec<(AnyWindowHandle, SharedString)> {
        let open = cx.windows();
        let manager = cx.default_global::<WindowManager>();
        manager.windows.retain(|(handle, ..)| open.contains(handle));
        manager
            .windows
            .iter()
            .map(|(handle, title, _)| (*handle, title.clone()))
            .collect()
    }

    /// Brings `handle`'s window to the front.
    pub fn focus(handle: AnyWindowHandle, cx: &mut App) -> anyhow::Result<()> {
        crate::info!("window manager: focus {:?}", handle.window_id());
        handle.update(cx, |_, window, _| window.activate_window())
    }
}

/// Screen corner for a mini window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    /// The top-left corner.
    TopLeft,
    /// The top-right corner.
    TopRight,
    /// The bottom-left corner.
    BottomLeft,
    /// The bottom-right corner.
    BottomRight,
}

crate::logged_enum!(Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight
});

/// A small window above all others, around a host view.
///
/// ```
/// use ely_core::shell::{Corner, MiniWindow};
/// use gpui::{AnyView, App, TaskExt as _, px, size};
///
/// fn timer(view: AnyView, cx: &mut App) {
///     MiniWindow::open("Timer", size(px(240.0), px(120.0)), Some(Corner::BottomRight), view, cx)
///         .detach_and_log_err(cx);
/// }
/// ```
pub struct MiniWindow {
    title: SharedString,
    view: AnyView,
    back: Option<AnyWindowHandle>,
}

impl MiniWindow {
    /// Pinned to a display corner or centered, once the task runs; expanding returns to the opener.
    pub fn open(
        title: impl Into<SharedString>,
        size: Size<Pixels>,
        corner: Option<Corner>,
        view: AnyView,
        cx: &mut App,
    ) -> Task<anyhow::Result<WindowHandle<MiniWindow>>> {
        let title = title.into();
        let back = cx.active_window();
        let Some(display) = cx.primary_display() else {
            return Task::ready(Err(anyhow::anyhow!("a mini window needs a display")));
        };
        let area = display.bounds();
        let margin = cx.theme().window_margin();
        let (left, top) = (area.left() + margin, area.top() + margin * 2.0);
        let (right, bottom) = (
            area.right() - margin - size.width,
            area.bottom() - margin - size.height,
        );
        let bounds = match corner {
            Some(Corner::TopLeft) => Bounds::new(point(left, top), size),
            Some(Corner::TopRight) => Bounds::new(point(right, top), size),
            Some(Corner::BottomLeft) => Bounds::new(point(left, bottom), size),
            Some(Corner::BottomRight) => Bounds::new(point(right, bottom), size),
            None => Bounds::centered(None, size, cx),
        };
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            kind: WindowKind::PopUp,
            is_resizable: false,
            is_minimizable: false,
            ..Default::default()
        };
        let opening = cx.open_window(options, {
            let title = title.clone();
            move |_, cx| cx.new(|_| MiniWindow { title, view, back })
        });
        cx.spawn(async move |_| {
            let handle = opening.await?;
            crate::info!("mini window: opened at {:?}", corner);
            Ok(handle)
        })
    }
}

impl Render for MiniWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let drag = drag_region("mini-bar", window, cx);
        let theme = cx.theme();
        let back = self.back;
        div()
            .id("mini-window")
            .group("mini-window")
            .relative()
            .size_full()
            .bg(theme.colors.bg)
            .text_color(theme.colors.fg)
            .font_family(theme.font_family.clone())
            .child(self.view.clone())
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .flex()
                    .items_center()
                    .gap_1()
                    .h(theme.control_height(ControlSize::Lg))
                    .px_2()
                    .bg(theme.colors.overlay.opacity(0.92))
                    .border_b_1()
                    .border_color(theme.colors.border)
                    .text_size(theme.text_size(TextSize::Xs))
                    .text_color(theme.colors.fg_muted)
                    .invisible()
                    .group_hover("mini-window", |style| style.visible())
                    // Only the title drags: Windows takes the region as caption.
                    .child(
                        drag.flex_1()
                            .h_full()
                            .flex()
                            .items_center()
                            .child(self.title.clone()),
                    )
                    .when_some(back, |bar, back| {
                        bar.child(
                            IconButton::new("mini-expand", IconName::Maximize2)
                                .tooltip(crate::i18n::text(cx, "mini.back", &[]))
                                .size(ControlSize::Sm)
                                .on_click(move |_, window, cx| {
                                    window.remove_window();
                                    let returned =
                                        back.update(cx, |_, window, _| window.activate_window());
                                    if returned.is_err() {
                                        crate::warn!("mini window: no window to return to");
                                    }
                                }),
                        )
                    })
                    .child(
                        IconButton::new("mini-close", IconName::X)
                            .tooltip(crate::i18n::text(cx, "dialog.close", &[]))
                            .size(ControlSize::Sm)
                            .on_click(|_, window, _| window.remove_window()),
                    ),
            )
    }
}
