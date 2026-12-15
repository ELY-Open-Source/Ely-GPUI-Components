use crate::primitives::Unavailable;
use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Pixels, Point, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::*, relative,
};
use smallvec::SmallVec;

use crate::{
    theme::{ActiveTheme, ControlSize, Radius, TextSize},
    typography::{Ellipsis, LEADING, SelectableText},
};

type OnClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
pub(crate) type OnSecondary = Rc<dyn Fn(Point<Pixels>, &mut Window, &mut App)>;

/// One row of a list: something to lead with, a title and a line under it, and something at the end. It lights on hover when it can be pressed, and stays lit when selected.
///
/// ```
/// use ely_core::{lists::ListItem, primitives::{Icon, IconName}};
///
/// let row = ListItem::new("inbox", "Inbox")
///     .description("12 unread")
///     .leading(Icon::new(IconName::Inbox))
///     .selected(true);
/// ```
#[derive(IntoElement)]
pub struct ListItem {
    id: ElementId,
    title: SharedString,
    /// A custom layout drawn in place of the title, description and detail.
    body: Option<AnyElement>,
    /// A field drawn in the title's place.
    editor: Option<AnyElement>,
    description: Option<SharedString>,
    detail: Option<SharedString>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    selected: bool,
    selectable_text: bool,
    current: bool,
    disabled: bool,
    strong: bool,
    quiet: bool,
    struck: bool,
    /// Its place among its list's rows, from one, and their count.
    place: Option<(usize, usize)>,
    on_click: Option<OnClick>,
    on_secondary: Option<OnSecondary>,
}

impl ListItem {
    /// A row under `id` titled `title`.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            body: None,
            editor: None,
            description: None,
            detail: None,
            leading: None,
            trailing: None,
            selected: false,
            selectable_text: false,
            current: false,
            disabled: false,
            strong: false,
            quiet: false,
            struck: false,
            place: None,
            on_click: None,
            on_secondary: None,
        }
    }

    /// A custom body in place of the title, description, detail and editor column; the title stays the row's accessible name, and leading, trailing, selection, hover, press, disabled and ARIA behavior stay the row's. A body supersedes `editor`, `strong`, `quiet`, `struck` and `selectable_text`.
    pub fn body(mut self, body: impl IntoElement) -> Self {
        self.body = Some(body.into_any_element());
        self
    }

    /// Sets the title in the strong weight, as a channel with unread messages has it.
    pub fn strong(mut self, strong: bool) -> Self {
        self.strong = strong;
        self
    }

    /// Sets the title in the quiet color, as a muted channel has it.
    pub fn quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self
    }

    /// Strikes the title through, as a finished task has it.
    pub fn struck(mut self, struck: bool) -> Self {
        self.struck = struck;
        self
    }

    /// A field in place of the title, as a row renamed in place has it; the title stays the row's name.
    pub fn editor(mut self, editor: impl IntoElement) -> Self {
        self.editor = Some(editor.into_any_element());
        self
    }

    /// Allows dragging and copying the row's text.
    pub fn selectable_text(mut self) -> Self {
        self.selectable_text = true;
        self
    }

    /// A second line, quieter than the title.
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// A third line, quieter still, such as a message's first words.
    pub fn detail(mut self, text: impl Into<SharedString>) -> Self {
        self.detail = Some(text.into());
        self
    }

    /// An icon or an avatar before the text.
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    /// A time, a count or an action after the text.
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    /// Marks it chosen.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Rings the row the keyboard is on, in a list that has focus.
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    /// Tells assistive tech it is row `at` of `of`, from one.
    pub fn place(mut self, at: usize, of: usize) -> Self {
        self.place = Some((at, of));
        self
    }

    /// Dims it and takes no press.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(crate) fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub(crate) fn secondary(&self) -> Option<OnSecondary> {
        self.on_secondary.clone()
    }

    pub(crate) fn title_text(&self) -> &SharedString {
        &self.title
    }

    /// Gets a right press, where it fell.
    pub fn on_secondary(
        mut self,
        handler: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_secondary = Some(Rc::new(handler));
        self
    }

    /// Makes the row pressable; the press keeps focus where it is.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ListItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = &theme.colors;
        let text_id = self.id.clone();
        let line = |slot: &'static str, text: SharedString| {
            div()
                .min_w_0()
                .line_height(relative(LEADING))
                .overflow_hidden()
                .whitespace_nowrap()
                .child(if self.selectable_text {
                    SelectableText::new((text_id.clone(), slot), text)
                        .ellipsis()
                        .into_any_element()
                } else {
                    Ellipsis::new(text).into_any_element()
                })
        };
        let pressable = self.on_click.is_some() && !self.disabled;
        div()
            .id(self.id)
            .role(Role::ListItem)
            .aria_label(self.title.clone())
            .aria_selected(self.selected)
            .when(self.current, |row| row.aria_active_descendant())
            .when(self.disabled, |row| row.unavailable(cx))
            .when_some(self.description.clone(), |row, text| {
                row.aria_description(text)
            })
            .when_some(self.place, |row, (at, of)| {
                row.aria_position_in_set(at).aria_size_of_set(of)
            })
            .flex()
            .items_center()
            .gap_3()
            .px_3()
            .py_1p5()
            .min_h(theme.control_height(ControlSize::Lg))
            // Rows in a uniform list fill it.
            .w_full()
            .rounded(theme.radius(Radius::Md))
            .border_1()
            .border_color(if self.current {
                colors.focus
            } else {
                gpui::transparent_black()
            })
            .when(self.selected, |row| {
                row.debug_selector(|| format!("item-selected-{}", self.title))
                    .bg(colors.active)
            })
            .when(self.disabled, |row| row.opacity(0.5))
            .when_some(self.on_click.filter(|_| pressable), |row, on_click| {
                row.cursor_pointer()
                    .when(!self.selected, |row| {
                        row.hover(|style| style.bg(colors.hover))
                    })
                    .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                    .on_click(move |event, window, cx| on_click(event, window, cx))
            })
            .when_some(self.on_secondary, |row, on_secondary| {
                row.on_mouse_down(MouseButton::Right, move |event, window, cx| {
                    cx.stop_propagation();
                    on_secondary(event.position, window, cx);
                })
            })
            .children(self.leading.map(|leading| div().flex_none().child(leading)))
            .child(match self.body {
                Some(body) => div().flex_1().min_w_0().child(body).into_any_element(),
                None => div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(match self.editor {
                        Some(editor) => div().min_w_0().child(editor).into_any_element(),
                        None => line("title", self.title)
                            .text_size(theme.text_size(TextSize::Base))
                            .when(self.strong, |title| title.font_weight(FontWeight::SEMIBOLD))
                            .when(self.struck, |title| title.line_through())
                            .text_color(if self.quiet {
                                colors.fg_muted
                            } else {
                                colors.fg
                            })
                            .into_any_element(),
                    })
                    .children(self.description.map(|text| {
                        line("description", text.clone())
                            .debug_selector(|| format!("item-description-{text}"))
                            .text_size(theme.text_size(TextSize::Sm))
                            .text_color(colors.fg_muted)
                    }))
                    .children(self.detail.map(|text| {
                        line("detail", text)
                            .text_size(theme.text_size(TextSize::Sm))
                            .text_color(colors.fg_subtle)
                    }))
                    .into_any_element(),
            })
            .children(self.trailing.map(|trailing| {
                div()
                    .flex_none()
                    .text_size(theme.text_size(TextSize::Sm))
                    .text_color(colors.fg_subtle)
                    .child(trailing)
            }))
    }
}

/// Rows in a column; `divided` draws a hairline between them.
///
/// ```
/// use ely_core::lists::{List, ListItem};
/// use gpui::ParentElement;
///
/// let rows = List::new()
///     .divided()
///     .child(ListItem::new("a", "Alpha"))
///     .child(ListItem::new("b", "Beta"));
/// ```
#[derive(IntoElement, Default)]
pub struct List {
    rows: SmallVec<[AnyElement; 8]>,
    divided: bool,
}

impl List {
    /// An empty list.
    pub fn new() -> Self {
        Self::default()
    }

    /// Puts a hairline between rows.
    pub fn divided(mut self) -> Self {
        self.divided = true;
        self
    }
}

impl ParentElement for List {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.rows.extend(elements);
    }
}

impl RenderOnce for List {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let border = cx.theme().colors.border;
        let divided = self.divided;
        div()
            .flex()
            .flex_col()
            .when(!divided, |list| list.gap_0p5())
            .children(self.rows.into_iter().enumerate().map(move |(ix, row)| {
                div()
                    .when(divided && ix > 0, |row| {
                        row.border_t_1().border_color(border)
                    })
                    .child(row)
            }))
    }
}

crate::capable!(ListItem: disabled);

impl crate::primitives::Selectable for ListItem {
    fn selected(self, selected: bool) -> Self {
        ListItem::selected(self, selected)
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}
