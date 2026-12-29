//! A graph row keeps the list's default size unless given its own.

use gpui::{
    Context, IntoElement, ParentElement, Pixels, Render, Styled, TestAppContext, VisualTestContext,
    Window, div, px,
};

use crate::{
    CommitGraph, lanes,
    theme::{ActiveTheme, ControlSize, IconSize, Theme},
};

struct Sample {
    room: Pixels,
    capped: bool,
    width: Option<Pixels>,
    height: Option<Pixels>,
}

impl Render for Sample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let rows = lanes([
            ("a1b2c3d", &["9f8e7d6", "1234567"][..]),
            ("9f8e7d6", &["1234567"][..]),
            ("1234567", &[][..]),
        ]);
        let mut graph = CommitGraph::new(rows[0].clone(), 2);
        if let Some(width) = self.width {
            graph = graph.width(width);
        }
        if let Some(height) = self.height {
            graph = graph.height(height);
        }
        if self.capped {
            graph = graph.capped();
        }
        div().w(self.room).flex().items_center().child(graph)
    }
}

fn settle(cx: &mut VisualTestContext) {
    super::settle(cx);
}

#[gpui::test]
fn a_graph_row_keeps_its_defaults_and_takes_a_size(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (view, cx) = cx.add_window_view(|_, _| Sample {
        room: px(400.0),
        capped: false,
        width: None,
        height: None,
    });
    settle(cx);
    let (lane, height) = cx.update(|window, cx| {
        let theme = cx.theme();
        let rem = window.rem_size();
        (
            theme.icon_size(IconSize::Md).to_pixels(rem),
            theme.control_height(ControlSize::Lg).to_pixels(rem),
        )
    });
    let default = cx
        .debug_bounds("commit-graph")
        .expect("default graph row draws");
    assert_eq!(default.size.width, lane * 2.0);
    assert_eq!(default.size.height, height);
    view.update(cx, |sample, cx| {
        sample.width = Some(px(48.0));
        sample.height = Some(px(20.0));
        cx.notify();
    });
    settle(cx);
    let sized = cx
        .debug_bounds("commit-graph")
        .expect("sized graph row draws");
    assert_eq!(sized.size.width, px(48.0));
    assert_eq!(sized.size.height, px(20.0));
    for (capped, width) in [(false, px(48.0)), (true, px(25.0))] {
        view.update(cx, |sample, cx| {
            (sample.room, sample.capped) = (px(100.0), capped);
            cx.notify();
        });
        settle(cx);
        let narrow = cx.debug_bounds("commit-graph").expect("the row draws");
        assert_eq!(narrow.size.width, width, "capped {capped}");
    }
}
