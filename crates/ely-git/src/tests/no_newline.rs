//! A line that ended without a line end is said after it.

use gpui::{Context, IntoElement, ParentElement, Render, Styled, TestAppContext, Window, div, px};

use crate::{DiffLayout, DiffViewer, theme::Theme};

/// A file whose last line lost its line end, `width` wide.
struct Unended {
    layout: DiffLayout,
    width: f32,
}

impl Render for Unended {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(self.width)).h(px(240.0)).child(
            DiffViewer::new("unended", "src/main.rs", ENDED, UNENDED)
                .headless()
                .layout(self.layout),
        )
    }
}

const ENDED: &str = "fn main() {\n    greet();\n}\n";
const UNENDED: &str = "fn main() {\n    greet();\n}";

#[gpui::test]
fn a_line_without_its_end_is_said_after_it(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (view, cx) = cx.add_window_view(|_, _| Unended {
        layout: DiffLayout::Unified,
        width: 480.0,
    });
    // Each layout's rows: the header, the lines, the note. The added line is `line`.
    for (layout, rows, line, note) in [
        (DiffLayout::Unified, 6, "selection-text-4", "diff-note-5"),
        (
            DiffLayout::Split,
            5,
            "selection-text-3",
            "diff-note-right-4",
        ),
    ] {
        view.update(cx, |view, cx| {
            view.layout = layout;
            view.width = 480.0;
            cx.notify();
        });
        super::settle(cx);
        let selectors: Vec<&'static str> = (0..rows)
            .flat_map(|ix| {
                [
                    format!("diff-note-{ix}"),
                    format!("diff-note-left-{ix}"),
                    format!("diff-note-right-{ix}"),
                ]
            })
            .map(|selector| &*selector.leak())
            .collect();
        let mut drawn = Vec::new();
        for selector in selectors {
            if cx.debug_bounds(selector).is_some() {
                drawn.push(selector);
            }
        }
        assert_eq!(drawn, [note], "{layout:?}: the other lines draw no note");
        let said = cx.debug_bounds(note).expect("the note draws");
        let line = cx.debug_bounds(line).expect("the added line draws");
        assert!(
            said.top() >= line.bottom(),
            "{layout:?}: {said:?} after {line:?}"
        );
        // At 280 px the note stays inside the viewer.
        view.update(cx, |view, cx| {
            view.width = 280.0;
            cx.notify();
        });
        super::settle(cx);
        let said = cx.debug_bounds(note).expect("the note still draws");
        assert!(
            said.left() >= px(0.) && said.right() <= px(280.),
            "{layout:?}: {said:?}"
        );
    }
}
