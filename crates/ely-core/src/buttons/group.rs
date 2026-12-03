use crate::primitives::Unavailable;
use std::rc::Rc;

use gpui::{
    App, ElementId, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::*, rems,
};

use super::{
    Button,
    button::{Slot, label_size},
};
use crate::{
    layout::{measure_width, text_width},
    primitives::{FocusRing, Icon, IconName, Tooltip},
    theme::{ActiveTheme, ControlSize, Radius},
};

/// Buttons joined edge to edge.
///
/// ```
/// use ely_core::buttons::{Button, ButtonGroup};
///
/// let pager = ButtonGroup::new()
///     .button(Button::new("prev", "Previous"))
///     .button(Button::new("next", "Next"));
/// ```
#[derive(IntoElement, Default)]
pub struct ButtonGroup {
    buttons: Vec<Button>,
}

impl ButtonGroup {
    /// An empty group.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a button at the end.
    pub fn button(mut self, button: Button) -> Self {
        self.buttons.push(button);
        self
    }
}

impl RenderOnce for ButtonGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let count = self.buttons.len();
        assert!(count >= 2, "a button group joins two buttons or more");
        div().flex().children(
            self.buttons
                .into_iter()
                .enumerate()
                .map(|(ix, mut button)| {
                    button.slot = Some(match ix {
                        0 => Slot::First,
                        ix if ix + 1 == count => Slot::Last,
                        _ => Slot::Middle,
                    });
                    button
                }),
        )
    }
}

/// A toggle choice: a label, an icon, or both.
#[derive(Clone)]
pub struct ToggleItem {
    value: SharedString,
    label: Option<SharedString>,
    icon: Option<IconName>,
    tooltip: Option<SharedString>,
    name: Option<SharedString>,
}

impl ToggleItem {
    /// An item whose value is `value`.
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: None,
            icon: None,
            tooltip: None,
            name: None,
        }
    }

    /// The name assistive technology reads, over label and tooltip.
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Its text.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Its icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The tip it shows on hover.
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }
}

type OnPress = Rc<dyn Fn(&mut Window, &mut App)>;

/// `compact` shows the icon alone, its word a tooltip.
fn toggle_face(
    id: ElementId,
    item: &ToggleItem,
    (on, mixed): (bool, bool),
    size: ControlSize,
    compact: bool,
    press: Option<OnPress>,
    cx: &App,
) -> impl IntoElement + use<> {
    assert!(
        item.label.is_some() || item.icon.is_some(),
        "toggle {} needs a label or an icon",
        item.value
    );
    let theme = cx.theme();
    let colors = &theme.colors;
    let (text, icon_size) = label_size(size);
    let fg = if on { colors.fg } else { colors.fg_muted };
    let (hover, value) = (colors.hover, item.value.clone());
    let tip = match compact {
        true => item.tooltip.clone().or_else(|| item.label.clone()),
        false => item.tooltip.clone(),
    };
    let name = item
        .name
        .clone()
        .or_else(|| item.label.clone())
        .or_else(|| item.tooltip.clone())
        .unwrap_or_else(|| item.value.clone());
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(name)
        .aria_toggled(match (mixed, on) {
            (true, _) => gpui::Toggled::Mixed,
            (false, on) => on.into(),
        })
        .debug_selector(move || format!("toggle {value}"))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap_1p5()
        .h(theme.control_height(size))
        .min_w(theme.control_height(size))
        .when(item.label.is_some() && !compact, |face| {
            face.px(theme.control_padding(size))
        })
        .rounded(theme.radius(Radius::Md))
        .border_1()
        .border_color(gpui::transparent_black())
        .text_size(theme.text_size(text))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .when(on && !mixed, |face| face.bg(colors.active))
        // Some of the selection has it: half the pressed fill.
        .when(mixed, |face| face.bg(colors.active.opacity(0.5)))
        .map(|face| match press {
            None => face.unavailable(cx).opacity(0.45).cursor_not_allowed(),
            Some(press) => face
                .when(!on && !mixed, |face| face.hover(|style| style.bg(hover)))
                .when(mixed, |face| {
                    face.hover(|style| style.bg(colors.active.opacity(0.65)))
                })
                .cursor_pointer()
                .tab_index(0)
                .focus_ring(cx)
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                .on_click(move |_, window, cx| press(window, cx)),
        })
        .when_some(item.icon, |face, icon| {
            face.child(Icon::new(icon).size(icon_size).color(fg))
        })
        .when_some(item.label.clone().filter(|_| !compact), |face, label| {
            face.child(label)
        })
        .when_some(tip, |face, text| face.tooltip(Tooltip::text(text)))
}

type OnToggle = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A button that stays pressed until pressed again.
///
/// ```
/// use ely_core::{
///     buttons::{ToggleButton, ToggleItem},
///     primitives::IconName,
/// };
///
/// let bold = ToggleButton::new("bold", ToggleItem::new("bold").icon(IconName::Bold), true)
///     .on_toggle(|_on, _, _| {});
/// ```
#[derive(IntoElement)]
pub struct ToggleButton {
    id: ElementId,
    item: ToggleItem,
    on: bool,
    mixed: bool,
    disabled: bool,
    size: ControlSize,
    on_toggle: Option<OnToggle>,
}

impl ToggleButton {
    /// A toggle under `id` that shows `item`, on or off.
    pub fn new(id: impl Into<ElementId>, item: ToggleItem, on: bool) -> Self {
        Self {
            id: id.into(),
            item,
            on,
            mixed: false,
            disabled: false,
            size: ControlSize::default(),
            on_toggle: None,
        }
    }

    /// Its height and text size.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Part of the selection has it: neither on nor off; a press turns it on.
    pub fn mixed(mut self, mixed: bool) -> Self {
        self.mixed = mixed;
        self
    }

    /// Shown, not pressable; the item's tooltip can say why.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs with the new state on each press.
    pub fn on_toggle(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ToggleButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (on, mixed, toggle, value) =
            (self.on, self.mixed, self.on_toggle, self.item.value.clone());
        // Mixed presses to on, as Office does.
        let next = mixed || !on;
        let press: OnPress = Rc::new(move |window, cx| {
            log::info!("toggle {value}: {next}");
            if let Some(toggle) = &toggle {
                toggle(next, window, cx);
            }
        });
        let press = (!self.disabled).then_some(press);
        toggle_face(
            self.id,
            &self.item,
            (on, mixed),
            self.size,
            false,
            press,
            cx,
        )
    }
}

type OnChange = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// Wrapping toggles; one chosen, or several with `multiple`.
///
/// ```
/// use ely_core::{
///     buttons::{ToggleGroup, ToggleItem},
///     primitives::IconName,
/// };
///
/// let align = ToggleGroup::new("align")
///     .item(ToggleItem::new("left").icon(IconName::AlignLeft))
///     .item(ToggleItem::new("center").icon(IconName::AlignCenter))
///     .selected(["left"]);
/// ```
#[derive(IntoElement)]
pub struct ToggleGroup {
    id: ElementId,
    items: Vec<ToggleItem>,
    selected: Vec<SharedString>,
    multiple: bool,
    size: ControlSize,
    on_change: Option<OnChange>,
}

impl ToggleGroup {
    /// An empty group under `id`; one item on at a time unless `multiple`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            selected: Vec::new(),
            multiple: false,
            size: ControlSize::default(),
            on_change: None,
        }
    }

    /// Adds an item.
    pub fn item(mut self, item: ToggleItem) -> Self {
        self.items.push(item);
        self
    }

    /// The values of the items that are on.
    pub fn selected(mut self, values: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.selected = values.into_iter().map(Into::into).collect();
        self
    }

    /// Lets more than one item be on.
    pub fn multiple(mut self) -> Self {
        self.multiple = true;
        self
    }

    /// Its height and text size.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Reports the whole selection after each press.
    pub fn on_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

/// The selection after pressing `value`.
fn pressed(selected: &[SharedString], value: &SharedString, multiple: bool) -> Vec<SharedString> {
    let on = selected.contains(value);
    match (multiple, on) {
        (_, true) => selected.iter().filter(|v| *v != value).cloned().collect(),
        (true, false) => selected.iter().chain([value]).cloned().collect(),
        (false, false) => vec![value.clone()],
    }
}

impl RenderOnce for ToggleGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Last frame's width decides icons only.
        let width = window.use_keyed_state((self.id.clone(), "width"), cx, |_, _| Pixels::ZERO);
        let shown = *width.read(cx);
        let compact = self.items.iter().all(|item| item.icon.is_some())
            && shown > Pixels::ZERO
            && shown < natural(&self.items, self.size, window, cx);
        let theme = cx.theme();
        let faces: Vec<_> = self
            .items
            .iter()
            .enumerate()
            .map(|(ix, item)| {
                let on = self.selected.contains(&item.value);
                let next = pressed(&self.selected, &item.value, self.multiple);
                let change = self.on_change.clone();
                let press: OnPress = Rc::new(move |window, cx| {
                    log::info!("toggle group: {next:?}");
                    if let Some(change) = &change {
                        change(&next, window, cx);
                    }
                });
                toggle_face(
                    (self.id.clone(), format!("toggle-{ix}")).into(),
                    item,
                    (on, false),
                    self.size,
                    compact,
                    Some(press),
                    cx,
                )
            })
            .collect();
        div()
            .id(self.id)
            .relative()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_0p5()
            .p_0p5()
            .rounded(theme.radius(Radius::Lg))
            .border_1()
            .border_color(theme.colors.border)
            .child(measure_width(width))
            .children(faces)
    }
}

/// Every face with its word, edge to edge.
fn natural(items: &[ToggleItem], size: ControlSize, window: &Window, cx: &App) -> Pixels {
    let theme = cx.theme();
    let rem = window.rem_size();
    let (text, icon) = label_size(size);
    let border = theme.hairline() * 2.0;
    let pad = theme.control_padding(size).to_pixels(rem) * 2.0 + border;
    let glyph = theme.icon_size(icon).to_pixels(rem) + rems(0.375).to_pixels(rem);
    let gap = rems(0.125).to_pixels(rem);
    let frame = gap * 2.0 + border + gap * items.len().saturating_sub(1) as f32;
    items.iter().fold(frame, |sum, item| {
        let word = item.label.as_ref().map_or(Pixels::ZERO, |label| {
            pad + text_width(label, text, FontWeight::MEDIUM, window, cx)
        });
        let least = theme.control_height(size).to_pixels(rem);
        sum + (word + item.icon.map_or(Pixels::ZERO, |_| glyph)).max(least)
    })
}

#[cfg(test)]
mod tests {
    use gpui::SharedString;

    use super::pressed;

    fn values(list: &[&'static str]) -> Vec<SharedString> {
        list.iter().map(|v| SharedString::from(*v)).collect()
    }

    #[test]
    fn single_replaces_multiple_adds_and_pressing_again_clears() {
        let b = SharedString::from("b");
        assert_eq!(pressed(&values(&["a"]), &b, false), values(&["b"]));
        assert_eq!(pressed(&values(&["a"]), &b, true), values(&["a", "b"]));
        assert_eq!(pressed(&values(&["a", "b"]), &b, true), values(&["a"]));
        assert_eq!(pressed(&values(&["b"]), &b, false), values(&[]));
    }
}

crate::capable!(ToggleButton: size, disabled);
crate::capable!(ToggleGroup: size, change(&[SharedString]));
