//! Gutter strips extend through the scrollbar row in unified and split diffs.

use ely_core::layout::ScrollbarVisibility;
use gpui::{
    Context, IntoElement, ParentElement, Render, Styled, TestAppContext, UniformListScrollHandle,
    VisualTestContext, Window, div, px,
};

use crate::{DiffLayout, DiffViewer, theme::Theme};

struct StripScroll {
    scroll: UniformListScrollHandle,
    old: String,
    new: String,
    layout: DiffLayout,
    gutter_strip: bool,
    bars: bool,
}

impl Render for StripScroll {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let viewer = DiffViewer::new("gutter-strip-scroll", "a.txt", &self.old, &self.new)
            .headless()
            .layout(self.layout)
            .gutter_strip(self.gutter_strip)
            .hunk_headers(false)
            .fold_controls(false)
            .track_scroll(&self.scroll);
        div().w(px(600.0)).h(px(160.0)).child(match self.bars {
            true => viewer.scrollbar_style(false, false, ScrollbarVisibility::Always),
            false => viewer,
        })
    }
}

fn settle(cx: &mut VisualTestContext) {
    super::settle(cx);
}

fn long_text(head: &str) -> String {
    (0..40)
        .map(|ix| {
            if ix == 0 {
                head.repeat(600)
            } else {
                format!("line {ix}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[gpui::test]
fn unified_gutter_strip_fills_the_scrollbar_row(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (_, cx) = cx.add_window_view(|_, _| StripScroll {
        scroll: UniformListScrollHandle::new(),
        old: String::new(),
        new: long_text("x"),
        layout: DiffLayout::Unified,
        gutter_strip: true,
        bars: true,
    });
    settle(cx);
    let gutter = cx.debug_bounds("diff-gutter-0").expect("gutter strip");
    let backdrop = cx
        .debug_bounds("diff-gutter-backdrop-unified")
        .expect("gutter backdrop");
    let fill = cx
        .debug_bounds("diff-gutter-fill-unified")
        .expect("gutter fill in the scrollbar row");
    let track = cx
        .debug_bounds("diff-scrollbar-x-0")
        .expect("horizontal track");
    assert_eq!(backdrop.origin.x, gutter.origin.x);
    assert_eq!(backdrop.size.width, gutter.size.width);
    assert_eq!(backdrop.bottom(), track.top());
    assert_eq!(fill.origin.x, gutter.origin.x);
    assert_eq!(fill.size.width, gutter.size.width);
    assert_eq!(fill.top(), track.top());
    assert_eq!(fill.bottom(), track.bottom());
}

#[gpui::test]
fn split_gutter_strip_fills_the_scrollbar_row(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (_, cx) = cx.add_window_view(|_, _| StripScroll {
        scroll: UniformListScrollHandle::new(),
        old: long_text("x"),
        new: long_text("y"),
        layout: DiffLayout::Split,
        gutter_strip: true,
        bars: true,
    });
    settle(cx);
    let left_gutter = cx
        .debug_bounds("diff-gutter-left-0")
        .expect("left gutter strip");
    let left_backdrop = cx
        .debug_bounds("diff-gutter-backdrop-left")
        .expect("left gutter backdrop");
    let left_fill = cx
        .debug_bounds("diff-gutter-fill-left")
        .expect("left gutter fill in the scrollbar row");
    let left_track = cx
        .debug_bounds("diff-scrollbar-x-1")
        .expect("left horizontal track");
    assert_eq!(left_backdrop.origin.x, left_gutter.origin.x);
    assert_eq!(left_backdrop.size.width, left_gutter.size.width);
    assert_eq!(left_backdrop.right(), left_track.origin.x);
    assert_eq!(left_backdrop.bottom(), left_track.top());
    assert_eq!(left_fill.origin.x, left_gutter.origin.x);
    assert_eq!(left_fill.size.width, left_gutter.size.width);
    assert_eq!(left_fill.top(), left_track.top());
    assert_eq!(left_fill.bottom(), left_track.bottom());
    let right_gutter = cx
        .debug_bounds("diff-gutter-right-0")
        .expect("right gutter strip");
    let right_backdrop = cx
        .debug_bounds("diff-gutter-backdrop-right")
        .expect("right gutter backdrop");
    let right_fill = cx
        .debug_bounds("diff-gutter-fill-right")
        .expect("right gutter fill in the scrollbar row");
    let right_track = cx
        .debug_bounds("diff-scrollbar-x-2")
        .expect("right horizontal track");
    assert_eq!(right_backdrop.right(), right_track.origin.x);
    assert_eq!(right_backdrop.bottom(), right_track.top());
    assert_eq!(right_fill.origin.x, right_backdrop.origin.x);
    assert_eq!(right_fill.size.width, right_gutter.size.width);
    assert_eq!(right_fill.right(), right_track.origin.x);
    assert_eq!(right_fill.top(), right_track.top());
    assert_eq!(right_fill.bottom(), right_track.bottom());
}

#[gpui::test]
fn gutter_strip_fills_are_opt_in(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (_, cx) = cx.add_window_view(|_, _| StripScroll {
        scroll: UniformListScrollHandle::new(),
        old: String::new(),
        new: long_text("x"),
        layout: DiffLayout::Unified,
        gutter_strip: false,
        bars: true,
    });
    settle(cx);
    assert!(cx.debug_bounds("diff-scrollbar-x-0").is_some());
    assert!(cx.debug_bounds("diff-gutter-0").is_some());
    assert!(cx.debug_bounds("diff-gutter-backdrop-unified").is_none());
    assert!(cx.debug_bounds("diff-gutter-fill-unified").is_none());
}

#[gpui::test]
fn a_strip_without_scrollbars_lines_up_with_its_rows(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (_, cx) = cx.add_window_view(|_, _| StripScroll {
        scroll: UniformListScrollHandle::new(),
        old: String::new(),
        new: "one\ntwo".into(),
        layout: DiffLayout::Unified,
        gutter_strip: true,
        bars: false,
    });
    settle(cx);
    let gutter = cx.debug_bounds("diff-gutter-0").expect("gutter strip");
    let backdrop = cx
        .debug_bounds("diff-gutter-backdrop-unified")
        .expect("gutter backdrop");
    assert_eq!(backdrop.origin.x, gutter.origin.x);
    assert_eq!(backdrop.size.width, gutter.size.width);
}
