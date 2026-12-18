use gpui::{
    Bounds, Context, IntoElement, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, Point, Render, Styled, TestAppContext, VisualTestContext,
    Window, div, point, px,
};

use super::settle;
use crate::{DiffLayout, DiffViewer, theme::Theme};

struct Words {
    layout: DiffLayout,
}

impl Render for Words {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(640.0)).h(px(240.0)).child(
            DiffViewer::new(
                "selection",
                "src/lib.rs",
                "alpha one\n",
                "alpha one\nbeta two\n",
            )
            .headless()
            .layout(self.layout),
        )
    }
}

fn open(cx: &mut TestAppContext, layout: DiffLayout) -> &mut VisualTestContext {
    let (_, cx) = cx.add_window_view(|_, _| Words { layout });
    cx.update(|window, _| window.activate_window());
    settle(cx);
    cx
}

fn first_text_bounds(layout: DiffLayout, cx: &mut VisualTestContext) -> Bounds<Pixels> {
    let pane = match layout {
        DiffLayout::Unified => "",
        DiffLayout::Split => "right-",
    };
    (0..20)
        .find_map(|ix| {
            let selector: &'static str =
                Box::leak(format!("diff-text-{pane}{ix}").into_boxed_str());
            cx.debug_bounds(selector)
        })
        .expect("a diff text row draws")
}

fn press(cx: &mut VisualTestContext, at: Point<Pixels>, count: usize) {
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: at,
        modifiers: Modifiers::none(),
        click_count: count,
        first_mouse: false,
    });
    // A hand's tremor inside the pressed glyph is no drag.
    cx.simulate_event(MouseMoveEvent {
        position: at + point(px(0.5), px(0.5)),
        pressed_button: Some(MouseButton::Left),
        modifiers: Modifiers::none(),
    });
    cx.simulate_event(MouseUpEvent {
        button: MouseButton::Left,
        position: at,
        modifiers: Modifiers::none(),
        click_count: count,
    });
}

fn copied(cx: &mut VisualTestContext) -> Option<String> {
    cx.update(|_, cx| cx.read_from_clipboard())
        .and_then(|item| item.text())
}

#[gpui::test]
fn double_and_triple_click_select_words_and_rows_in_diffs(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    for layout in [DiffLayout::Unified, DiffLayout::Split] {
        let cx = open(cx, layout);
        let bounds = first_text_bounds(layout, cx);
        let at = point(bounds.left() + px(1.0), bounds.center().y);
        press(cx, at, 2);
        settle(cx);
        cx.simulate_keystrokes("secondary-c");
        assert_eq!(
            copied(cx).as_deref(),
            Some("alpha"),
            "{layout:?}: double click"
        );
        press(cx, at, 3);
        settle(cx);
        cx.simulate_keystrokes("secondary-c");
        assert_eq!(
            copied(cx).as_deref(),
            Some("alpha one"),
            "{layout:?}: triple click"
        );
    }
}
