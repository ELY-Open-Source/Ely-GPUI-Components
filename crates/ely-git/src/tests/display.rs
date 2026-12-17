//! A diff's display controls: notes, fold rows and headers.

use gpui::{
    Context, Entity, IntoElement, ParentElement, Render, Styled, TestAppContext, VisualTestContext,
    Window, div, prelude::FluentBuilder as _, px,
};

use crate::{
    DiffLayout, DiffViewer, diff,
    rows::{Shown, ShownOptions, shown},
    theme::Theme,
};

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
    gutter_strip: bool,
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
            gutter_strip: false,
            notes: None,
            controls: None,
            headers: None,
            opened: Vec::new(),
        }
    }
}

impl Render for Display {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (opening, closing) = (cx.entity(), cx.entity());
        div().w(px(760.0)).h(px(1000.0)).child(
            DiffViewer::new("display", "src/palette.rs", &self.old, &self.new)
                .headless()
                .layout(self.layout)
                .gutter_strip(self.gutter_strip)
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
