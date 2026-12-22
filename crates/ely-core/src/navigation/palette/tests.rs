use std::ops::Range;

use gpui::{
    Context, FocusHandle, IntoElement, KeyBinding, KeyUpEvent, Keystroke, ParentElement, Render,
    SharedString, TestAppContext, VisualTestContext, Window, prelude::*,
};

use super::{Command, CommandPalette, Fit, QuickOpen, QuickSwitcher, SearchPalette, fuzzy};
use crate::{
    buttons::Button,
    forms::Choice,
    primitives::{FocusNext, FocusScope},
    theme::Theme,
};

fn setup(cx: &mut TestAppContext) {
    cx.update(|cx| {
        Theme::init(cx);
        crate::forms::bind_keys(cx);
        cx.bind_keys([KeyBinding::new("tab", FocusNext, None)]);
    });
}

fn settle(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

/// Presses and releases `key`, with a frame in between as on a real keyboard.
fn press(key: &str, cx: &mut VisualTestContext) {
    cx.simulate_keystrokes(key);
    settle(cx);
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse_with_os(
            key,
            crate::typography::keys::os(crate::theme::Platform::current()),
        )
        .expect("a key"),
    });
    settle(cx);
}

#[test]
fn a_command_keeps_every_chord_that_runs_it() {
    let paste = Command::new("paste", "Paste")
        .keys("ctrl-shift-v")
        .keys("ctrl-v")
        .keys("shift-insert");
    assert_eq!(paste.keys, ["ctrl-shift-v", "ctrl-v", "shift-insert"]);
    assert!(Command::new("zoom", "Zoom in").keys.is_empty());
}

#[test]
fn fuzzy_finds_letters_in_order_and_ranks_word_starts() {
    let found = fuzzy("tsb", "Toggle sidebar").expect("a fit");
    assert_eq!(found.hits, [0..1, 7..8, 11..12]);
    assert_eq!(
        fuzzy("", "anything"),
        Some(Fit {
            score: 0,
            hits: Vec::new()
        })
    );
    assert!(fuzzy("xyz", "Toggle").is_none());
    let score = |query, text| fuzzy(query, text).expect("a fit").score;
    assert!(score("os", "Open settings") > score("os", "Close tab"));
    assert!(score("set", "Settings") > score("set", "Reset"));
    assert_eq!(
        fuzzy("ÉL", "Élan").expect("a fit").hits,
        [Range { start: 0, end: 3 }]
    );
    assert_eq!(
        fuzzy("gtl", "GoToLine").expect("a fit").hits,
        [0..1, 2..3, 4..5]
    );
}

/// Opens one palette at a time and records what it handed back.
struct Host {
    root: FocusHandle,
    open: bool,
    got: Option<SharedString>,
    kind: Kind,
}

#[derive(Clone, Copy)]
enum Kind {
    Commands,
    Files,
    Switcher,
    Search,
    Disabled,
}

fn results(query: &str) -> Vec<(SharedString, Vec<Choice>)> {
    let all = [
        Choice::new("tokens", "Theme and tokens").note("Colors come from the theme"),
        Choice::new("motion", "Motion").note("Springs stay in animators"),
    ];
    let hits = all
        .into_iter()
        .filter(|found| query.is_empty() || found.label.to_lowercase().contains(query))
        .collect();
    vec![("Guides".into(), hits)]
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (view, close, opener) = (cx.entity(), cx.entity(), cx.entity());
        let close = move |_: &mut Window, cx: &mut gpui::App| {
            close.update(cx, |host, cx| {
                host.open = false;
                cx.notify();
            })
        };
        let got = move |value: &SharedString, _: &mut Window, cx: &mut gpui::App| {
            let value = value.clone();
            view.update(cx, |host, _| host.got = Some(value));
        };
        let palette = match self.kind {
            Kind::Commands => CommandPalette::new("commands", close)
                .group(
                    "View",
                    [
                        Command::new("sidebar", "Toggle sidebar").keys("secondary-b"),
                        Command::new("zoom", "Zoom in"),
                    ],
                )
                .group(
                    "Theme",
                    [
                        Command::new("dark", "Dark theme"),
                        Command::new("light", "Light theme"),
                    ],
                )
                .recent(["dark", "retired"])
                .on_run(got)
                .into_any_element(),
            Kind::Files => QuickOpen::new(
                "files",
                ["src/lib.rs", "src/navigation/menu.rs", "src/menus/mod.rs"],
                close,
            )
            .on_open(got)
            .into_any_element(),
            Kind::Switcher => QuickSwitcher::new(
                "switcher",
                ["now", "before", "older"].map(|place| Choice::new(place, place)),
                close,
            )
            .on_switch(got)
            .into_any_element(),
            Kind::Search => SearchPalette::new("search", results, close)
                .on_open(got)
                .into_any_element(),
            Kind::Disabled => SearchPalette::new(
                "search",
                |_| vec![("Guides".into(), vec![Choice::new("old", "Old").disabled()])],
                close,
            )
            .into_any_element(),
        };
        FocusScope::new(&self.root)
            .size_full()
            .child(Button::new("opener", "Open").on_click(move |_, _, cx| {
                opener.update(cx, |host, cx| {
                    host.open = true;
                    cx.notify();
                })
            }))
            .when(self.open, |host| host.child(palette))
    }
}

fn host(kind: Kind, cx: &mut TestAppContext) -> (gpui::Entity<Host>, &mut VisualTestContext) {
    setup(cx);
    let (view, cx) = cx.add_window_view(move |_, cx| Host {
        root: cx.focus_handle(),
        open: true,
        got: None,
        kind,
    });
    settle(cx);
    (view, cx)
}

fn got(view: &gpui::Entity<Host>, cx: &mut VisualTestContext) -> (bool, Option<SharedString>) {
    view.read_with(cx, |host, _| (host.open, host.got.clone()))
}

fn reopen(view: &gpui::Entity<Host>, cx: &mut VisualTestContext) {
    settle(cx);
    view.update(cx, |host, cx| {
        host.open = true;
        cx.notify();
    });
    settle(cx);
}

#[gpui::test]
fn the_command_palette_leads_with_recent_and_runs_the_best_fit(cx: &mut TestAppContext) {
    let (view, cx) = host(Kind::Commands, cx);
    press("enter", cx);
    assert_eq!(got(&view, cx), (false, Some("dark".into())));
    reopen(&view, cx);
    cx.simulate_input("zi");
    settle(cx);
    press("enter", cx);
    assert_eq!(got(&view, cx), (false, Some("zoom".into())));
    reopen(&view, cx);
    cx.simulate_keystrokes("up");
    press("enter", cx);
    assert_eq!(got(&view, cx), (false, Some("light".into())));
    reopen(&view, cx);
    cx.simulate_keystrokes("escape");
    assert_eq!(got(&view, cx), (false, Some("light".into())));
}

#[gpui::test]
fn quick_open_ranks_the_whole_path(cx: &mut TestAppContext) {
    let (view, cx) = host(Kind::Files, cx);
    cx.simulate_input("navmenu");
    settle(cx);
    press("enter", cx);
    assert_eq!(
        got(&view, cx),
        (false, Some("src/navigation/menu.rs".into()))
    );
}

#[gpui::test]
fn the_switcher_opens_on_the_one_before(cx: &mut TestAppContext) {
    let (view, cx) = host(Kind::Switcher, cx);
    press("enter", cx);
    assert_eq!(got(&view, cx), (false, Some("before".into())));
    reopen(&view, cx);
    cx.simulate_input("old");
    settle(cx);
    press("enter", cx);
    assert_eq!(got(&view, cx), (false, Some("older".into())));
}

#[gpui::test]
fn search_walks_the_owners_results(cx: &mut TestAppContext) {
    let (view, cx) = host(Kind::Search, cx);
    cx.simulate_keystrokes("down");
    press("enter", cx);
    assert_eq!(got(&view, cx), (false, Some("motion".into())));
    reopen(&view, cx);
    cx.simulate_input("theme");
    settle(cx);
    cx.simulate_keystrokes("down");
    press("enter", cx);
    assert_eq!(got(&view, cx), (false, Some("tokens".into())));
}

#[gpui::test]
fn tab_stays_inside_an_open_palette(cx: &mut TestAppContext) {
    let (view, cx) = host(Kind::Commands, cx);
    cx.simulate_keystrokes("tab");
    cx.simulate_input("zi");
    settle(cx);
    press("enter", cx);
    assert_eq!(got(&view, cx), (false, Some("zoom".into())));
}

#[gpui::test]
#[should_panic(expected = "disabled")]
fn search_refuses_disabled_results(cx: &mut TestAppContext) {
    host(Kind::Disabled, cx);
}

#[gpui::test]
fn enter_picks_on_release_so_the_opener_stays_shut(cx: &mut TestAppContext) {
    let (view, cx) = host(Kind::Commands, cx);
    press("escape", cx);
    cx.update(|window, cx| window.focus_next(cx));
    press("enter", cx);
    assert_eq!(got(&view, cx), (true, None));
    cx.simulate_input("zi");
    settle(cx);
    press("enter", cx);
    assert_eq!(got(&view, cx), (false, Some("zoom".into())));
}

#[gpui::test]
fn an_opening_palette_rises_in_the_box_its_scrim_centers(cx: &mut TestAppContext) {
    let (_, cx) = host(Kind::Commands, cx);
    let top = |cx: &mut VisualTestContext| cx.debug_bounds("palette-card").expect("the card").top();
    let first = top(cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(250));
    settle(cx);
    let lift = first - top(cx);
    assert!(
        lift > gpui::px(0.0) && lift < crate::motion::NUDGE * 0.75,
        "the box grows with the rise, so the card starts half a nudge low: {lift:?}"
    );
}

gpui::actions!(palette_tests, [Elsewhere]);

#[gpui::test]
fn escape_closes_the_palette_before_a_window_s_own_escape(cx: &mut TestAppContext) {
    let ran = std::rc::Rc::new(std::cell::Cell::new(false));
    let seen = ran.clone();
    cx.update(|cx| {
        cx.bind_keys([KeyBinding::new("escape", Elsewhere, None)]);
        cx.on_action(move |_: &Elsewhere, _| seen.set(true));
    });
    let (view, cx) = host(Kind::Commands, cx);
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert_eq!(got(&view, cx), (false, None), "the palette closed");
    assert!(!ran.get(), "the window's binding waited");
}

struct Narrow;

impl Render for Narrow {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let chord = Command::new("move", "Move pane right").keys("ctrl-alt-shift-right");
        CommandPalette::new("narrow", |_, _| {}).group("Panes", [chord])
    }
}

#[gpui::test]
fn a_chord_wider_than_half_a_narrow_palette_wraps_clear_of_the_name(cx: &mut TestAppContext) {
    setup(cx);
    cx.update(|cx| {
        Theme::update(cx, |theme| {
            theme.platform = crate::theme::Platform::Windows;
            theme.font_scale = 16.0 / 13.0;
        })
    });
    let (_, cx) = cx.add_window_view(|_, _| Narrow);
    cx.simulate_resize(gpui::size(gpui::px(200.0), gpui::px(600.0)));
    settle(cx);
    let mut bounds = |name| cx.debug_bounds(name).expect(name);
    let (name, keys, chord) = (
        bounds("palette-name"),
        bounds("palette-keys"),
        bounds("kbd-combo"),
    );
    assert!(chord.left() >= keys.left(), "{chord:?} inside {keys:?}");
    assert!(keys.left() >= name.right(), "{keys:?} past {name:?}");
    assert!(chord.size.height > name.size.height, "the chord wrapped");
}

struct Wide;

impl Render for Wide {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let key = Command::new("settings", "Settings").keys("space");
        CommandPalette::new("wide", |_, _| {}).group("App", [key])
    }
}

#[gpui::test]
fn a_keycap_wider_than_half_a_narrow_palette_keeps_to_its_half(cx: &mut TestAppContext) {
    setup(cx);
    cx.update(|cx| {
        Theme::update(cx, |theme| {
            theme.platform = crate::theme::Platform::Mac;
            theme.font_scale = 16.0 / 13.0;
        })
    });
    let (_, cx) = cx.add_window_view(|_, _| Wide);
    cx.simulate_resize(gpui::size(gpui::px(100.0), gpui::px(600.0)));
    settle(cx);
    let mut bounds = |name| cx.debug_bounds(name).expect(name);
    let (name, keys, cap, label) = (
        bounds("palette-name"),
        bounds("palette-keys"),
        bounds("kbd-cap"),
        bounds("kbd-label"),
    );
    assert!(keys.left() >= name.right(), "{keys:?} past {name:?}");
    assert!(cap.left() >= keys.left(), "{cap:?} inside {keys:?}");
    assert!(cap.right() <= keys.right(), "{cap:?} inside {keys:?}");
    assert!(label.left() >= cap.left(), "{label:?} inside {cap:?}");
    assert!(label.right() <= cap.right(), "{label:?} inside {cap:?}");
    let size = cx.update(|window, cx| {
        crate::theme::ActiveTheme::theme(cx)
            .text_size(crate::theme::TextSize::Xs)
            .to_pixels(window.rem_size())
    });
    assert!(label.size.width > gpui::px(0.0), "{label:?} holds its text");
    assert!(
        label.size.height >= size * 2.0,
        "{label:?} wraps past {size:?}"
    );
}

struct Sessions(Choice);

impl Render for Sessions {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        QuickSwitcher::new("sessions", [self.0.clone()], |_, _| {})
    }
}

fn sessions(item: Choice, width: f32, cx: &mut TestAppContext) -> &mut VisualTestContext {
    setup(cx);
    cx.update(|cx| {
        Theme::update(cx, |theme| {
            theme.platform = crate::theme::Platform::Windows;
        })
    });
    let (_, cx) = cx.add_window_view(|_, _| Sessions(item));
    cx.simulate_resize(gpui::size(gpui::px(width), gpui::px(600.0)));
    settle(cx);
    cx
}

#[gpui::test]
fn a_switcher_row_draws_its_keycaps_after_its_note(cx: &mut TestAppContext) {
    let item = Choice::new("api", "api").note("Session").keys("alt-1");
    let cx = sessions(item, 800.0, cx);
    let mut bounds = |name| cx.debug_bounds(name).expect(name);
    let (note, chord) = (bounds("choice-note"), bounds("kbd-combo"));
    assert!(chord.left() >= note.right(), "{chord:?} after {note:?}");
    assert!(chord.top() < note.bottom(), "{chord:?} beside {note:?}");
}

#[gpui::test]
fn a_switcher_row_without_a_note_draws_its_keycaps(cx: &mut TestAppContext) {
    let cx = sessions(Choice::new("api", "api").keys("alt-1"), 800.0, cx);
    assert!(cx.debug_bounds("choice-note").is_none());
    assert!(cx.debug_bounds("kbd-combo").is_some());
}

#[gpui::test]
fn a_long_note_and_its_keycaps_keep_to_half_a_narrow_switcher(cx: &mut TestAppContext) {
    let item = Choice::new("api", "api server")
        .note("Session on the staging host in Frankfurt")
        .keys("ctrl-alt-1")
        .keys("ctrl-alt-shift-right");
    let cx = sessions(item, 280.0, cx);
    let mut bounds = |name| cx.debug_bounds(name).expect(name);
    let (name, keys, note, chord) = (
        bounds("palette-name"),
        bounds("palette-keys"),
        bounds("choice-note"),
        bounds("kbd-combo"),
    );
    assert!(keys.left() >= name.right(), "{keys:?} past {name:?}");
    for end in [note, chord] {
        assert!(end.left() >= keys.left(), "{end:?} inside {keys:?}");
        assert!(end.right() <= keys.right(), "{end:?} inside {keys:?}");
    }
    assert!(chord.top() >= note.bottom(), "{chord:?} under {note:?}");
}
