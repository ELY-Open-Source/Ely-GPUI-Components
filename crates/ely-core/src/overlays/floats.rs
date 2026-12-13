use std::rc::Rc;

use gpui::{
    Anchor, AnimationExt, AnyElement, App, Bounds, ElementId, Entity, FontWeight,
    InteractiveElement, IntoElement, ParentElement, Pixels, Point, RenderOnce, SharedString, Size,
    Styled, Window, anchored, canvas, div, point, prelude::*,
};
use smallvec::SmallVec;

use crate::{
    buttons::{ButtonVariant, IconButton},
    forms::{Run, TextInput, surface},
    layout::Collapsible,
    motion,
    primitives::{IconName, raise},
    theme::{ActiveTheme, ControlSize, TextSize},
};

/// Tools that float over a text field's selection while it has one and holds focus. Its buttons leave focus in the field.
///
/// ```
/// use ely_core::{buttons::IconButton, forms::TextInput, overlays::FloatingToolbar, primitives::IconName};
/// use gpui::{App, AppContext, ParentElement, Window};
///
/// fn tools(window: &mut Window, cx: &mut App) -> FloatingToolbar {
///     let field = cx.new(|cx| TextInput::new(window, cx));
///     FloatingToolbar::new("selection-tools", &field).child(IconButton::new("bold", IconName::Bold).tooltip("Bold"))
/// }
/// ```
#[derive(IntoElement)]
pub struct FloatingToolbar {
    id: ElementId,
    over: Over,
    tools: SmallVec<[AnyElement; 4]>,
}

/// What the toolbar floats over.
enum Over {
    Field(Entity<TextInput>),
    At(Point<Pixels>),
}

impl FloatingToolbar {
    /// A toolbar under `id` over `field`'s selection; its children are the tools.
    pub fn new(id: impl Into<ElementId>, field: &Entity<TextInput>) -> Self {
        Self {
            id: id.into(),
            over: Over::Field(field.clone()),
            tools: SmallVec::new(),
        }
    }

    /// A toolbar whose top left is `at`, for a selection the owner draws; see [`FloatingToolbar::place`].
    pub fn at(id: impl Into<ElementId>, at: Point<Pixels>) -> Self {
        Self {
            id: id.into(),
            over: Over::At(at),
            tools: SmallVec::new(),
        }
    }

    /// Top left for a bar of `size` centred above `selection`, below it near the top, kept in `within` with up to `gap` to spare; along an axis where it is larger than `within`, it starts where `within` does.
    pub fn place(
        selection: Bounds<Pixels>,
        within: Bounds<Pixels>,
        size: Size<Pixels>,
        gap: Pixels,
    ) -> Point<Pixels> {
        // The margin shrinks when the region has no room for it.
        let span = |lo: Pixels, hi: Pixels, size: Pixels| {
            let pad = gap.min(((hi - lo - size) / 2.0).max(Pixels::ZERO));
            (lo + pad, (hi - size - pad).max(lo + pad))
        };
        let (min_x, max_x) = span(within.left(), within.right(), size.width);
        let (min_y, max_y) = span(within.top(), within.bottom(), size.height);
        let x = (selection.center().x - size.width / 2.0).clamp(min_x, max_x);
        let above = selection.top() - size.height - gap;
        let y = if above >= min_y {
            above.min(max_y)
        } else {
            (selection.bottom() + gap).clamp(min_y, max_y)
        };
        point(x, y)
    }
}

impl ParentElement for FloatingToolbar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.tools.extend(elements);
    }
}

impl RenderOnce for FloatingToolbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let field = match &self.over {
            Over::Field(field) => field.clone(),
            Over::At(at) => {
                let at = *at;
                return raise(
                    (self.id.clone(), "raised"),
                    anchored().position(at).snap_to_window().child(card(
                        self.id.clone(),
                        self.tools,
                        cx,
                    )),
                )
                .with_priority(1)
                .into_any_element();
            }
        };
        let seen = window.use_keyed_state((self.id.clone(), "seen"), cx, |_, _| None);
        let input = field.read(cx);
        let selection = input.selection();
        let shown = !selection.is_empty() && input.focus().is_focused(window);
        let start = input.bounds_for(selection.start);
        let anchor = start.filter(|_| shown);
        let from = selection.start;
        div()
            .id(self.id.clone())
            .child(canvas(
                |_, _, _| {},
                move |_, _, window, cx| {
                    let now = field.read(cx).bounds_for(from);
                    if now != start {
                        crate::debug!("floating toolbar: the selection moved to {:?}", now);
                        seen.update(cx, |seen, cx| {
                            *seen = now;
                            cx.notify();
                            window.request_animation_frame();
                        });
                    }
                },
            ))
            .when_some(anchor, |host, anchor| {
                let lift = cx.theme().float_gap().to_pixels(window.rem_size());
                host.child(
                    raise(
                        (self.id.clone(), "raised"),
                        anchored()
                            .position(anchor.origin - point(gpui::Pixels::ZERO, lift))
                            .anchor(Anchor::BottomLeft)
                            .snap_to_window()
                            .child(card(self.id.clone(), self.tools, cx)),
                    )
                    .with_priority(1),
                )
            })
            .into_any_element()
    }
}

/// The bar's card; it takes the pointer, not focus.
fn card(id: ElementId, tools: SmallVec<[AnyElement; 4]>, cx: &App) -> impl IntoElement {
    surface((id.clone(), "bar"), cx)
        .flex()
        .items_center()
        .gap_0p5()
        .p_1()
        .block_mouse_except_scroll()
        .children(tools)
        .with_animation(
            (id, "in"),
            gpui::Animation::new(motion::duration(motion::FAST, cx))
                .with_easing(motion::ease_out_cubic),
            |bar, t| bar.opacity(t).mb(motion::NUDGE * (1.0 - t)),
        )
}

/// A panel that opens in the flow under a line, the way an editor peeks at a definition: a title bar with a close button over the owner's content.
///
/// ```
/// use ely_core::overlays::Peek;
/// use gpui::ParentElement;
///
/// let definition = Peek::new("peek", "fn render", true, |_, _| {}).child("impl RenderOnce for Button");
/// ```
#[derive(IntoElement)]
pub struct Peek {
    id: ElementId,
    title: SharedString,
    open: bool,
    body: SmallVec<[AnyElement; 2]>,
    on_close: Run,
}

impl Peek {
    /// A panel under `id` titled `title`, open or shut; `on_close` runs on its close button.
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        open: bool,
        on_close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            open,
            body: SmallVec::new(),
            on_close: Rc::new(on_close),
        }
    }
}

impl ParentElement for Peek {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

impl RenderOnce for Peek {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = &theme.colors;
        let (id, close) = (self.id.clone(), self.on_close);
        Collapsible::new(self.id.clone(), self.open).child(
            div()
                .my_2()
                .border_l_2()
                .border_color(colors.accent)
                .bg(colors.surface)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .h(theme.control_height(ControlSize::Lg))
                        .pl_3()
                        .pr_1()
                        .border_b_1()
                        .border_color(colors.border)
                        .text_size(theme.text_size(TextSize::Sm))
                        .font_weight(FontWeight::MEDIUM)
                        .child(self.title)
                        .child(
                            IconButton::new((self.id.clone(), "close"), IconName::X)
                                .variant(ButtonVariant::Ghost)
                                .size(ControlSize::Sm)
                                .tooltip("Close")
                                .on_click(move |_, window, cx| {
                                    crate::info!("peek {:?}: closed", id);
                                    close(window, cx)
                                }),
                        ),
                )
                .child(div().p_3().children(self.body)),
        )
    }
}
