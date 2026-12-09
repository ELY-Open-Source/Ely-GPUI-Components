//! A folded stretch opens, and folds again.

use std::rc::Rc;

use gpui::{
    Context, IntoElement, ParentElement, Render, Styled, TestAppContext, VisualTestContext, Window,
    div, px,
};

use crate::{DiffLayout, DiffViewer, Stretch, diff, theme::Theme};

struct Folding {
    stretches: Rc<Vec<Stretch>>,
    layout: DiffLayout,
    open: Vec<usize>,
}

impl Render for Folding {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (opening, closing) = (cx.entity(), cx.entity());
        div().w(px(600.0)).h(px(600.0)).child(
            DiffViewer::from_stretches("fold-test", "file.md", self.stretches.clone())
                .headless()
                .layout(self.layout)
                .open(self.open.iter().copied())
                .on_open(move |stretch, _, cx| {
                    opening.update(cx, |view, cx| {
                        view.open.push(stretch);
                        cx.notify();
                    })
                })
                .on_close(move |stretch, _, cx| {
                    closing.update(cx, |view, cx| {
                        view.open.retain(|open| *open != stretch);
                        cx.notify();
                    })
                }),
        )
    }
}

fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

#[gpui::test]
fn inline_context_recollapses_across_layouts(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let old = (1..=20)
        .map(|number| format!("line {number}\n"))
        .collect::<String>();
    let new = old.replacen("line 10\n", "changed 10\n", 1);
    let (view, cx) = cx.add_window_view(|_, _| Folding {
        stretches: Rc::new(diff(&old, &new, 1)),
        layout: DiffLayout::Unified,
        open: Vec::new(),
    });
    for layout in [DiffLayout::Unified, DiffLayout::Split] {
        view.update(cx, |view, cx| {
            view.layout = layout;
            cx.notify();
        });
        draw(cx);
        for (stretch, selector) in [(0, "diff-fold-0"), (2, "diff-fold-2")] {
            let control = cx
                .debug_bounds(selector)
                .expect("leading and trailing contexts have controls");
            cx.simulate_click(control.center(), gpui::Modifiers::none());
            draw(cx);
            assert!(view.read_with(cx, |view, _| view.open.contains(&stretch)));
            let control = cx
                .debug_bounds(selector)
                .expect("expanded context retains its close control");
            cx.simulate_click(control.center(), gpui::Modifiers::none());
            draw(cx);
            assert!(!view.read_with(cx, |view, _| view.open.contains(&stretch)));
        }
    }
}
