//! Search hits a host gives a diff.

use std::ops::Range;

use gpui::{Context, IntoElement, ParentElement, Render, Styled, TestAppContext, Window, div, px};

use super::settle;
use crate::{DiffLayout, DiffSide, DiffViewer, FindSpan, theme::Theme};

/// A diff of accented lines washed with the spans a host gave.
struct Found(DiffLayout, Vec<FindSpan>);

impl Render for Found {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(760.0)).h(px(400.0)).child(
            DiffViewer::new(
                "found",
                "a.rs",
                "café one\ncafé two\n",
                "café one\ncafé deux\n",
            )
            .headless()
            .layout(self.0)
            .find_spans(self.1.clone()),
        )
    }
}

fn span(row: usize, pane: Option<DiffSide>, range: Range<usize>) -> FindSpan {
    FindSpan {
        row,
        pane,
        range,
        current: false,
    }
}

#[gpui::test]
fn a_hit_past_its_line_or_inside_a_character_still_draws_the_diff(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    for layout in [DiffLayout::Unified, DiffLayout::Split] {
        let spans = (0..4)
            .flat_map(|row| {
                [None, Some(DiffSide::Old), Some(DiffSide::New)].map(|pane| {
                    [
                        span(row, pane, 0..400),
                        span(row, pane, 4..5),
                        span(row, pane, Range { start: 6, end: 2 }),
                    ]
                })
            })
            .flatten()
            .chain([span(99, None, 0..1)])
            .collect();
        let (_, cx) = cx.add_window_view(|_, _| Found(layout, spans));
        settle(cx);
        let drawn = (0..4).any(|stretch| {
            let selector: &'static str = Box::leak(format!("diff-hunk-{stretch}").into_boxed_str());
            cx.debug_bounds(selector).is_some()
        });
        assert!(drawn, "{layout:?}: the diff draws");
    }
}
