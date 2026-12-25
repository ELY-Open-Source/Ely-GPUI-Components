use gpui::{
    AppContext as _, Context, Entity, IntoElement, KeyUpEvent, Keystroke, Modifiers, ParentElement,
    Render, SharedString, Styled, TestAppContext, VisualTestContext, Window, div, point, px,
};

use super::setup;
use crate::{
    forms::{
        Checkbox, Choice, Combobox, MultiSelect, RadioGroup, Rating, Select, Slider, TextInput,
    },
    motion,
    theme::{ActiveTheme, ControlSize, Theme},
};

fn abc(middle_off: bool) -> [Choice; 3] {
    let middle = Choice::new("b", "B");
    [
        Choice::new("a", "A"),
        if middle_off {
            middle.disabled()
        } else {
            middle
        },
        Choice::new("c", "C"),
    ]
}

struct Radios {
    chosen: SharedString,
}

fn release(key: &str, cx: &mut VisualTestContext) {
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse_with_os(
            key,
            crate::typography::keys::os(crate::theme::Platform::current()),
        )
        .unwrap(),
    });
}

impl Render for Radios {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        RadioGroup::new("radios", abc(true))
            .selected(self.chosen.clone())
            .on_change(move |value, _, cx| {
                view.update(cx, |view, cx| {
                    view.chosen = value.clone();
                    cx.notify();
                })
            })
    }
}

#[gpui::test]
fn radio_arrows_skip_disabled_choices_and_wrap(cx: &mut TestAppContext) {
    setup(cx);
    let (view, cx) = cx.add_window_view(|_, _| Radios { chosen: "a".into() });
    cx.update(|window, cx| window.focus_next(cx));
    cx.simulate_keystrokes("down");
    assert_eq!(view.read_with(cx, |view, _| view.chosen.clone()), "c");
    cx.simulate_keystrokes("down");
    assert_eq!(view.read_with(cx, |view, _| view.chosen.clone()), "a");
}

struct Picker {
    chosen: SharedString,
}

impl Render for Picker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        div().size_full().child(
            Select::new("select", abc(false))
                .selected(self.chosen.clone())
                .on_change(move |value, _, cx| {
                    view.update(cx, |view, cx| {
                        view.chosen = value.clone();
                        cx.notify();
                    })
                }),
        )
    }
}

#[gpui::test]
fn select_opens_moves_and_picks_from_the_keyboard(cx: &mut TestAppContext) {
    setup(cx);
    let (view, cx) = cx.add_window_view(|_, _| Picker { chosen: "a".into() });
    cx.update(|window, cx| window.focus_next(cx));
    cx.simulate_keystrokes("down down enter");
    assert_eq!(view.read_with(cx, |view, _| view.chosen.clone()), "b");
}

/// Which list of thirty rows a test opens.
#[derive(Clone, Copy)]
enum Kind {
    Select,
    Combobox,
    Multi,
}

/// A list of thirty rows with r25 chosen, low in the window, and what each press picked.
struct Long {
    kind: Kind,
    field: Entity<TextInput>,
    picks: Vec<String>,
}

impl Render for Long {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = (0..30).map(|ix| Choice::new(format!("r{ix:02}"), format!("Row {ix:02}")));
        let view = cx.entity();
        let note = move |pick: String, cx: &mut gpui::App| {
            view.update(cx, |view, cx| {
                view.picks.push(pick);
                cx.notify();
            })
        };
        let list = match self.kind {
            Kind::Select => Select::new("long", rows)
                .selected("r25")
                .on_change(move |value, _, cx| note(value.to_string(), cx))
                .into_any_element(),
            Kind::Combobox => Combobox::new("long", &self.field, rows)
                .selected("r25")
                .on_change(move |value, _, cx| note(value.to_string(), cx))
                .into_any_element(),
            Kind::Multi => MultiSelect::new("long", rows)
                .selected([SharedString::from("r25")])
                .on_change(move |next, _, cx| note(next.join(","), cx))
                .into_any_element(),
        };
        div().pt(px(200.0)).w(px(240.0)).child(list)
    }
}

/// Opens the list with a press on its field, then presses the row at its foot.
fn press_the_foot(kind: Kind, cx: &mut TestAppContext) -> Vec<String> {
    setup(cx);
    cx.update(|cx| Theme::update(cx, |theme| theme.reduced_motion = true));
    let (view, cx) = cx.add_window_view(|window, cx| Long {
        kind,
        field: cx.new(|cx| TextInput::new(window, cx)),
        picks: Vec::new(),
    });
    cx.update(|window, _| window.activate_window());
    let (trigger, list) = cx.update(|window, cx| {
        let theme = cx.theme();
        (
            theme
                .control_height(ControlSize::Md)
                .to_pixels(window.rem_size()),
            theme.list_max_height().to_pixels(window.rem_size()),
        )
    });
    let field = point(px(40.0), px(200.0) + trigger / 2.0);
    cx.simulate_mouse_move(field, None, Modifiers::none());
    cx.simulate_click(field, Modifiers::none());
    frames(cx);
    let foot = point(
        px(40.0),
        px(200.0) + trigger + motion::NUDGE + list - px(8.0),
    );
    cx.simulate_mouse_move(foot, None, Modifiers::none());
    cx.simulate_click(foot, Modifiers::none());
    frames(cx);
    view.read_with(cx, |view, _| view.picks.clone())
}

#[gpui::test]
fn a_long_select_opens_with_its_choice_in_view(cx: &mut TestAppContext) {
    assert_eq!(press_the_foot(Kind::Select, cx), ["r25"]);
}

#[gpui::test]
fn a_long_combobox_opens_with_its_choice_in_view(cx: &mut TestAppContext) {
    assert_eq!(press_the_foot(Kind::Combobox, cx), ["r25"]);
}

#[gpui::test]
fn a_long_multi_select_opens_with_its_first_choice_in_view(cx: &mut TestAppContext) {
    assert_eq!(
        press_the_foot(Kind::Multi, cx),
        [""],
        "the press unticks r25"
    );
}

/// Frames 2ms apart, past reduced motion's 1ms entrances.
fn frames(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        std::thread::sleep(std::time::Duration::from_millis(2));
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(2));
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
}

struct Level {
    value: f64,
}

impl Render for Level {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        Slider::new("level", self.value).on_change(move |value, _, cx| {
            view.update(cx, |view, cx| {
                view.value = value;
                cx.notify();
            })
        })
    }
}

#[gpui::test]
fn slider_keys_step_jump_and_reach_the_end(cx: &mut TestAppContext) {
    setup(cx);
    let (view, cx) = cx.add_window_view(|_, _| Level { value: 10.0 });
    cx.update(|window, cx| window.focus_next(cx));
    cx.simulate_keystrokes("right pageup");
    assert_eq!(view.read_with(cx, |view, _| view.value), 21.0);
    cx.simulate_keystrokes("end");
    assert_eq!(view.read_with(cx, |view, _| view.value), 100.0);
}

struct Agree {
    on: bool,
}

impl Render for Agree {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        Checkbox::new("agree", self.on)
            .label("Agree")
            .on_change(move |on, _, cx| {
                view.update(cx, |view, cx| {
                    view.on = on;
                    cx.notify();
                })
            })
    }
}

#[gpui::test]
fn space_toggles_a_focused_checkbox(cx: &mut TestAppContext) {
    setup(cx);
    let (view, cx) = cx.add_window_view(|_, _| Agree { on: false });
    cx.update(|window, cx| window.focus_next(cx));
    cx.simulate_keystrokes("space");
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse("space").unwrap(),
    });
    assert!(view.read_with(cx, |view, _| view.on));
}

#[gpui::test]
fn a_disabled_choice_still_leaves_the_group_reachable(cx: &mut TestAppContext) {
    setup(cx);
    let (view, cx) = cx.add_window_view(|_, _| Radios { chosen: "b".into() });
    cx.update(|window, cx| window.focus_next(cx));
    cx.simulate_keystrokes("down");
    assert_eq!(view.read_with(cx, |view, _| view.chosen.clone()), "c");
}

struct Several {
    chosen: Vec<SharedString>,
}

impl Render for Several {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        MultiSelect::new("several", abc(false))
            .selected(self.chosen.clone())
            .on_change(move |next, _, cx| {
                view.update(cx, |view, cx| {
                    view.chosen = next.to_vec();
                    cx.notify();
                })
            })
    }
}

#[gpui::test]
fn a_full_enter_press_opens_a_multi_select_and_keeps_it_open(cx: &mut TestAppContext) {
    setup(cx);
    let (view, cx) = cx.add_window_view(|_, _| Several { chosen: Vec::new() });
    cx.update(|window, cx| window.focus_next(cx));
    cx.simulate_keystrokes("enter");
    release("enter", cx);
    cx.simulate_keystrokes("enter");
    assert_eq!(view.read_with(cx, |view, _| view.chosen.clone()), ["a"]);
}

struct Typed {
    state: Entity<TextInput>,
    chosen: Option<SharedString>,
    opened: usize,
}

impl Render for Typed {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (view, opening) = (cx.entity(), cx.entity());
        let mut combo = Combobox::new(
            "typed",
            &self.state,
            [
                Choice::new("a", "A").disabled(),
                Choice::new("b", "B"),
                Choice::new("c", "C"),
            ],
        )
        .on_change(move |value, _, cx| {
            view.update(cx, |view, cx| {
                view.chosen = Some(value.clone());
                cx.notify();
            })
        })
        .on_open(move |cx| opening.update(cx, |view, _| view.opened += 1));
        if let Some(value) = self.chosen.clone() {
            combo = combo.selected(value);
        }
        combo
    }
}

fn typed<'a>(
    chosen: Option<&str>,
    cx: &'a mut TestAppContext,
) -> (Entity<Typed>, &'a mut VisualTestContext) {
    setup(cx);
    let chosen = chosen.map(|value| SharedString::from(value.to_string()));
    cx.add_window_view(move |window, cx| Typed {
        state: cx.new(|cx| TextInput::new(window, cx)),
        chosen,
        opened: 0,
    })
}

#[gpui::test]
fn a_combobox_says_each_time_its_list_opens(cx: &mut TestAppContext) {
    let (view, cx) = typed(None, cx);
    let opened = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        view.read_with(cx, |view, _| view.opened)
    };
    cx.update(|window, cx| window.focus_next(cx));
    assert_eq!(opened(cx), 1, "focus opens it");
    cx.simulate_keystrokes("escape");
    assert_eq!(opened(cx), 1, "Escape closes it");
    cx.simulate_keystrokes("down");
    assert_eq!(opened(cx), 2, "Down opens it again, focus kept");
    cx.simulate_keystrokes("escape b");
    assert_eq!(opened(cx), 3, "typing opens it again");
    cx.simulate_keystrokes("escape z");
    assert_eq!(opened(cx), 4, "typing what matches nothing asks too");
}

#[gpui::test]
fn enter_in_a_combobox_skips_a_disabled_first_row(cx: &mut TestAppContext) {
    let (view, cx) = typed(None, cx);
    cx.update(|window, cx| window.focus_next(cx));
    cx.simulate_keystrokes("enter");
    assert_eq!(
        view.read_with(cx, |view, _| view.chosen.clone()),
        Some("b".into())
    );
}

#[gpui::test]
fn a_combobox_shows_the_value_its_owner_sets(cx: &mut TestAppContext) {
    let (view, cx) = typed(Some("b"), cx);
    let state = view.read_with(cx, |view, _| view.state.clone());
    assert_eq!(
        state.read_with(cx, |input, _| input.text().to_string()),
        "B"
    );
    view.update(cx, |view, cx| {
        view.chosen = Some("c".into());
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(
        state.read_with(cx, |input, _| input.text().to_string()),
        "C"
    );
}

/// A combobox of fonts named in two languages.
struct Fonts {
    state: Entity<TextInput>,
    rows: Vec<Choice>,
    chosen: SharedString,
    free: bool,
    picked: Option<SharedString>,
}

impl Render for Fonts {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let combo = Combobox::new("fonts", &self.state, self.rows.clone())
            .selected(self.chosen.clone())
            .on_change(move |value, _, cx| {
                view.update(cx, |view, _| view.picked = Some(value.clone()));
            });
        if self.free { combo.free() } else { combo }
    }
}

/// The row drawn highlighted.
fn lit(view: &Entity<Fonts>, cx: &mut VisualTestContext) -> Option<Choice> {
    let rows = view.read_with(cx, |view, _| view.rows.clone());
    rows.into_iter().find(|row| {
        let name = format!("lit-{}-{}", row.value, row.label);
        cx.debug_bounds(Box::leak(name.into_boxed_str())).is_some()
    })
}

/// The rows by their English names, or with their Chinese ones too.
fn fonts(named: bool) -> Vec<Choice> {
    [
        ("NSimSun", "新宋体"),
        ("Arial", ""),
        ("SimSun", "宋体"),
        ("SimSun-ExtB", ""),
    ]
    .map(|(name, chinese)| match named && !chinese.is_empty() {
        true => Choice::new(name, chinese).note(name),
        false => Choice::new(name, name),
    })
    .to_vec()
}

/// Types `text` over the field, does `then` and presses Enter, which picks the row drawn highlighted.
fn searched(
    chosen: &'static str,
    rows: Vec<Choice>,
    text: &str,
    then: impl FnOnce(&Entity<Fonts>, &mut VisualTestContext),
    cx: &mut TestAppContext,
) -> Option<SharedString> {
    setup(cx);
    let (view, cx) = cx.add_window_view(|window, cx| Fonts {
        state: cx.new(|cx| TextInput::new(window, cx)),
        rows,
        chosen: chosen.into(),
        free: false,
        picked: None,
    });
    cx.update(|window, cx| window.focus_next(cx));
    cx.simulate_keystrokes("secondary-a");
    cx.simulate_input(text);
    cx.run_until_parked();
    then(&view, cx);
    let row = lit(&view, cx).expect("a row is highlighted");
    // An earlier pick is no proof of this one.
    view.update(cx, |view, _| view.picked = None);
    cx.simulate_keystrokes("enter");
    let (picked, text) = view.read_with(cx, |view, cx| {
        (view.picked.clone(), view.state.read(cx).text().to_string())
    });
    assert_eq!(
        (picked.as_ref(), text.as_str()),
        (Some(&row.value), row.label.as_ref())
    );
    picked
}

#[gpui::test]
fn a_search_picks_the_row_it_names_whatever_was_chosen(cx: &mut TestAppContext) {
    for chosen in ["NSimSun", "Arial", "SimSun", "SimSun-ExtB"] {
        for (text, wanted) in [
            ("宋体", "SimSun"),
            ("simsun", "SimSun"),
            ("新宋体", "NSimSun"),
            ("SimSun-", "SimSun-ExtB"),
        ] {
            let picked = searched(chosen, fonts(true), text, |_, _| {}, cx);
            assert_eq!(picked, Some(wanted.into()), "{text} from {chosen}");
        }
    }
}

#[gpui::test]
fn a_search_finds_its_row_once_the_names_come(cx: &mut TestAppContext) {
    for chosen in ["NSimSun", "Arial"] {
        let named = |view: &Entity<Fonts>, cx: &mut VisualTestContext| {
            view.update(cx, |view, cx| {
                view.rows = fonts(true);
                cx.notify();
            });
            cx.run_until_parked();
        };
        let picked = searched(chosen, fonts(false), "宋体", named, cx);
        assert_eq!(picked, Some("SimSun".into()), "from {chosen}");
    }
}

#[gpui::test]
fn a_better_row_that_comes_later_is_the_one_picked(cx: &mut TestAppContext) {
    let mut few = fonts(true);
    few.remove(2);
    let named = |view: &Entity<Fonts>, cx: &mut VisualTestContext| {
        view.update(cx, |view, cx| {
            view.rows = fonts(true);
            cx.notify();
        });
        cx.run_until_parked();
    };
    let picked = searched("Arial", few, "宋体", named, cx);
    assert_eq!(picked, Some("SimSun".into()));
}

#[gpui::test]
fn no_search_and_no_choice_picks_the_first_row(cx: &mut TestAppContext) {
    let rows = || vec![Choice::new("a", "Arial"), Choice::new("b", "B (Beta)")];
    for text in ["", " "] {
        let picked = searched("", rows(), text, |_, _| {}, cx);
        assert_eq!(picked, Some("a".into()), "{text:?}");
    }
}

#[gpui::test]
fn a_row_moved_to_stays_the_one_picked_as_rows_come(cx: &mut TestAppContext) {
    let moved = |view: &Entity<Fonts>, cx: &mut VisualTestContext| {
        cx.simulate_keystrokes("down");
        view.update(cx, |view, cx| {
            view.rows.insert(0, Choice::new("SimSun-A", "SimSun-A"));
            cx.notify();
        });
        cx.run_until_parked();
    };
    let picked = searched("Arial", fonts(true), "simsun", moved, cx);
    assert_eq!(picked, Some("SimSun-ExtB".into()));
}

/// What happens to an open list between the search and Enter.
enum Turn {
    Keys(&'static str),
    Paste(&'static str),
    /// A click on the first row, which the owner takes.
    Click,
    Rows(Vec<Choice>),
}

#[gpui::test]
fn the_highlight_is_the_users_only_once_they_move_it(cx: &mut TestAppContext) {
    use Turn::{Click, Keys, Paste, Rows};
    let all = || fonts(true);
    let off = |name: &str| {
        let rows = all().into_iter();
        rows.map(|row| {
            if row.value == name {
                row.disabled()
            } else {
                row
            }
        })
        .collect::<Vec<_>>()
    };
    let only = |rows: Vec<Choice>| rows[..1].to_vec();
    let sized = |labels: &[&'static str]| -> Vec<Choice> {
        let row =
            |label: &&'static str| Choice::new(if *label == "A0" { "y" } else { "x" }, *label);
        labels.iter().map(row).collect()
    };
    let cases = [
        // The text changes.
        (
            "SimSun",
            all(),
            "宋",
            vec![Keys("secondary-a backspace up up"), Paste("宋体")],
            "宋体",
        ),
        (
            "SimSun",
            all(),
            "simsun",
            vec![Keys("down secondary-a backspace")],
            "宋体",
        ),
        (
            "Arial",
            all(),
            "simsun",
            vec![Keys("down backspace")],
            "新宋体",
        ),
        // The list shuts.
        (
            "Arial",
            all(),
            "simsun",
            vec![Keys("down escape down")],
            "宋体",
        ),
        (
            "Arial",
            all(),
            "simsun",
            vec![Keys("down"), Click, Keys("down")],
            "新宋体",
        ),
        (
            "Arial",
            all(),
            "simsun",
            vec![Keys("down"), Rows(vec![]), Rows(all())],
            "宋体",
        ),
        // The rows change under it.
        (
            "Arial",
            fonts(false),
            "simsun",
            vec![Keys("up"), Rows(all())],
            "新宋体",
        ),
        (
            "Arial",
            all(),
            "simsun",
            vec![Keys("down"), Rows(off("SimSun-ExtB")), Rows(all())],
            "宋体",
        ),
        (
            "",
            sized(&["A1", "A2"]),
            "A",
            vec![Keys("down"), Rows(sized(&["A0", "A1", "A2"]))],
            "A2",
        ),
        (
            "",
            sized(&["A1", "A2"]),
            "A",
            vec![Keys("down"), Rows(sized(&["A0", "A1"]))],
            "A1",
        ),
        // The keys found no other row.
        (
            "Arial",
            only(off("NSimSun")),
            "宋体",
            vec![Keys("down"), Rows(all())],
            "宋体",
        ),
        (
            "Arial",
            only(all()),
            "宋体",
            vec![Keys("down"), Rows(all())],
            "宋体",
        ),
    ];
    for (case, (chosen, rows, text, turns, wanted)) in cases.into_iter().enumerate() {
        for free in [false, true] {
            let (rows, turns) = (rows.clone(), &turns);
            let then = |view: &Entity<Fonts>, cx: &mut VisualTestContext| {
                let set = |cx: &mut VisualTestContext, change: &dyn Fn(&mut Fonts)| {
                    view.update(cx, |view, cx| {
                        change(view);
                        cx.notify();
                    });
                    cx.run_until_parked();
                };
                set(cx, &|view| view.free = free);
                for turn in turns {
                    match turn {
                        Keys(keys) => cx.simulate_keystrokes(keys),
                        Paste(text) => {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                text.to_string(),
                            ));
                            cx.simulate_keystrokes("secondary-v");
                        }
                        Click => {
                            let list = cx.debug_bounds("option-list").expect("the list is open");
                            let first = list.origin + point(px(20.0), px(16.0));
                            cx.simulate_click(first, Modifiers::none());
                            set(cx, &|view| {
                                view.chosen = view.picked.clone().expect("a pick")
                            });
                        }
                        Rows(rows) => set(cx, &|view| view.rows = rows.clone()),
                    }
                    cx.run_until_parked();
                }
                let label = lit(view, cx).map(|row| row.label);
                assert_eq!(label, Some(wanted.into()), "case {case}, free {free}");
            };
            searched(chosen, rows, text, then, cx);
        }
    }
}

/// A combobox whose owner renames, drops and chooses rows.
struct Renamed {
    state: Entity<TextInput>,
    /// Row `a`'s label; none drops the row.
    label: Option<SharedString>,
    chosen: SharedString,
    free: bool,
    picked: Option<SharedString>,
    opened: usize,
}

impl Render for Renamed {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (view, opening) = (cx.entity(), cx.entity());
        let row = self.label.clone().map(|label| Choice::new("a", label));
        let rows = row.into_iter().chain([Choice::new("b", "beta")]);
        let combo = Combobox::new("renamed", &self.state, rows)
            .selected(self.chosen.clone())
            .on_change(move |value, _, cx| {
                view.update(cx, |view, _| view.picked = Some(value.clone()));
            })
            .on_open(move |cx| opening.update(cx, |view, _| view.opened += 1));
        if self.free { combo.free() } else { combo }
    }
}

type Shown<'a> = (Entity<Renamed>, &'a mut VisualTestContext);

/// Row `a`, labelled `label`, is chosen and the field is not focused.
fn renamed<'a>(label: Option<&'static str>, free: bool, cx: &'a mut TestAppContext) -> Shown<'a> {
    setup(cx);
    let shown = cx.add_window_view(|window, cx| Renamed {
        state: cx.new(|cx| TextInput::new(window, cx)),
        label: label.map(Into::into),
        chosen: "a".into(),
        free,
        picked: None,
        opened: 0,
    });
    // Only an active window reports a blur.
    shown.1.update(|window, _| window.activate_window());
    shown.1.run_until_parked();
    shown
}

fn set((view, cx): &mut Shown, change: impl FnOnce(&mut Renamed)) {
    view.update(*cx, |view, cx| {
        change(view);
        cx.notify();
    });
    cx.run_until_parked();
}

fn label(shown: &mut Shown, label: &'static str) {
    set(shown, |view| view.label = Some(label.into()));
}

/// Focuses the field, then draws a frame after each key.
fn focus((_, cx): &mut Shown, keys: &[&str]) {
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    for key in keys {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
    }
}

fn blur((_, cx): &mut Shown) {
    cx.update(|window, cx| window.blur(cx));
    cx.run_until_parked();
}

fn text_of((view, cx): &mut Shown) -> String {
    view.read_with(*cx, |view, cx| view.state.read(cx).text().to_string())
}

fn picked((view, cx): &mut Shown) -> Option<SharedString> {
    view.read_with(*cx, |view, _| view.picked.clone())
}

#[gpui::test]
fn an_untouched_field_follows_its_rows_new_label(cx: &mut TestAppContext) {
    for free in [false, true] {
        let mut shown = renamed(Some("old"), free, cx);
        assert_eq!(text_of(&mut shown), "old");
        label(&mut shown, "new");
        assert_eq!(text_of(&mut shown), "new", "free {free}");
        focus(&mut shown, &[]);
        label(&mut shown, "last");
        assert_eq!(text_of(&mut shown), "new", "focused, free {free}");
        blur(&mut shown);
        assert_eq!(text_of(&mut shown), "last", "blurred, free {free}");
    }
}

#[gpui::test]
fn a_rename_filters_no_open_list(cx: &mut TestAppContext) {
    for free in [false, true] {
        let mut shown = renamed(Some("old"), free, cx);
        focus(&mut shown, &[]);
        label(&mut shown, "new");
        shown.1.simulate_keystrokes("down enter");
        assert_eq!(picked(&mut shown), Some("b".into()), "free {free}");
    }
}

#[gpui::test]
fn a_row_picked_again_and_renamed_again_is_still_followed(cx: &mut TestAppContext) {
    for free in [false, true] {
        let mut shown = renamed(Some("old"), free, cx);
        focus(&mut shown, &[]);
        label(&mut shown, "new");
        shown.1.simulate_keystrokes("enter");
        assert_eq!(picked(&mut shown), Some("a".into()));
        assert_eq!(text_of(&mut shown), "new");
        label(&mut shown, "last");
        shown.1.simulate_keystrokes("down down enter");
        assert_eq!(picked(&mut shown), Some("b".into()), "free {free}");
        let mut shown = renamed(Some("old"), free, cx);
        focus(&mut shown, &[]);
        label(&mut shown, "new");
        shown.1.simulate_keystrokes("enter");
        label(&mut shown, "last");
        blur(&mut shown);
        assert_eq!(text_of(&mut shown), "last", "free {free}");
    }
}

#[gpui::test]
fn typed_text_outlives_renames_to_and_from_it(cx: &mut TestAppContext) {
    for typed in [&["m", "i", "d"], &["o", "l", "d"]] {
        let mut shown = renamed(Some("old"), true, cx);
        focus(&mut shown, &["secondary-a"]);
        for key in typed {
            shown.1.simulate_keystrokes(key);
            shown.1.run_until_parked();
        }
        blur(&mut shown);
        label(&mut shown, "mid");
        label(&mut shown, "last");
        assert_eq!(text_of(&mut shown), typed.concat());
    }
}

#[gpui::test]
fn a_pick_its_owner_takes_late_or_never_is_not_undone(cx: &mut TestAppContext) {
    let mut shown = renamed(Some("old"), true, cx);
    focus(&mut shown, &["down", "enter"]);
    blur(&mut shown);
    assert_eq!(text_of(&mut shown), "beta", "free, not taken yet");
    label(&mut shown, "new");
    assert_eq!(text_of(&mut shown), "beta", "free, not taken");
    let mut shown = renamed(Some("beta"), true, cx);
    focus(&mut shown, &["down", "enter"]);
    assert_eq!(picked(&mut shown), Some("b".into()));
    blur(&mut shown);
    label(&mut shown, "new");
    assert_eq!(text_of(&mut shown), "beta", "free, labelled alike");
    let mut shown = renamed(Some("old"), false, cx);
    focus(&mut shown, &["down", "enter"]);
    assert_eq!(text_of(&mut shown), "beta");
    blur(&mut shown);
    assert_eq!(text_of(&mut shown), "old", "not taken");
    set(&mut shown, |view| view.chosen = "b".into());
    assert_eq!(text_of(&mut shown), "beta", "taken late");
}

#[gpui::test]
fn a_row_that_comes_late_fills_only_a_field_that_is_not_free(cx: &mut TestAppContext) {
    for (free, text) in [(false, "old"), (true, "")] {
        let mut shown = renamed(None, free, cx);
        assert_eq!(text_of(&mut shown), "");
        label(&mut shown, "old");
        assert_eq!(text_of(&mut shown), text, "free {free}");
    }
}

#[gpui::test]
fn another_choice_leaves_a_focused_fields_text(cx: &mut TestAppContext) {
    for (free, text) in [(false, "beta"), (true, "old")] {
        let mut shown = renamed(Some("old"), free, cx);
        focus(&mut shown, &[]);
        set(&mut shown, |view| view.chosen = "b".into());
        assert_eq!(text_of(&mut shown), "old", "focused, free {free}");
        blur(&mut shown);
        assert_eq!(text_of(&mut shown), text, "blurred, free {free}");
    }
}

#[gpui::test]
fn a_new_label_keeps_the_text_selected_for_typing_over(cx: &mut TestAppContext) {
    let mut shown = renamed(Some("old"), false, cx);
    focus(&mut shown, &["secondary-a"]);
    label(&mut shown, "new");
    shown.1.simulate_keystrokes("z");
    assert_eq!(text_of(&mut shown), "z");
}

#[gpui::test]
fn a_new_label_opens_no_list_escape_closed(cx: &mut TestAppContext) {
    let mut shown = renamed(Some("old"), false, cx);
    focus(&mut shown, &["escape"]);
    let opened = |(view, cx): &mut Shown| view.read_with(*cx, |view, _| view.opened);
    let before = opened(&mut shown);
    label(&mut shown, "new");
    assert_eq!(opened(&mut shown), before);
    assert!(shown.1.debug_bounds("option-list").is_none(), "still shut");
}

struct Stars {
    value: u8,
    disabled: bool,
}

impl Render for Stars {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        Rating::new("stars", self.value)
            .disabled(self.disabled)
            .on_change(move |value, _, cx| {
                view.update(cx, |view, cx| {
                    view.value = value;
                    cx.notify();
                })
            })
    }
}

#[gpui::test]
fn a_disabled_rating_ignores_the_arrows(cx: &mut TestAppContext) {
    setup(cx);
    let (view, cx) = cx.add_window_view(|_, _| Stars {
        value: 2,
        disabled: false,
    });
    cx.update(|window, cx| window.focus_next(cx));
    view.update(cx, |view, cx| {
        view.disabled = true;
        cx.notify();
    });
    cx.simulate_keystrokes("right");
    assert_eq!(view.read_with(cx, |view, _| view.value), 2);
}

struct Free {
    state: Entity<TextInput>,
}

impl Render for Free {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Combobox::new("free", &self.state, abc(false)).free()
    }
}

#[gpui::test]
fn a_free_combobox_keeps_the_text_it_mounts_with(cx: &mut TestAppContext) {
    setup(cx);
    let (view, cx) = cx.add_window_view(|window, cx| Free {
        state: cx.new(|cx| {
            let mut input = TextInput::new(window, cx);
            input.set_text("custom label", cx);
            input
        }),
    });
    let state = view.read_with(cx, |view, _| view.state.clone());
    assert_eq!(
        state.read_with(cx, |input, _| input.text().to_string()),
        "custom label"
    );
}

/// A select with nothing to pick, open or shut.
struct Empty(bool);

impl Render for Empty {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(
            Select::new("empty", [])
                .placeholder("Nothing yet")
                .disabled(self.0),
        )
    }
}

#[gpui::test]
fn a_shut_select_may_be_empty(cx: &mut TestAppContext) {
    setup(cx);
    let (_, cx) = cx.add_window_view(|_, _| Empty(true));
    cx.run_until_parked();
    cx.update(|window, cx| window.focus_next(cx));
    assert!(cx.update(|window, cx| window.focused(cx).is_none()));
}

#[gpui::test]
#[should_panic(expected = "has no choices")]
fn an_open_select_with_nothing_to_pick_fails(cx: &mut TestAppContext) {
    setup(cx);
    cx.add_window_view(|_, _| Empty(false));
}

/// A select whose one choice runs long.
struct Named;

impl Render for Named {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let long = Choice::new("long", "A very long microphone name that runs past the box");
        div()
            .w(px(200.0))
            .child(Select::new("long", [long, Choice::new("b", "B")]))
    }
}

#[gpui::test]
fn a_long_choice_keeps_its_list_inside_the_window(cx: &mut TestAppContext) {
    setup(cx);
    let (_, cx) = cx.add_window_view(|_, _| Named);
    cx.simulate_resize(gpui::size(px(280.0), px(600.0)));
    cx.run_until_parked();
    cx.update(|window, cx| window.focus_next(cx));
    cx.simulate_keystrokes("enter");
    release("enter", cx);
    cx.run_until_parked();
    let list = cx.debug_bounds("option-list").expect("the list opens");
    assert!(
        list.left() >= px(0.0) && list.right() <= px(280.0),
        "{list:?}"
    );
}

/// A free size field that steps by one and keeps each value it sends.
struct Stepped {
    field: Entity<TextInput>,
    sent: Vec<String>,
}

impl Render for Stepped {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let sizes = ["10", "12"].map(|size| Choice::new(size, size));
        let combobox = Combobox::new("size", &self.field, sizes)
            .free()
            .selected("10")
            .steps(|text, by| {
                let size = text.trim().parse::<i32>().ok()? + i32::from(by);
                Some(SharedString::from(size.to_string()))
            })
            .on_change(move |value, _, cx| {
                view.update(cx, |view, cx| {
                    view.sent.push(value.to_string());
                    cx.notify();
                })
            });
        div().pt(px(200.0)).w(px(240.0)).child(combobox)
    }
}

#[gpui::test]
fn the_arrows_and_keys_step_a_combobox(cx: &mut TestAppContext) {
    setup(cx);
    cx.update(|cx| Theme::update(cx, |theme| theme.reduced_motion = true));
    let (view, cx) = cx.add_window_view(|window, cx| Stepped {
        field: cx.new(|cx| TextInput::new(window, cx)),
        sent: Vec::new(),
    });
    cx.update(|window, _| window.activate_window());
    frames(cx);
    for half in [
        "combobox-step-up",
        "combobox-step-down",
        "combobox-step-down",
    ] {
        let at = cx
            .debug_bounds(half)
            .unwrap_or_else(|| panic!("{half} is drawn"))
            .center();
        cx.simulate_mouse_move(at, None, Modifiers::none());
        cx.simulate_click(at, Modifiers::none());
        frames(cx);
    }
    assert_eq!(
        view.read_with(cx, |view, _| view.sent.clone()),
        ["11", "10", "9"]
    );
    let field = view.read_with(cx, |view, _| view.field.clone());
    let focus = field.read_with(cx, |field, _| field.focus().clone());
    cx.update(|window, cx| focus.focus(window, cx));
    frames(cx);
    cx.simulate_keystrokes("up up down");
    frames(cx);
    assert_eq!(
        view.read_with(cx, |view, _| view.sent.clone()),
        ["11", "10", "9", "10", "11", "10"]
    );
    assert_eq!(
        field.read_with(cx, |field, _| field.text().to_string()),
        "10"
    );
}
