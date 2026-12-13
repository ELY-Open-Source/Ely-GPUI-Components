use std::{rc::Rc, time::Duration};

use gpui::{
    App, Div, ElementId, Entity, InteractiveElement, IntoElement, ParentElement, Pixels,
    RenderOnce, Role, ScrollHandle, SharedString, Stateful, StatefulInteractiveElement, Styled,
    Window, div, point, prelude::*,
};
use jiff::{
    ToSpan,
    civil::{Date, DateTime, Time},
};

use super::{
    super::{
        NumberInput,
        options::{Run, float, surface},
    },
    picker::{CALENDAR_ROWS, Dropdown, Face, dropdown, picker_field, popped},
    show_date, show_time, zoned_now,
};
use crate::{
    i18n::text,
    primitives::IconName,
    theme::{ActiveTheme, ControlSize, Radius, TextSize},
};

type OnTime = Rc<dyn Fn(Time, &mut Window, &mut App)>;
type OnDateTime = Rc<dyn Fn(DateTime, &mut Window, &mut App)>;
type OnDuration = Rc<dyn Fn(Duration, &mut Window, &mut App)>;

/// Scroll handles of the two columns, and the time they last scrolled to.
#[derive(Default)]
struct Columns {
    hours: ScrollHandle,
    minutes: ScrollHandle,
    shown: Option<Time>,
}

/// `time` moved by `minutes`, wrapping around midnight.
pub(crate) fn nudged(time: Time, minutes: i64) -> Time {
    time.wrapping_add(minutes.minutes())
}

/// Hours and minutes as two scrolling columns. A click sets that part.
fn time_columns(
    id: &ElementId,
    time: Time,
    step: u8,
    on_pick: OnTime,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let columns = window.use_keyed_state((id.clone(), "columns"), cx, |_, _| Columns::default());
    let row = cx.theme().control_height(ControlSize::Sm);
    if columns.read(cx).shown != Some(time) {
        let row = row.to_pixels(window.rem_size());
        let above = |ix: usize| point(Pixels::ZERO, -(row * ix.saturating_sub(2) as f32));
        columns.update(cx, |columns, _| {
            columns.hours.set_offset(above(time.hour() as usize));
            columns
                .minutes
                .set_offset(above(time.minute() as usize / step as usize));
            columns.shown = Some(time);
        });
    }
    let (hours, minutes) = {
        let columns = columns.read(cx);
        (columns.hours.clone(), columns.minutes.clone())
    };
    let theme = cx.theme();
    let colors = &theme.colors;
    let cell = |key: &'static str, ix: usize, label: String, on: bool, pick: Run| {
        div()
            .id((key, ix))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .h(row)
            .px_3()
            .rounded(theme.radius(Radius::Md))
            .cursor_pointer()
            .map(|cell| {
                if on {
                    cell.bg(colors.accent).text_color(colors.on_accent)
                } else {
                    cell.text_color(colors.fg)
                        .hover(|style| style.bg(colors.hover))
                }
            })
            .on_click(move |_, window, cx| pick(window, cx))
            .child(label)
    };
    let column = |key: &'static str, handle: &ScrollHandle| {
        div()
            .id((id.clone(), key))
            .track_scroll(handle)
            .overflow_y_scroll()
            .max_h(theme.list_max_height())
            .p_1()
            .flex()
            .flex_col()
    };
    let hour_cells = (0..24).map(|hour| {
        let pick = on_pick.clone();
        cell(
            "hour",
            hour as usize,
            format!("{hour:02}"),
            hour == time.hour(),
            Rc::new(move |window, cx| {
                pick(
                    time.with().hour(hour).build().expect("hours run 0 to 23"),
                    window,
                    cx,
                )
            }),
        )
    });
    let minute_cells = (0..60).step_by(step as usize).map(|minute| {
        let pick = on_pick.clone();
        cell(
            "minute",
            minute as usize,
            format!("{minute:02}"),
            minute == time.minute(),
            Rc::new(move |window, cx| {
                pick(
                    time.with()
                        .minute(minute)
                        .build()
                        .expect("minutes run 0 to 59"),
                    window,
                    cx,
                )
            }),
        )
    });
    div()
        .flex()
        .text_size(theme.text_size(TextSize::Sm))
        .child(column("hours", &hours).children(hour_cells))
        .child(
            column("minutes", &minutes)
                .border_l_1()
                .border_color(colors.border)
                .children(minute_cells),
        )
}

/// Arrow keys on a time popup move by `step`; Escape and Enter close it.
fn time_keys(
    id: &ElementId,
    state: &Entity<Dropdown>,
    current: Time,
    step: u8,
    commit: OnTime,
    close: Run,
    cx: &App,
) -> Stateful<Div> {
    div()
        .id((id.clone(), "keys"))
        .role(Role::SpinButton)
        .aria_label(text(cx, "date.time", &[]))
        .aria_value(show_time(current))
        .track_focus(&state.read(cx).inner)
        .on_key_down(move |event, window, cx| {
            let by = match event.keystroke.key.as_str() {
                "up" => -i64::from(step),
                "down" => i64::from(step),
                "escape" | "enter" => {
                    cx.stop_propagation();
                    return close(window, cx);
                }
                _ => return,
            };
            cx.stop_propagation();
            commit(nudged(current, by), window, cx);
        })
}

/// A field that opens hour and minute columns. Up and Down move by the step.
///
/// ```
/// use ely_core::forms::TimePicker;
/// use jiff::civil::time;
///
/// let alarm = TimePicker::new("alarm", Some(time(7, 30, 0, 0)))
///     .step(15)
///     .on_change(|_time, _, _| {});
/// ```
#[derive(IntoElement)]
pub struct TimePicker {
    id: ElementId,
    value: Option<Time>,
    step: u8,
    placeholder: Option<SharedString>,
    size: ControlSize,
    disabled: bool,
    on_change: Option<OnTime>,
}

impl TimePicker {
    /// A field under `id` that opens hour and minute columns, `value` chosen.
    pub fn new(id: impl Into<ElementId>, value: Option<Time>) -> Self {
        Self {
            id: id.into(),
            value,
            step: 5,
            placeholder: None,
            size: ControlSize::default(),
            disabled: false,
            on_change: None,
        }
    }

    /// Minutes between choices; divides the hour.
    pub fn step(mut self, minutes: u8) -> Self {
        assert!(
            minutes > 0 && 60 % minutes == 0,
            "a {minutes}-minute step does not divide the hour"
        );
        self.step = minutes;
        self
    }

    /// What it shows with no time chosen.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    /// Its height and text size.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Dims it and takes no press.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs with the time picked.
    pub fn on_change(mut self, handler: impl Fn(Time, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for TimePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (id, step, value) = (self.id.clone(), self.step, self.value);
        let placeholder =
            (self.placeholder.clone()).unwrap_or_else(|| text(cx, "picker.time", &[]));
        let state = dropdown(&id, window, cx);
        let commit: OnTime = {
            let (id, on_change) = (id.clone(), self.on_change);
            Rc::new(move |time, window, cx| {
                crate::info!("time picker {:?}: {}", id, time);
                if let Some(on_change) = &on_change {
                    on_change(time, window, cx);
                }
            })
        };
        picker_field(
            self.id,
            Face {
                icon: IconName::Clock,
                shown: value.map(|time| show_time(time).into()),
                placeholder,
                size: self.size,
                disabled: self.disabled,
            },
            move |close, anchor, window, cx| {
                let time = value.unwrap_or(Time::midnight());
                let columns = time_columns(&id, time, step, commit.clone(), window, cx);
                let out = close.clone();
                float(
                    id.clone(),
                    anchor,
                    CALENDAR_ROWS,
                    surface((id.clone(), "popup"), cx)
                        .on_mouse_down_out(move |_, window, cx| out(window, cx))
                        .child(
                            time_keys(&id, &state, time, step, commit, close, cx).child(columns),
                        ),
                    window,
                    cx,
                )
            },
            window,
            cx,
        )
    }
}

/// A day and a time: a calendar beside hour and minute columns.
///
/// ```
/// use ely_core::forms::DateTimePicker;
///
/// let meeting = DateTimePicker::new("meeting", None).step(30).on_change(|_at, _, _| {});
/// ```
#[derive(IntoElement)]
pub struct DateTimePicker {
    id: ElementId,
    value: Option<DateTime>,
    step: u8,
    placeholder: Option<SharedString>,
    today: Option<Date>,
    size: ControlSize,
    on_change: Option<OnDateTime>,
}

impl DateTimePicker {
    /// A field under `id` that opens a calendar beside hour and minute columns.
    pub fn new(id: impl Into<ElementId>, value: Option<DateTime>) -> Self {
        Self {
            id: id.into(),
            value,
            step: 5,
            placeholder: None,
            today: None,
            size: ControlSize::default(),
            on_change: None,
        }
    }

    /// Minutes between choices; divides the hour.
    pub fn step(mut self, minutes: u8) -> Self {
        assert!(
            minutes > 0 && 60 % minutes == 0,
            "a {minutes}-minute step does not divide the hour"
        );
        self.step = minutes;
        self
    }

    /// The day ringed as today. Defaults to the system's date.
    pub fn today(mut self, date: Date) -> Self {
        self.today = Some(date);
        self
    }

    /// Its height and text size.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Runs with the moment picked.
    pub fn on_change(
        mut self,
        handler: impl Fn(DateTime, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for DateTimePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (id, step, value, today) = (self.id.clone(), self.step, self.value, self.today);
        let placeholder =
            (self.placeholder.clone()).unwrap_or_else(|| text(cx, "picker.datetime", &[]));
        let state = dropdown(&id, window, cx);
        let commit: OnDateTime = {
            let (id, on_change) = (id.clone(), self.on_change);
            Rc::new(move |at, window, cx| {
                crate::info!("date time picker {:?}: {}", id, at);
                if let Some(on_change) = &on_change {
                    on_change(at, window, cx);
                }
            })
        };
        picker_field(
            self.id,
            Face {
                icon: IconName::CalendarDays,
                shown: value.map(|at| {
                    format!("{} {}", show_date(at.date(), cx), show_time(at.time())).into()
                }),
                placeholder,
                size: self.size,
                disabled: false,
            },
            move |close, anchor, window, cx| {
                let day = value.map_or_else(
                    || today.unwrap_or_else(|| zoned_now().date()),
                    |at| at.date(),
                );
                let time = value.map_or(Time::midnight(), |at| at.time());
                let mut calendar = popped(&id, &state, (None, None, today), cx);
                if let Some(value) = value {
                    calendar = calendar.selected(value.date());
                }
                let (on_day, on_time) = (commit.clone(), commit);
                let columns = time_columns(
                    &id,
                    time,
                    step,
                    Rc::new(move |time, window, cx| on_time(day.to_datetime(time), window, cx)),
                    window,
                    cx,
                );
                let out = close.clone();
                float(
                    id.clone(),
                    anchor,
                    CALENDAR_ROWS,
                    surface((id.clone(), "popup"), cx)
                        .flex()
                        .on_mouse_down_out(move |_, window, cx| out(window, cx))
                        .child(calendar.on_escape(close).on_pick(move |date, window, cx| {
                            on_day(date.to_datetime(time), window, cx)
                        }))
                        .child(
                            div()
                                .border_l_1()
                                .border_color(cx.theme().colors.border)
                                .child(columns),
                        ),
                    window,
                    cx,
                )
            },
            window,
            cx,
        )
    }
}

/// Hours, minutes, and optionally seconds, each typed or stepped.
///
/// ```
/// use std::time::Duration;
///
/// use ely_core::forms::DurationPicker;
///
/// let timeout = DurationPicker::new("timeout", Duration::from_secs(90))
///     .seconds()
///     .on_change(|_duration, _, _| {});
/// ```
#[derive(IntoElement)]
pub struct DurationPicker {
    id: ElementId,
    value: Duration,
    seconds: bool,
    blank: bool,
    on_change: Option<OnDuration>,
}

impl DurationPicker {
    /// Fields under `id` for hours and minutes, holding `value`.
    pub fn new(id: impl Into<ElementId>, value: Duration) -> Self {
        Self {
            id: id.into(),
            value,
            seconds: false,
            blank: false,
            on_change: None,
        }
    }

    /// Adds a seconds field.
    pub fn seconds(mut self) -> Self {
        self.seconds = true;
        self
    }

    /// Shows empty fields, not `value`, as for a limit with no duration yet; a number typed in one runs `on_change`.
    pub fn blank(mut self) -> Self {
        self.blank = true;
        self
    }

    /// Runs with each new duration.
    pub fn on_change(
        mut self,
        handler: impl Fn(Duration, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

/// Whole hours, minutes and seconds in `total`.
pub(crate) fn parts(total: Duration) -> [u64; 3] {
    let secs = total.as_secs();
    [secs / 3600, secs / 60 % 60, secs % 60]
}

impl RenderOnce for DurationPicker {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let now = parts(self.value);
        let theme = cx.theme();
        let width = theme.control_height(ControlSize::Md) * 4.0;
        let units: &[(&str, f64)] = if self.seconds {
            &[("hours", 9999.0), ("minutes", 59.0), ("seconds", 59.0)]
        } else {
            &[("hours", 9999.0), ("minutes", 59.0)]
        };
        let fields: Vec<_> = units
            .iter()
            .enumerate()
            .map(|(ix, (key, max))| {
                let (id, on_change) = (self.id.clone(), self.on_change.clone());
                let field = NumberInput::new((self.id.clone(), *key), now[ix] as f64)
                    .range(0.0, *max)
                    .label(text(cx, &format!("duration.{key}"), &[]))
                    .suffix(div().child(text(cx, &format!("duration.{key}.unit"), &[])))
                    .on_change(move |value, window, cx| {
                        let mut next = now;
                        next[ix] = value as u64;
                        let total = Duration::from_secs(next[0] * 3600 + next[1] * 60 + next[2]);
                        crate::info!("duration picker {:?}: {:?}", id, total);
                        if let Some(on_change) = &on_change {
                            on_change(total, window, cx);
                        }
                    });
                div()
                    .w(width)
                    .child(if self.blank { field.blank("") } else { field })
            })
            .collect();
        div().flex().items_center().gap_2().children(fields)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use jiff::civil::time;

    use super::{nudged, parts};

    #[test]
    fn times_wrap_and_durations_split() {
        assert_eq!(nudged(time(23, 55, 0, 0), 10), time(0, 5, 0, 0));
        assert_eq!(nudged(time(0, 0, 0, 0), -5), time(23, 55, 0, 0));
        assert_eq!(
            parts(Duration::from_secs(3 * 3600 + 25 * 60 + 9)),
            [3, 25, 9]
        );
    }
}

crate::capable!(TimePicker: size, disabled, change(Time));
crate::capable!(DateTimePicker: size, change(DateTime));
crate::capable!(DurationPicker: change(Duration));
