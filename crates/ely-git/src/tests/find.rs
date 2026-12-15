//! Search hits a host gives a diff.

use std::{ops::Range, rc::Rc};

use gpui::{
    Context, Hsla, IntoElement, ParentElement, Render, Styled, TestAppContext, VisualTestContext,
    Window, div, px,
};

use super::settle;
use crate::{
    DiffLayout, DiffLine, DiffSide, DiffViewer, FindSpan, LineKind, Stretch,
    theme::{ActiveTheme as _, Theme},
};

/// A diff washed with the spans a host gave.
struct Found {
    old: &'static str,
    new: &'static str,
    layout: DiffLayout,
    spans: Vec<FindSpan>,
}

impl Render for Found {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(760.0)).h(px(400.0)).child(
            DiffViewer::new("found", "a.txt", self.old, self.new)
                .headless()
                .layout(self.layout)
                .find_spans(self.spans.clone()),
        )
    }
}

fn hit(side: DiffSide, line: usize, range: Range<usize>, current: bool) -> FindSpan {
    FindSpan {
        side,
        line,
        range,
        current,
    }
}

/// Whether the drawn hunk header shows the diff survived.
fn drawn(cx: &mut VisualTestContext) -> bool {
    (0..4).any(|stretch| {
        let selector: &'static str = Box::leak(format!("diff-hunk-{stretch}").into_boxed_str());
        cx.debug_bounds(selector).is_some()
    })
}

#[gpui::test]
fn a_hit_past_its_line_or_inside_a_character_still_draws_the_diff(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    for layout in [DiffLayout::Unified, DiffLayout::Split] {
        let spans = (1..4)
            .flat_map(|line| {
                [DiffSide::Old, DiffSide::New].map(|side| {
                    [
                        hit(side, line, 0..400, false),
                        hit(side, line, 4..5, true),
                        hit(side, line, Range { start: 6, end: 2 }, false),
                    ]
                })
            })
            .flatten()
            .chain([hit(DiffSide::New, 99, 0..1, false)])
            .collect();
        let (old, new) = ("café one\ncafé two\n", "café one\ncafé deux\n");
        let found = Found {
            old,
            new,
            layout,
            spans,
        };
        let (_, cx) = cx.add_window_view(|_, _| found);
        settle(cx);
        assert!(drawn(cx), "{layout:?}: the diff draws");
    }
}

/// Stretches a host made, with changed words it measured wrong.
struct Worded(DiffLayout);

impl Render for Worded {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let line = |kind, old, new| DiffLine {
            kind,
            old,
            new,
            text: "café".into(),
            no_newline: false,
            words: vec![0..400, 3..4, Range { start: 2, end: 1 }],
        };
        let lines = vec![
            line(LineKind::Removed, Some(1), None),
            line(LineKind::Added, None, Some(1)),
        ];
        let header = "@@ -1 +1 @@".into();
        let stretches = Rc::new(vec![Stretch::Hunk { header, lines }]);
        div().w(px(760.0)).h(px(400.0)).child(
            DiffViewer::from_stretches("worded", "a.txt", stretches)
                .headless()
                .layout(self.0),
        )
    }
}

#[gpui::test]
fn changed_words_that_do_not_fit_still_draw_the_diff(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    for layout in [DiffLayout::Unified, DiffLayout::Split] {
        let (_, cx) = cx.add_window_view(|_, _| Worded(layout));
        settle(cx);
        assert!(drawn(cx), "{layout:?}: the diff draws");
    }
}

/// The text elements, by selector, whose bounds hold a quad painted in `color`.
fn washed_in(color: Hsla, selectors: &[String], cx: &mut VisualTestContext) -> Vec<String> {
    let found: Vec<_> = selectors
        .iter()
        .filter_map(|name| {
            let selector: &'static str = Box::leak(name.clone().into_boxed_str());
            cx.debug_bounds(selector)
                .map(|bounds| (name.clone(), bounds))
        })
        .collect();
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let quads = window.painted_quads();
        let washes: Vec<_> = quads
            .iter()
            .filter(|quad| quad.background.as_solid() == Some(color))
            .collect();
        assert!(!washes.is_empty(), "a quad in {color:?}");
        found
            .iter()
            .filter(|(_, bounds)| {
                let bounds = bounds.scale(scale);
                washes
                    .iter()
                    .any(|quad| bounds.contains(&quad.bounds.center()))
            })
            .map(|(name, _)| name.clone())
            .collect()
    })
}

#[gpui::test]
fn a_hit_washes_the_row_that_holds_its_line(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let spans = vec![
        hit(DiffSide::Old, 1, 0..5, false),
        hit(DiffSide::New, 1, 0..5, true),
    ];
    // An old text with no line end draws a note row between the removal and the addition.
    for (layout, old_row, new_row) in [
        (DiffLayout::Unified, "diff-text-1", "diff-text-3"),
        (DiffLayout::Split, "diff-text-left-1", "diff-text-right-1"),
    ] {
        let found = Found {
            old: "apple",
            new: "APPLE\n",
            layout,
            spans: spans.clone(),
        };
        let (_, cx) = cx.add_window_view(|_, _| found);
        settle(cx);
        let selectors: Vec<String> = (0..6)
            .flat_map(|ix| {
                [
                    format!("diff-text-{ix}"),
                    format!("diff-text-left-{ix}"),
                    format!("diff-text-right-{ix}"),
                ]
            })
            .collect();
        let warning = cx.update(|_, cx| cx.theme().colors.warning);
        let current = washed_in(warning.opacity(0.45), &selectors, cx);
        assert_eq!(current, [new_row], "{layout:?}: the current hit");
        let other = washed_in(warning.opacity(0.22), &selectors, cx);
        assert_eq!(other, [old_row], "{layout:?}: the other hit");
    }
}

#[gpui::test]
fn a_hit_on_a_kept_line_washes_only_its_own_side(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    for (layout, row) in [
        (DiffLayout::Unified, "diff-text-1"),
        (DiffLayout::Split, "diff-text-right-1"),
    ] {
        let found = Found {
            old: "keep\n",
            new: "keep\nmore\n",
            layout,
            spans: vec![hit(DiffSide::New, 1, 0..4, true)],
        };
        let (_, cx) = cx.add_window_view(|_, _| found);
        settle(cx);
        let selectors: Vec<String> = (0..4)
            .flat_map(|ix| {
                [
                    format!("diff-text-{ix}"),
                    format!("diff-text-left-{ix}"),
                    format!("diff-text-right-{ix}"),
                ]
            })
            .collect();
        let warning = cx.update(|_, cx| cx.theme().colors.warning);
        let current = washed_in(warning.opacity(0.45), &selectors, cx);
        assert_eq!(current, [row], "{layout:?}");
    }
}
