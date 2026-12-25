use std::rc::Rc;

use gpui::{
    App, Context, ElementId, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement,
    RenderOnce, SharedString, Styled, Subscription, Window, div, prelude::*,
};

use super::{
    Choice, Input, InputEvent, TextInput,
    options::{OnValue, Pick, Popup, step},
    select::{Picker, measure_anchor},
    text::{Down, Enter, Up},
};
use crate::{
    primitives::{Icon, IconName},
    theme::{ActiveTheme, ControlSize, IconSize},
};

/// Rows whose label or note holds `query`, ignoring case. All rows for an empty query.
pub(crate) fn matching(choices: &[Choice], query: &str) -> Vec<Choice> {
    let query = query.trim().to_lowercase();
    let holds = |text: &SharedString| text.to_lowercase().contains(&query);
    choices
        .iter()
        .filter(|choice| holds(&choice.label) || choice.note.as_ref().is_some_and(holds))
        .cloned()
        .collect()
}

/// The enabled row `query` names: its label or value, then a part of its note, then the first.
fn best(rows: &[Choice], query: &str) -> Option<usize> {
    let query = query.to_lowercase();
    let is = |name: &str| name.to_lowercase() == query;
    let rank = |row: &Choice| {
        if is(&row.label) || is(&row.value) {
            0
        } else if row.note.iter().any(|note| note.split(" · ").any(is)) {
            1
        } else {
            2
        }
    };
    let rows = rows.iter().enumerate().filter(|(_, row)| !row.disabled);
    rows.min_by_key(|(_, row)| rank(row)).map(|(at, _)| at)
}

/// The value a step lands on from `text`, up for 1 and down for -1.
type Stepping = Rc<dyn Fn(&str, i8) -> Option<SharedString>>;

/// A step the field takes, up for 1 and down for -1.
type Step = Rc<dyn Fn(i8, &mut Window, &mut App)>;

/// Runs as the list opens.
type OnOpen = Rc<dyn Fn(&mut App)>;

/// What a combobox restores on blur, and whether Escape closed it.
struct Typing {
    restore: Option<SharedString>,
    dismissed: bool,
    last: String,
    shown: Option<Option<SharedString>>,
    /// What the chosen row put in the field, until someone types.
    given: Option<SharedString>,
    /// Focused and not dismissed: the list would show any rows.
    asked: bool,
    /// The row the arrow keys moved to, and its place, until the text changes or the list shuts.
    moved: Option<(usize, Choice)>,
    _blur: Subscription,
}

/// A text field that filters a list as you type. Enter or a click picks a row.
///
/// ```
/// use ely_core::forms::{Choice, Combobox, TextInput};
/// use gpui::{App, AppContext, Window};
///
/// fn fruit(window: &mut Window, cx: &mut App) -> Combobox {
///     let state = cx.new(|cx| TextInput::new(window, cx));
///     Combobox::new("fruit", &state, [Choice::new("apple", "Apple"), Choice::new("pear", "Pear")])
///         .selected("pear")
/// }
/// ```
#[derive(IntoElement)]
pub struct Combobox {
    id: ElementId,
    state: Entity<TextInput>,
    choices: Vec<Choice>,
    selected: Option<SharedString>,
    free: bool,
    size: ControlSize,
    on_change: Option<OnValue>,
    steps: Option<Stepping>,
    on_open: Option<OnOpen>,
}

impl Combobox {
    /// A field under `id` that types into `state` and suggests `choices`.
    pub fn new(
        id: impl Into<ElementId>,
        state: &Entity<TextInput>,
        choices: impl IntoIterator<Item = Choice>,
    ) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            choices: choices.into_iter().collect(),
            selected: None,
            free: false,
            size: ControlSize::default(),
            on_change: None,
            steps: None,
            on_open: None,
        }
    }

    /// The value chosen.
    pub fn selected(mut self, value: impl Into<SharedString>) -> Self {
        self.selected = Some(value.into());
        self
    }

    /// Keeps any text; the list only completes it, as an autocomplete does.
    pub fn free(mut self) -> Self {
        self.free = true;
        self
    }

    /// Its height and text size.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Up and down arrows step the value: `next` turns the text and a direction (1 up, -1
    /// down) into the new value, which `on_change` gets as a pick does. While the list is
    /// closed, the Up and Down keys step too. `None` leaves the field as it is.
    ///
    /// ```
    /// use ely_core::forms::{Choice, Combobox, TextInput};
    /// use gpui::{App, AppContext, SharedString, Window};
    ///
    /// fn size(window: &mut Window, cx: &mut App) -> Combobox {
    ///     let state = cx.new(|cx| TextInput::new(window, cx));
    ///     let sizes = ["10", "11", "12"].map(|size| Choice::new(size, size));
    ///     Combobox::new("size", &state, sizes).free().steps(|text, by| {
    ///         let size = text.trim().parse::<i32>().ok()? + i32::from(by);
    ///         Some(SharedString::from(size.to_string()))
    ///     })
    /// }
    /// ```
    pub fn steps(mut self, next: impl Fn(&str, i8) -> Option<SharedString> + 'static) -> Self {
        self.steps = Some(Rc::new(next));
        self
    }

    /// Runs each time the list is asked to open: on focus, on Down after Escape, on typing
    /// after it, even when no choice matches yet. An owner whose choices go stale reads them
    /// again here.
    pub fn on_open(mut self, handler: impl Fn(&mut App) + 'static) -> Self {
        self.on_open = Some(Rc::new(handler));
        self
    }

    /// Runs with the value of a picked row.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Combobox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let input = self.state.clone();
        let typing = window.use_keyed_state(
            (self.id.clone(), "typing"),
            cx,
            |window, cx: &mut Context<Typing>| {
                let blur = cx.subscribe_in(&input, window, |typing, input, event, _, cx| {
                    if *event != InputEvent::Blur {
                        return;
                    }
                    typing.dismissed = false;
                    if let Some(label) = typing.restore.clone() {
                        typing.given = Some(label.clone());
                        if input.read(cx).text() != label.as_ref() {
                            crate::info!("combobox: kept its choice");
                            input.update(cx, |input, cx| input.set_text(label, cx));
                        }
                    }
                });
                Typing {
                    restore: None,
                    dismissed: false,
                    last: String::new(),
                    shown: None,
                    given: None,
                    asked: false,
                    moved: None,
                    _blur: blur,
                }
            },
        );
        let picker =
            window.use_keyed_state((self.id.clone(), "picker"), cx, |_, _| Picker::default());
        let label = self
            .selected
            .as_ref()
            .and_then(|value| self.choices.iter().find(|choice| choice.value == *value))
            .map(|choice| choice.label.clone());
        let focused = self.state.read(cx).focus().is_focused(window);
        let wanted = match (&label, self.free) {
            (Some(label), _) => Some(label.clone()),
            (None, false) => Some(SharedString::default()),
            (None, true) => None,
        };
        let anew = typing.read(cx).shown.as_ref() != Some(&self.selected);
        let holds = |label: &SharedString| self.state.read(cx).text() == label.as_ref();
        let mut given = typing.read(cx).given.clone().filter(holds);
        // Focused, the text and its selection stay.
        if !focused && (anew || given.is_some()) && given != wanted {
            let fill = wanted.clone().filter(|label| !holds(label));
            given = wanted;
            if let Some(label) = fill {
                crate::info!("combobox {:?}: shows its choice", self.id);
                self.state.update(cx, |input, cx| input.set_text(label, cx));
            }
        } else if anew {
            given = wanted.filter(holds);
        }
        typing.update(cx, |typing, _| {
            typing.shown = Some(self.selected.clone());
            typing.given = given.clone();
        });
        let text = self.state.read(cx).text().to_string();
        let restore = (!self.free).then(|| label.clone().unwrap_or_default());
        typing.update(cx, |typing, _| {
            typing.restore = restore;
            if typing.last != text {
                typing.last = text.clone();
                typing.dismissed = false;
                typing.moved = None;
            }
        });
        // Its old label is no search either.
        let query = if [&label, &given]
            .into_iter()
            .flatten()
            .any(|label| label.as_ref() == text)
        {
            ""
        } else {
            text.as_str()
        };
        let rows = Rc::new(matching(&self.choices, query));
        let asked = focused && !typing.read(cx).dismissed;
        // Asked with no rows too: fresh choices may match.
        if asked != typing.read(cx).asked {
            typing.update(cx, |typing, _| typing.asked = asked);
            if let Some(on_open) = self.on_open.clone().filter(|_| asked) {
                cx.defer(move |cx| on_open(cx));
            }
        }
        let open = asked && !rows.is_empty();
        let query = query.trim();
        let shown = picker.read(cx).open;
        let is = |row: &Choice, value: &SharedString| !row.disabled && row.value == *value;
        let at = |value: &SharedString| rows.iter().position(|row| is(row, value));
        // Moved to, a row stays the one as others come: itself, else one of its value.
        let moved = typing.read(cx).moved.as_ref().filter(|_| open);
        let moved = moved.and_then(|(ix, to)| {
            let same = rows
                .iter()
                .enumerate()
                .filter(|(_, row)| is(row, &to.value));
            same.min_by_key(|(at, row)| (row.label != to.label, at != ix))
                .map(|(at, _)| at)
        });
        typing.update(cx, |typing, _| {
            typing.moved = moved.map(|at| (at, rows[at].clone()));
        });
        let highlighted = moved
            .or_else(|| match query.is_empty() {
                true => self.selected.as_ref().and_then(at),
                false => best(&rows, query),
            })
            .unwrap_or_else(|| step(&rows, rows.len().saturating_sub(1), 1));
        if open != shown || picker.read(cx).highlighted != highlighted {
            picker.update(cx, |picker, _| {
                picker.open = open;
                picker.highlighted = highlighted;
            });
        }
        let go = {
            let (picker, rows, typing) = (picker.clone(), rows.clone(), typing.clone());
            Rc::new(move |by: isize, cx: &mut App| {
                let at = step(&rows, highlighted, by);
                if at != highlighted {
                    typing.update(cx, |typing, _| typing.moved = Some((at, rows[at].clone())));
                }
                Picker::show(&picker, true, at, cx);
            })
        };
        let (anchor, scroll) = (picker.read(cx).anchor, picker.read(cx).scroll.clone());
        let reveal = Picker::reveal(&picker, open, highlighted, cx);
        let stepping = self.steps.map(|next| {
            let (id, state, typing, selected, on_change) = (
                self.id.clone(),
                self.state.clone(),
                typing.clone(),
                self.selected.clone(),
                self.on_change.clone(),
            );
            Rc::new(move |by: i8, window: &mut Window, cx: &mut App| {
                let Some(value) = next(state.read(cx).text(), by) else {
                    crate::info!("combobox {:?}: no value to step from", id);
                    return;
                };
                crate::info!("combobox {:?}: stepped by {}", id, by);
                state.update(cx, |input, cx| input.set_text(value.clone(), cx));
                typing.update(cx, |typing, cx| {
                    if selected.as_ref() != Some(&value) {
                        typing.given = None;
                    }
                    typing.last = value.to_string();
                    typing.moved = None;
                    typing.dismissed = true;
                    cx.notify();
                });
                if let Some(on_change) = &on_change {
                    on_change(&value, window, cx);
                }
            }) as Step
        });
        let pick: Pick = {
            let (id, rows, state, typing, selected, on_change) = (
                self.id.clone(),
                rows.clone(),
                self.state.clone(),
                typing.clone(),
                self.selected.clone(),
                self.on_change,
            );
            Rc::new(move |ix, window, cx| {
                let choice = rows[ix].clone();
                if choice.disabled {
                    return;
                }
                crate::info!("combobox {:?}: picked row {} of {}", id, ix, rows.len());
                state.update(cx, |input, cx| input.set_text(choice.label.clone(), cx));
                typing.update(cx, |typing, cx| {
                    // Another row's text is the user's until the owner takes it.
                    let again = selected.as_ref() == Some(&choice.value);
                    typing.given = again.then(|| choice.label.clone());
                    typing.last = choice.label.to_string();
                    typing.moved = None;
                    typing.dismissed = true;
                    cx.notify();
                });
                if let Some(on_change) = &on_change {
                    on_change(&choice.value, window, cx);
                }
            })
        };
        let chosen: Vec<SharedString> = self.selected.iter().cloned().collect();
        let subtle = cx.theme().colors.fg_subtle;
        let (up, down, enter, escape) = (
            (go.clone(), stepping.clone()),
            (go, typing.clone(), stepping.clone()),
            pick.clone(),
            typing.clone(),
        );
        let suffix = match &stepping {
            Some(stepping) => stepper(&self.id, stepping, cx),
            None => Icon::new(IconName::ChevronsUpDown)
                .size(IconSize::Xs)
                .color(subtle)
                .into_any_element(),
        };
        div()
            .id(self.id.clone())
            .relative()
            .capture_action(move |_: &Up, window, cx| {
                if open {
                    cx.stop_propagation();
                    up.0(-1, cx);
                } else if let Some(stepping) = &up.1 {
                    cx.stop_propagation();
                    stepping(1, window, cx);
                }
            })
            .capture_action(move |_: &Down, window, cx| {
                let (go, typing, stepping) = &down;
                if open {
                    cx.stop_propagation();
                    go(1, cx);
                } else if let Some(stepping) = stepping {
                    cx.stop_propagation();
                    stepping(-1, window, cx);
                } else if typing.read(cx).dismissed {
                    cx.stop_propagation();
                    typing.update(cx, |typing, cx| {
                        typing.dismissed = false;
                        cx.notify();
                    });
                }
            })
            .capture_action(move |_: &Enter, window, cx| {
                if open {
                    cx.stop_propagation();
                    enter(highlighted, window, cx);
                }
            })
            .on_key_down(move |event, _, cx| {
                if open && event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    escape.update(cx, |typing, cx| {
                        typing.dismissed = true;
                        cx.notify();
                    });
                }
            })
            .child(Input::new(&self.state).size(self.size).suffix(suffix))
            .child(measure_anchor(picker))
            .when(open, |field| {
                field.child(
                    Popup {
                        id: (self.id, "list").into(),
                        anchor,
                        rows: &rows,
                        highlighted: Some(highlighted),
                        checked: Some(&chosen),
                        pick,
                        dismiss: None,
                        scroll: Some(&scroll),
                        reveal,
                    }
                    .render(window, cx),
                )
            })
    }
}

/// The up and down halves beside the text, as `NumberInput` draws them.
fn stepper(id: &ElementId, stepping: &Step, cx: &App) -> gpui::AnyElement {
    let theme = cx.theme();
    let colors = &theme.colors;
    let half = |name: &'static str, icon: IconName, by: i8| {
        let stepping = stepping.clone();
        div()
            .id((id.clone(), name))
            .debug_selector(move || format!("combobox-step-{name}"))
            .flex()
            .flex_1()
            .items_center()
            .justify_center()
            .w(theme.icon_size(IconSize::Lg))
            .cursor_pointer()
            .hover(|style| style.bg(colors.hover))
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_click(move |_, window, cx| stepping(by, window, cx))
            .child(Icon::new(icon).size(IconSize::Xs).color(colors.fg_muted))
    };
    div()
        .flex()
        .flex_col()
        .h_full()
        .border_l_1()
        .border_color(colors.border)
        .child(half("up", IconName::ChevronUp, 1))
        .child(half("down", IconName::ChevronDown, -1))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{Choice, best, matching};

    #[test]
    fn the_best_row_is_the_one_named_then_the_one_noted() {
        let rows = [
            Choice::new("ExtB", "宋體-ExtB"),
            Choice::new("off", "宋体").disabled(),
            Choice::new("NSimSun", "新宋体").note("NSimSun"),
            Choice::new("SimSun", "宋体").note("SimSun · 宋體"),
        ];
        for (query, wanted) in [
            ("宋體", "SimSun"),
            ("宋体", "SimSun"),
            ("simsun", "SimSun"),
            ("sun", "NSimSun"),
            ("宋", "ExtB"),
        ] {
            let rows = matching(&rows, query);
            let at = best(&rows, query).expect("a row matches");
            assert_eq!(rows[at].value, wanted, "{query}");
        }
        assert_eq!(best(&rows[1..2], "宋体"), None);
    }

    #[test]
    fn matching_ignores_case_and_keeps_order() {
        let rows = [
            Choice::new("ber", "Berlin"),
            Choice::new("lis", "Lisbon"),
            Choice::new("oslo", "Oslo").note("NO"),
        ];
        let labels = |query| {
            matching(&rows, query)
                .into_iter()
                .map(|c| c.label)
                .collect::<Vec<_>>()
        };
        assert_eq!(labels("LI"), ["Berlin", "Lisbon"]);
        assert_eq!(labels(""), ["Berlin", "Lisbon", "Oslo"]);
        assert!(labels("xyz").is_empty());
        assert_eq!(labels("no"), ["Oslo"]);
    }
}

crate::capable!(Combobox: size, change(&SharedString));
