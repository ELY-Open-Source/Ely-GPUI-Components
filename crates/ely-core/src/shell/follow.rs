use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

use gpui::{
    AnyElement, App, Bounds, Context, ElementId, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Pixels, ScrollHandle, SharedString, Stateful, StatefulInteractiveElement,
    Styled, Subscription, Window, canvas, div,
};

/// The focused tool's key, the strip's width, its place and width.
type Placed = Option<(SharedString, Pixels, Pixels, Pixels)>;

/// A toolbar strip that scrolls sideways and keeps the focused tool whole.
///
/// The view that owns the toolbar keeps one, wraps each tool with
/// [`ToolbarScroll::keep`] and the bar with [`ToolbarScroll::strip`].
///
/// ```ignore
/// let tool = self.follow.keep("bold", bold.into_any_element(), window, cx);
/// self.follow.strip("format-bar", Toolbar::new().child(tool))
/// ```
pub struct ToolbarScroll {
    scroll: ScrollHandle,
    kept: HashMap<SharedString, (FocusHandle, Subscription)>,
    seen: Rc<RefCell<HashMap<SharedString, Bounds<Pixels>>>>,
    placed: Rc<Cell<Placed>>,
}

impl Default for ToolbarScroll {
    fn default() -> Self {
        Self::new()
    }
}

impl ToolbarScroll {
    /// No tools kept yet.
    pub fn new() -> Self {
        Self {
            scroll: ScrollHandle::new(),
            kept: HashMap::new(),
            seen: Rc::default(),
            placed: Rc::default(),
        }
    }

    /// Wraps `tool`, keyed by `key`, so focus onto it scrolls it into view.
    pub fn keep<V: 'static>(
        &mut self,
        key: impl Into<SharedString>,
        tool: AnyElement,
        window: &mut Window,
        cx: &mut Context<V>,
    ) -> AnyElement {
        let key = key.into();
        if !self.kept.contains_key(&key) {
            let handle = cx.focus_handle();
            let placed = Rc::clone(&self.placed);
            // New focus places afresh.
            let watch = cx.on_focus_in(&handle, window, move |_, _, cx| {
                placed.set(None);
                cx.notify();
            });
            self.kept.insert(key.clone(), (handle, watch));
        }
        let handle = self.kept[&key].0.clone();
        let (seen, placed, scroll, watched) = (
            Rc::clone(&self.seen),
            Rc::clone(&self.placed),
            self.scroll.clone(),
            handle.clone(),
        );
        let named = key.clone();
        let paint = move |bounds, _, window: &mut Window, cx: &mut App| {
            if watched.contains_focused(window, cx) {
                follow((named.clone(), bounds), &scroll, &placed, window);
            }
        };
        div()
            .track_focus(&handle)
            .relative()
            .child(tool)
            .child(
                canvas(
                    move |bounds, _, _| seen.borrow_mut().insert(key, bounds),
                    paint,
                )
                .absolute()
                .size_full(),
            )
            .into_any_element()
    }

    /// The scrolling strip around `bar`.
    pub fn strip(&self, id: impl Into<ElementId>, bar: impl IntoElement) -> Stateful<gpui::Div> {
        // Flex keeps the bar its width, so it scrolls.
        div()
            .id(id)
            .flex()
            .track_scroll(&self.scroll)
            .overflow_x_scroll()
            .child(bar)
    }

    /// The focused tool's key, its bounds and the strip's, at the last paint.
    pub fn focused(
        &self,
        window: &Window,
        cx: &App,
    ) -> Option<(SharedString, Bounds<Pixels>, Bounds<Pixels>)> {
        let (key, _) = self
            .kept
            .iter()
            .find(|(_, (handle, _))| handle.contains_focused(window, cx))?;
        let tool = *self.seen.borrow().get(key)?;
        Some((key.clone(), tool, self.scroll.bounds()))
    }
}

/// Shows the focused tool whole when the strip moves (UX-03).
fn follow(
    (key, tool): (SharedString, Bounds<Pixels>),
    scroll: &ScrollHandle,
    placed: &Cell<Placed>,
    window: &mut Window,
) {
    let (view, mut offset) = (scroll.bounds(), scroll.offset());
    // A wheel scroll moves neither; it stays the user's.
    let now = Some((
        key,
        view.size.width,
        tool.left() - view.left() - offset.x,
        tool.size.width,
    ));
    let unchanged = {
        let was = placed.take();
        let same = was == now;
        placed.set(now);
        same
    };
    if unchanged {
        return;
    }
    if tool.left() < view.left() {
        offset.x += view.left() - tool.left();
    } else if tool.right() > view.right() {
        offset.x -= tool.right() - view.right();
    } else {
        return;
    }
    offset.x = offset.x.clamp(-scroll.max_offset().x, Pixels::ZERO);
    scroll.set_offset(offset);
    window.request_animation_frame();
}
