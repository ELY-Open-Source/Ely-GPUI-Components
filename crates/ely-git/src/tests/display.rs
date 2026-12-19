//! A diff's display controls: notes, fold rows and headers.

use gpui::{
    Context, Entity, IntoElement, Modifiers, MouseButton, ParentElement, Render, Styled,
    TestAppContext, UniformListScrollHandle, VisualTestContext, Window, div, point,
    prelude::FluentBuilder as _, px,
};

use crate::{
    DiffLayout, DiffViewer, Stretch, diff,
    rows::{Shown, ShownOptions, shown},
    theme::{ActiveTheme as _, Theme},
};
use ely_core::layout::ScrollbarVisibility;

const ENDED: &str = "fn main() {\n    greet();\n}\n";
const UNENDED: &str = "fn main() {\n    greet();\n}";

fn lines(changes: &[usize]) -> String {
    (1..=30)
        .map(|line| {
            if changes.contains(&line) {
                format!("changed {line}\n")
            } else {
                format!("line {line}\n")
            }
        })
        .collect()
}

struct Display {
    old: String,
    new: String,
    layout: DiffLayout,
    ratio: f32,
    gutter_strip: bool,
    pickable: bool,
    selected: Vec<crate::rows::Place>,
    notes: Option<bool>,
    controls: Option<bool>,
    headers: Option<bool>,
    opened: Vec<usize>,
}

impl Display {
    fn new(old: String, new: String) -> Self {
        Self {
            old,
            new,
            layout: DiffLayout::Unified,
            ratio: 0.5,
            gutter_strip: false,
            pickable: false,
            selected: Vec::new(),
            notes: None,
            controls: None,
            headers: None,
            opened: Vec::new(),
        }
    }
}

impl Render for Display {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (opening, closing, resizing) = (cx.entity(), cx.entity(), cx.entity());
        div().w(px(760.0)).h(px(1000.0)).child(
            DiffViewer::new("display", "src/palette.rs", &self.old, &self.new)
                .headless()
                .layout(self.layout)
                .split_ratio(self.ratio)
                .on_split_ratio_change(move |ratio, _, cx| {
                    resizing.update(cx, |display, cx| {
                        display.ratio = ratio;
                        cx.notify();
                    })
                })
                .gutter_strip(self.gutter_strip)
                .when(self.pickable, |viewer| viewer.on_line(|_, _, _, _| {}))
                .selected(self.selected.iter().copied())
                .when_some(self.notes, DiffViewer::no_newline_note)
                .when_some(self.controls, DiffViewer::fold_controls)
                .when_some(self.headers, DiffViewer::hunk_headers)
                .open(self.opened.iter().copied())
                .on_open(move |stretch, _, cx| {
                    opening.update(cx, |display, cx| {
                        display.opened.push(stretch);
                        cx.notify();
                    })
                })
                .on_close(move |stretch, _, cx| {
                    closing.update(cx, |display, cx| {
                        display.opened.retain(|open| *open != stretch);
                        cx.notify();
                    })
                }),
        )
    }
}

fn header_drawn(cx: &mut VisualTestContext) -> bool {
    (0..20).any(|stretch| {
        let selector: &'static str = Box::leak(format!("diff-hunk-{stretch}").into_boxed_str());
        cx.debug_bounds(selector).is_some()
    })
}

fn note_drawn(cx: &mut VisualTestContext) -> bool {
    (0..20).any(|ix| {
        ["diff-note-", "diff-note-left-", "diff-note-right-"]
            .into_iter()
            .any(|prefix| {
                let selector: &'static str = Box::leak(format!("{prefix}{ix}").into_boxed_str());
                cx.debug_bounds(selector).is_some()
            })
    })
}

fn project(
    old: &str,
    new: &str,
    notes: bool,
    folds: bool,
    headers: bool,
    open: &[usize],
) -> Vec<Shown> {
    shown(
        &diff(old, new, 3),
        ShownOptions {
            layout: DiffLayout::Unified,
            open,
            closable: true,
            notes,
            folds,
            headers,
        },
    )
}

struct Scrollable {
    scroll: UniformListScrollHandle,
    old: String,
    new: String,
    layout: DiffLayout,
}

impl Render for Scrollable {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(600.0)).h(px(160.0)).child(
            DiffViewer::new("scrollable", "a.txt", &self.old, &self.new)
                .headless()
                .layout(self.layout)
                .gutter_strip(true)
                .hunk_headers(false)
                .fold_controls(false)
                .track_scroll(&self.scroll)
                .scrollbar_style(false, false, ScrollbarVisibility::Always),
        )
    }
}

#[gpui::test]
fn dragging_a_pane_horizontal_scrollbar_moves_its_code(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let long = (0..40)
        .map(|ix| {
            if ix == 0 {
                "x".repeat(600)
            } else {
                format!("line {ix}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let (_, cx) = cx.add_window_view(|_, _| Scrollable {
        scroll: UniformListScrollHandle::new(),
        old: String::new(),
        new: long,
        layout: DiffLayout::Unified,
    });
    settle(cx);
    let before = cx.debug_bounds("diff-code-0").expect("the first code line");
    let track = cx
        .debug_bounds("diff-scrollbar-x-0")
        .expect("a horizontal track");
    let grip = point(track.left() + px(8.0), track.top() + px(4.0));
    cx.simulate_mouse_move(grip, None, Modifiers::none());
    cx.simulate_mouse_down(grip, MouseButton::Left, Modifiers::none());
    for step in [10.0, 20.0, 60.0] {
        cx.simulate_mouse_move(
            grip + point(px(step), px(0.0)),
            MouseButton::Left,
            Modifiers::none(),
        );
    }
    cx.simulate_mouse_up(
        grip + point(px(60.0), px(0.0)),
        MouseButton::Left,
        Modifiers::none(),
    );
    settle(cx);
    let after = cx
        .debug_bounds("diff-code-0")
        .expect("the first code line after scrolling");
    assert!(after.left() < before.left());
}

#[gpui::test]
fn split_panes_clamp_shared_horizontal_offsets(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (_, cx) = cx.add_window_view(|_, _| Scrollable {
        scroll: UniformListScrollHandle::new(),
        old: "x".repeat(600),
        new: "y".to_string(),
        layout: DiffLayout::Split,
    });
    settle(cx);
    let left_before = cx.debug_bounds("diff-code-left-0").expect("left code");
    let right_before = cx.debug_bounds("diff-code-right-0").expect("right code");
    let track = cx
        .debug_bounds("diff-scrollbar-x-1")
        .expect("left horizontal track");
    let grip = point(track.left() + px(8.0), track.top() + px(4.0));
    cx.simulate_mouse_move(grip, None, Modifiers::none());
    cx.simulate_mouse_down(grip, MouseButton::Left, Modifiers::none());
    for step in [10.0, 20.0, 60.0] {
        cx.simulate_mouse_move(
            grip + point(px(step), px(0.0)),
            MouseButton::Left,
            Modifiers::none(),
        );
    }
    cx.simulate_mouse_up(
        grip + point(px(60.0), px(0.0)),
        MouseButton::Left,
        Modifiers::none(),
    );
    settle(cx);
    let left_after = cx
        .debug_bounds("diff-code-left-0")
        .expect("left code after scrolling");
    let right_after = cx
        .debug_bounds("diff-code-right-0")
        .expect("right code after scrolling");
    assert!(left_after.left() < left_before.left());
    assert_eq!(right_after.left(), right_before.left());
    let over = cx
        .debug_bounds("diff-text-left-0")
        .expect("left code wrapper")
        .center();
    cx.simulate_event(gpui::ScrollEvent {
        position: over,
        delta: gpui::ScrollDelta::Pixels(point(-px(100.0), px(0.0))),
        ..Default::default()
    });
    settle(cx);
    let left_wheeled = cx
        .debug_bounds("diff-code-left-0")
        .expect("left code after wheel");
    let right_wheeled = cx
        .debug_bounds("diff-code-right-0")
        .expect("right code after wheel");
    assert!(left_wheeled.left() < left_after.left());
    assert_eq!(right_wheeled.left(), right_before.left());
}

#[gpui::test]
fn per_pane_scrollbars_render_and_vertical_range_scrolls(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let long = (0..80)
        .map(|ix| {
            if ix == 79 {
                "x".repeat(600)
            } else {
                format!("line {ix}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let (view, cx) = cx.add_window_view(|_, _| Scrollable {
        scroll: UniformListScrollHandle::new(),
        old: long.clone(),
        new: long,
        layout: DiffLayout::Split,
    });
    settle(cx);
    let max = view.read_with(cx, |scrollable, _| {
        scrollable.scroll.0.borrow().base_handle.max_offset()
    });
    assert!(max.y > px(0.0));
    let y1 = cx
        .debug_bounds("diff-scrollbar-y-1")
        .expect("left vertical bar");
    assert!(cx.debug_bounds("diff-scrollbar-y-2").is_some());
    let x1 = cx
        .debug_bounds("diff-scrollbar-x-1")
        .expect("left horizontal bar");
    assert!(cx.debug_bounds("diff-scrollbar-x-2").is_some());
    assert!(cx.debug_bounds("scrollbar-thumb").is_some());
    let line = cx.debug_bounds("diff-divider-line").expect("divider line");
    assert!((line.left() - y1.right()).abs() <= px(1.0));
    let text = cx
        .debug_bounds("diff-text-left-0")
        .expect("left code column");
    let gutter = cx
        .debug_bounds("diff-gutter-left-0")
        .expect("left gutter strip");
    assert_eq!(x1.origin.x, text.origin.x);
    assert_eq!(x1.size.width, text.size.width - y1.size.width);
    assert_eq!(gutter.right(), x1.origin.x);
}

#[gpui::test]
fn right_gutter_meets_the_split_divider(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (_, cx) = cx.add_window_view(|_, _| Scrollable {
        scroll: UniformListScrollHandle::new(),
        old: "a\nb\n".to_owned(),
        new: "a\nc\n".to_owned(),
        layout: DiffLayout::Split,
    });
    settle(cx);
    let line = cx.debug_bounds("diff-divider-line").expect("divider line");
    let gutter = cx
        .debug_bounds("diff-gutter-right-1")
        .expect("right gutter");
    assert!(
        (gutter.left() - line.right()).abs() <= px(0.5),
        "{gutter:?} {line:?}"
    );
    let splitter = cx.debug_bounds("diff-splitter").expect("splitter handle");
    assert!(splitter.size.width >= px(8.0), "{splitter:?}");
}

#[gpui::test]
fn horizontal_wheel_scrolls_diff_code(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let long = (0..20)
        .map(|ix| {
            if ix == 0 {
                "x".repeat(600)
            } else {
                format!("line {ix}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let (view, cx) = cx.add_window_view(|_, _| Scrollable {
        scroll: UniformListScrollHandle::new(),
        old: String::new(),
        new: long,
        layout: DiffLayout::Unified,
    });
    settle(cx);
    let before = cx.debug_bounds("diff-code-0").expect("code line");
    let text = cx.debug_bounds("diff-text-0").expect("text column");
    let track = cx
        .debug_bounds("diff-scrollbar-x-0")
        .expect("horizontal track");
    assert_eq!(track.origin.x, text.origin.x);
    cx.simulate_event(gpui::ScrollEvent {
        position: text.center(),
        delta: gpui::ScrollDelta::Pixels(point(-px(120.0), px(0.0))),
        ..Default::default()
    });
    settle(cx);
    let after = cx
        .debug_bounds("diff-code-0")
        .expect("code line after wheel");
    assert!(after.left() < before.left());
    let vertical = view.read_with(cx, |scrollable, _| {
        scrollable.scroll.0.borrow().base_handle.offset().y
    });
    assert_eq!(vertical, px(0.0));
}

struct Plain(UniformListScrollHandle);

impl Render for Plain {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(600.0)).h(px(160.0)).child(
            DiffViewer::new("plain", "a.txt", "", &lines(&[]))
                .headless()
                .track_scroll(&self.0),
        )
    }
}

#[gpui::test]
fn without_scrollbars_a_sideways_wheel_still_scrolls_the_rows(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (view, cx) = cx.add_window_view(|_, _| Plain(UniformListScrollHandle::new()));
    settle(cx);
    cx.simulate_event(gpui::ScrollEvent {
        position: point(px(300.0), px(100.0)),
        delta: gpui::ScrollDelta::Pixels(point(-px(60.0), px(0.0))),
        ..Default::default()
    });
    settle(cx);
    let vertical = view.read_with(cx, |plain, _| plain.0.0.borrow().base_handle.offset().y);
    assert!(vertical < px(0.0), "{vertical:?}");
}

#[test]
fn change_rows_follow_visible_hunks_and_options() {
    let old = lines(&[]);
    let new = lines(&[15]);
    let stretches = std::rc::Rc::new(diff(&old, &new, 3));
    let fold = stretches
        .iter()
        .position(|stretch| matches!(stretch, Stretch::Folded(_)))
        .expect("a folded stretch");
    let closed = DiffViewer::from_stretches("changes", "a.txt", stretches.clone()).change_rows();
    assert_eq!(closed.len(), 1);
    let opened = DiffViewer::from_stretches("changes", "a.txt", stretches.clone())
        .open([fold])
        .change_rows();
    assert!(opened[0] > closed[0]);
    let headerless = DiffViewer::from_stretches("changes", "a.txt", stretches)
        .hunk_headers(false)
        .change_rows();
    assert!(headerless[0] < closed[0]);
}

#[test]
fn display_options_change_only_the_rows_they_name() {
    let (old, new) = (lines(&[]), lines(&[5, 15, 25]));
    let defaults = project(&old, &new, true, true, true, &[]);
    assert_eq!(defaults.len(), 31, "24 hunk lines, 3 headers, 4 folds");
    assert_eq!(
        defaults
            .iter()
            .filter(|row| matches!(row, Shown::Header(..)))
            .count(),
        3
    );
    assert_eq!(
        defaults
            .iter()
            .filter(|row| matches!(row, Shown::Fold(_)))
            .count(),
        4
    );
    assert_eq!(
        defaults
            .iter()
            .filter(|row| matches!(row, Shown::Line(..)))
            .count(),
        24
    );

    let with_notes = project(ENDED, UNENDED, true, true, true, &[]);
    let without_notes = project(ENDED, UNENDED, false, true, true, &[]);
    let notes = with_notes
        .iter()
        .filter(|row| matches!(row, Shown::Note { .. }))
        .count();
    assert!(notes > 0);
    assert_eq!(with_notes.len(), without_notes.len() + notes);
    assert!(
        !without_notes
            .iter()
            .any(|row| matches!(row, Shown::Note { .. }))
    );

    let expanded = project(&old, &new, true, false, true, &[]);
    assert_eq!(expanded.len(), 36, "every line and each header");
    assert!(!expanded.iter().any(|row| matches!(row, Shown::Fold(_))));
    assert_eq!(
        expanded
            .iter()
            .filter(|row| matches!(row, Shown::Line(..)))
            .count(),
        33
    );

    let headerless = project(&old, &new, true, true, false, &[]);
    assert_eq!(headerless.len(), 28, "each fold keeps its row");
    assert!(
        !headerless
            .iter()
            .any(|row| matches!(row, Shown::Header(..)))
    );

    let unchanged = project("a\nb\n", "a\nb\n", true, true, true, &[]);
    assert_eq!(unchanged.len(), 1);
    assert!(matches!(&unchanged[0], Shown::Fold(fold) if fold.stretch == 0));
}

fn start(cx: &mut TestAppContext, display: Display) -> (Entity<Display>, &mut VisualTestContext) {
    cx.update(Theme::init);
    cx.add_window_view(|_, _| display)
}

fn settle(cx: &mut VisualTestContext) {
    super::settle(cx);
}

#[gpui::test]
fn line_numbers_sit_on_a_gutter_strip(cx: &mut TestAppContext) {
    let mut display = Display::new("a\nb\n".to_owned(), "a\nc\n".to_owned());
    display.gutter_strip = true;
    let (_view, cx) = start(cx, display);
    settle(cx);
    let gutter = cx
        .debug_bounds("diff-gutter-1")
        .expect("unified gutter draws");
    let text = cx.debug_bounds("diff-text-1").expect("unified text draws");
    assert!(gutter.origin.x < text.origin.x);
    assert!(gutter.size.width > px(0.0));
    assert!(gutter.size.height >= text.size.height);
    let gutters: Vec<_> = (0..12)
        .filter_map(|ix| {
            let selector: &'static str = Box::leak(format!("diff-gutter-{ix}").into_boxed_str());
            cx.debug_bounds(selector)
        })
        .collect();
    assert!(gutters.len() >= 2);
    for pair in gutters.windows(2) {
        assert!(
            pair[1].origin.y <= pair[0].origin.y + pair[0].size.height,
            "unified gutters touch: {pair:?}"
        );
    }
    let mut display = Display::new("a\nb\n".to_owned(), "a\nc\n".to_owned());
    display.layout = DiffLayout::Split;
    display.gutter_strip = true;
    let (_view, cx) = start(cx, display);
    settle(cx);
    for (gutter_selector, text_selector) in [
        ("diff-gutter-left-1", "diff-text-left-1"),
        ("diff-gutter-right-1", "diff-text-right-1"),
    ] {
        let gutter = cx
            .debug_bounds(gutter_selector)
            .expect("split gutter draws");
        let text = cx.debug_bounds(text_selector).expect("split text draws");
        assert!(gutter.origin.x < text.origin.x);
        assert!(gutter.size.width > px(0.0));
        assert!(gutter.size.height >= text.size.height);
    }
    for side in ["left", "right"] {
        let gutters: Vec<_> = (0..12)
            .filter_map(|ix| {
                let selector: &'static str =
                    Box::leak(format!("diff-gutter-{side}-{ix}").into_boxed_str());
                cx.debug_bounds(selector)
            })
            .collect();
        assert!(gutters.len() >= 2);
        for pair in gutters.windows(2) {
            assert!(
                pair[1].origin.y <= pair[0].origin.y + pair[0].size.height,
                "split gutters touch: {pair:?}"
            );
        }
    }
}

#[gpui::test]
fn no_newline_note_rows_keep_their_gutter_strip(cx: &mut TestAppContext) {
    let mut display = Display::new(ENDED.to_owned(), UNENDED.to_owned());
    display.gutter_strip = true;
    let (_view, cx) = start(cx, display);
    settle(cx);
    let ix = (0..20)
        .find(|ix| {
            let selector: &'static str = Box::leak(format!("diff-note-{ix}").into_boxed_str());
            cx.debug_bounds(selector).is_some()
        })
        .expect("unified no-newline note draws");
    let gutter_selector: &'static str = Box::leak(format!("diff-gutter-{ix}").into_boxed_str());
    let gutter = cx
        .debug_bounds(gutter_selector)
        .expect("unified note gutter draws");
    assert!(gutter.size.width > px(0.0));
    assert!(gutter.size.height > px(0.0));
    let mut display = Display::new(ENDED.to_owned(), UNENDED.to_owned());
    display.layout = DiffLayout::Split;
    display.gutter_strip = true;
    let (_view, cx) = start(cx, display);
    settle(cx);
    let ix = (0..20)
        .find(|ix| {
            ["left", "right"].into_iter().any(|side| {
                let selector: &'static str =
                    Box::leak(format!("diff-note-{side}-{ix}").into_boxed_str());
                cx.debug_bounds(selector).is_some()
            })
        })
        .expect("split no-newline note draws");
    for side in ["left", "right"] {
        let selector: &'static str = Box::leak(format!("diff-gutter-{side}-{ix}").into_boxed_str());
        let gutter = cx.debug_bounds(selector).expect("split note gutter draws");
        assert!(gutter.size.width > px(0.0));
        assert!(gutter.size.height > px(0.0));
    }
}

#[gpui::test]
fn split_rows_draw_a_center_divider(cx: &mut TestAppContext) {
    let (_view, cx) = start(cx, Display::new("a\nb\n".to_owned(), "a\nc\n".to_owned()));
    settle(cx);
    assert!(cx.debug_bounds("diff-divider-0").is_none());
    assert!(cx.debug_bounds("diff-divider-line").is_none());
    let mut display = Display::new("a\nb\n".to_owned(), "a\nc\n".to_owned());
    display.layout = DiffLayout::Split;
    let (_view, cx) = start(cx, display);
    settle(cx);
    let left = cx
        .debug_bounds("diff-text-left-1")
        .expect("left pane draws");
    let right = cx
        .debug_bounds("diff-text-right-1")
        .expect("right pane draws");
    let divider = cx.debug_bounds("diff-divider-line").expect("divider draws");
    assert_eq!(divider.size.width, px(1.0));
    assert!(divider.origin.x > left.origin.x && divider.origin.x < right.origin.x);
    assert!(divider.size.height > px(0.0));
    let handle = cx.debug_bounds("diff-divider-1").expect("hit target draws");
    assert!(handle.size.width >= px(8.0));
    assert!(
        handle.size.height >= left.size.height,
        "{handle:?} {left:?} {right:?}"
    );
    assert!((handle.center().x - divider.center().x).abs() <= px(1.0));
    assert!(
        divider.size.height > handle.size.height,
        "one line spans rows past the hit target: {divider:?} {handle:?}"
    );
}

fn drag(
    from: gpui::Point<gpui::Pixels>,
    to: gpui::Point<gpui::Pixels>,
    cx: &mut VisualTestContext,
) {
    let none = Modifiers::none();
    cx.simulate_mouse_down(from, MouseButton::Left, none);
    for step in 1..=4 {
        let share = step as f32 / 4.0;
        let at = point(
            from.x + (to.x - from.x) * share,
            from.y + (to.y - from.y) * share,
        );
        cx.simulate_mouse_move(at, Some(MouseButton::Left), none);
    }
    cx.simulate_mouse_up(to, MouseButton::Left, none);
    settle(cx);
}

#[gpui::test]
fn dragging_the_split_divider_resizes_and_clamps_panes(cx: &mut TestAppContext) {
    let mut display = Display::new("a\nb\n".to_owned(), "a\nc\n".to_owned());
    display.layout = DiffLayout::Split;
    let (view, cx) = start(cx, display);
    settle(cx);
    let content = cx
        .debug_bounds("diff-split-1")
        .expect("split content draws");
    let handle = cx.debug_bounds("diff-divider-1").expect("divider draws");
    let width = handle.size.width;
    assert_eq!(view.read_with(cx, |display, _| display.ratio), 0.5);
    let y = handle.center().y;
    let target = content.left() + content.size.width * 0.7;
    drag(handle.center(), point(target, y), cx);
    let ratio = view.read_with(cx, |display, _| display.ratio);
    let expected =
        ((target - content.left() - width * 0.5) / (content.size.width - width)).clamp(0.2, 0.8);
    assert!((ratio - expected).abs() < 0.01, "{ratio} != {expected}");
    let line = cx
        .debug_bounds("diff-divider-line")
        .expect("divider line draws");
    let expected_x = content.left() + width * 0.5 + (content.size.width - width) * ratio;
    assert!(
        (line.center().x - expected_x).abs() <= px(1.5),
        "{:?} != {expected_x:?}",
        line.center().x
    );
    let handle = cx
        .debug_bounds("diff-divider-1")
        .expect("moved divider draws");
    drag(handle.center(), point(content.right() + px(100.0), y), cx);
    assert_eq!(view.read_with(cx, |display, _| display.ratio), 0.8);
    let handle = cx
        .debug_bounds("diff-divider-1")
        .expect("clamped divider draws");
    drag(handle.center(), point(content.left() - px(100.0), y), cx);
    assert_eq!(view.read_with(cx, |display, _| display.ratio), 0.2);
    let handle = cx
        .debug_bounds("diff-divider-1")
        .expect("clamped divider draws");
    cx.simulate_click(handle.center(), Modifiers::none());
    settle(cx);
    cx.simulate_keystrokes("right");
    settle(cx);
    assert_eq!(view.read_with(cx, |display, _| display.ratio), 0.25);
}

#[gpui::test]
fn defaults_draw_notes_controls_and_headers(cx: &mut TestAppContext) {
    let (view, cx) = start(cx, Display::new(lines(&[]), lines(&[5, 15, 25])));
    settle(cx);
    for fold in [0, 2, 4, 6] {
        let selector: &'static str = Box::leak(format!("diff-fold-{fold}").into_boxed_str());
        assert!(cx.debug_bounds(selector).is_some(), "{selector} draws");
    }
    assert!(header_drawn(cx), "hunk headers draw by default");

    view.update(cx, |display, cx| {
        display.old = ENDED.to_owned();
        display.new = UNENDED.to_owned();
        cx.notify();
    });
    settle(cx);
    assert!(note_drawn(cx), "a line without its end says so");
}

#[gpui::test]
fn a_hidden_note_leaves_no_note_row(cx: &mut TestAppContext) {
    let mut display = Display::new(ENDED.to_owned(), UNENDED.to_owned());
    display.notes = Some(false);
    let (_view, cx) = start(cx, display);
    settle(cx);
    assert!(!note_drawn(cx));
}

#[gpui::test]
fn no_fold_controls_shows_every_line(cx: &mut TestAppContext) {
    let mut display = Display::new(lines(&[]), lines(&[5, 15, 25]));
    display.controls = Some(false);
    let (_view, cx) = start(cx, display);
    settle(cx);
    for fold in [0, 2, 4, 6] {
        let selector: &'static str = Box::leak(format!("diff-fold-{fold}").into_boxed_str());
        assert!(cx.debug_bounds(selector).is_none(), "{selector} is gone");
    }
}

#[gpui::test]
fn no_hunk_headers_removes_them(cx: &mut TestAppContext) {
    let mut display = Display::new(lines(&[]), lines(&[5, 15, 25]));
    display.headers = Some(false);
    let (_view, cx) = start(cx, display);
    settle(cx);
    assert!(!header_drawn(cx), "no hunk header draws");
    assert!(cx.debug_bounds("diff-fold-0").is_some());
    assert!(cx.debug_bounds("diff-fold-6").is_some());
}

#[gpui::test]
fn an_entirely_unchanged_file_keeps_its_fold(cx: &mut TestAppContext) {
    let display = Display::new("a\nb\n".to_owned(), "a\nb\n".to_owned());
    let (_view, cx) = start(cx, display);
    settle(cx);
    assert!(cx.debug_bounds("diff-fold-0").is_some());
}

/// A diff drawn at a size and leading a host gave.
struct Typed(f32, f32);

impl Render for Typed {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(760.0)).h(px(400.0)).child(
            DiffViewer::new("typed", "src/palette.rs", &lines(&[]), &lines(&[5]))
                .headless()
                .font_size(self.0)
                .line_height(self.1),
        )
    }
}

#[gpui::test]
fn a_zero_size_or_line_height_keeps_rows_that_show(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    for (size, leading) in [
        (12.0, 1.35),
        (0.0, 1.35),
        (12.0, 0.0),
        (-3.0, -1.0),
        (f32::NAN, f32::NAN),
        (12.0, f32::MAX),
        (f32::MAX, 1.0),
    ] {
        let (_, cx) = cx.add_window_view(|_, _| Typed(size, leading));
        settle(cx);
        let header = (0..20).find_map(|stretch| {
            let selector: &'static str = Box::leak(format!("diff-hunk-{stretch}").into_boxed_str());
            cx.debug_bounds(selector)
        });
        let header = header.expect("the hunk header draws");
        let height = header.size.height;
        let shown = height > px(4.0) && height < px(1000.0);
        assert!(shown, "{size} {leading}: {header:?}");
    }
}

#[gpui::test]
fn a_size_and_leading_set_the_row_height(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let mut heights = Vec::new();
    for (size, leading) in [(20.0, 1.0), (10.0, 2.0), (12.0, 1.5)] {
        let (_, cx) = cx.add_window_view(|_, _| Typed(size, leading));
        settle(cx);
        let header = (0..20).find_map(|stretch| {
            let selector: &'static str = Box::leak(format!("diff-hunk-{stretch}").into_boxed_str());
            cx.debug_bounds(selector)
        });
        heights.push(header.expect("the hunk header draws").size.height);
    }
    assert_eq!(
        heights[0], heights[1],
        "20 px at 1.0 and 10 px at 2.0 make one row height"
    );
    assert!(heights[2] < heights[0], "{heights:?}");
}

#[gpui::test]
fn the_splitter_takes_keys_after_its_first_row_scrolls_away(cx: &mut TestAppContext) {
    let old: String = (1..=400).map(|line| format!("old {line}\n")).collect();
    let new: String = (1..=400).map(|line| format!("new {line}\n")).collect();
    let mut display = Display::new(old, new);
    display.layout = DiffLayout::Split;
    let (view, cx) = start(cx, display);
    settle(cx);
    let area = cx
        .debug_bounds("diff-split-area")
        .expect("split area draws");
    cx.simulate_event(gpui::ScrollEvent {
        position: area.center(),
        delta: gpui::ScrollDelta::Pixels(point(px(0.0), -px(4000.0))),
        modifiers: Modifiers::none(),
        touch_phase: gpui::TouchPhase::Moved,
        ..Default::default()
    });
    settle(cx);
    assert!(
        cx.debug_bounds("diff-divider-1").is_none(),
        "the first row scrolled away"
    );
    let splitter = cx.debug_bounds("diff-splitter").expect("splitter draws");
    cx.simulate_click(splitter.center(), Modifiers::none());
    settle(cx);
    cx.simulate_keystrokes("right");
    settle(cx);
    assert_eq!(view.read_with(cx, |display, _| display.ratio), 0.55);
}

#[gpui::test]
fn split_line_backgrounds_touch_down_the_rows(cx: &mut TestAppContext) {
    for (gutter_strip, pickable) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut display = Display::new("a\nb\nc\n".to_owned(), "x\ny\nz\n".to_owned());
        display.layout = DiffLayout::Split;
        display.gutter_strip = gutter_strip;
        display.pickable = pickable;
        let (_view, cx) = start(cx, display);
        settle(cx);
        for side in ["left", "right"] {
            let mut sides: Vec<_> = (0..20)
                .filter_map(|ix| {
                    let selector: &'static str =
                        Box::leak(format!("diff-wash-{side}-{ix}").into_boxed_str());
                    cx.debug_bounds(selector)
                })
                .collect();
            sides.sort_by_key(|bounds| bounds.origin.y);
            assert!(sides.len() >= 2, "{side}: {sides:?}");
            for pair in sides.windows(2) {
                assert!(
                    pair[1].origin.y <= pair[0].origin.y + pair[0].size.height,
                    "{side} sides leave a gap: {pair:?}"
                );
            }
        }
    }
}

#[gpui::test]
fn selected_split_lines_wash_in_the_selection_alone_down_the_rows(cx: &mut TestAppContext) {
    let mut display = Display::new("a\nb\nc\n".to_owned(), "x\ny\nz\n".to_owned());
    display.layout = DiffLayout::Split;
    display.pickable = true;
    display.selected = (0..4)
        .flat_map(|at| (0..8).map(move |line| (at, line)))
        .collect();
    let (_view, cx) = start(cx, display);
    settle(cx);
    let (selection, removed) = cx.update(|_, cx| {
        let colors = &cx.theme().colors;
        (colors.selection, colors.danger.opacity(0.08))
    });
    let (scale, quads) = cx.update(|window, _| (window.scale_factor(), window.painted_quads()));
    let middle = px(380.0).scale(scale);
    let left = |color| -> Vec<_> {
        let mut found: Vec<_> = (quads.iter())
            .filter(|quad| quad.background.as_solid() == Some(color))
            .filter(|quad| quad.bounds.center().x < middle)
            .map(|quad| quad.bounds)
            .collect();
        found.sort_by(|a, b| a.origin.y.0.total_cmp(&b.origin.y.0));
        found
    };
    let picked = left(selection);
    assert!(picked.len() >= 3, "{picked:?}");
    for pair in picked.windows(2) {
        assert!(
            pair[1].origin.y <= pair[0].origin.y + pair[0].size.height,
            "selected rows leave a gap: {pair:?}"
        );
    }
    assert!(left(removed).is_empty(), "a picked line drops its own wash");
}

#[gpui::test]
fn pickable_split_lines_keep_their_gutter_strip_unbroken(cx: &mut TestAppContext) {
    let mut display = Display::new("a\nb\nc\nd\n".to_owned(), "a\nx\ny\nd\n".to_owned());
    display.layout = DiffLayout::Split;
    display.gutter_strip = true;
    display.pickable = true;
    let (_view, cx) = start(cx, display);
    settle(cx);
    for side in ["left", "right"] {
        let gutters: Vec<_> = (0..12)
            .filter_map(|ix| {
                let selector: &'static str =
                    Box::leak(format!("diff-gutter-{side}-{ix}").into_boxed_str());
                cx.debug_bounds(selector)
            })
            .collect();
        assert!(gutters.len() >= 4, "{side}: {gutters:?}");
        for pair in gutters.windows(2) {
            assert!(
                pair[1].origin.y <= pair[0].origin.y + pair[0].size.height,
                "pickable split gutters touch: {pair:?}"
            );
            assert_eq!(pair[0].origin.x, pair[1].origin.x, "one strip column");
        }
    }
}

#[gpui::test]
fn closing_the_last_split_rows_takes_the_splitter_away(cx: &mut TestAppContext) {
    let mut display = Display::new("a\nb\n".to_owned(), "a\nb\n".to_owned());
    display.layout = DiffLayout::Split;
    display.opened = vec![0];
    let (view, cx) = start(cx, display);
    settle(cx);
    assert!(
        cx.debug_bounds("diff-splitter").is_some(),
        "open rows split"
    );
    view.update(cx, |display, cx| {
        display.opened.clear();
        cx.notify();
    });
    settle(cx);
    assert!(cx.debug_bounds("diff-fold-0").is_some());
    assert!(
        cx.debug_bounds("diff-splitter").is_none(),
        "no split row is left"
    );
}
