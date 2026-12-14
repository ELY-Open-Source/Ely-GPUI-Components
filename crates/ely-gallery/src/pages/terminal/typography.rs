use ely_gpui_component::terminal::Terminal;
use gpui::{App, AppContext as _, IntoElement, ParentElement, Styled, Window, div, px};

const SAMPLE: &[u8] = b"$ git status\r\nOn branch main\r\nnothing to commit, working tree clean\r\n$ cargo test\r\ntest result: ok. 42 passed";
const LARGE_SAMPLE: &[u8] = b"$ git status\r\nOn main\r\nclean\r\n$ cargo test\r\nok";

/// Two replayed grids, each in its own text size and cell height.
pub fn grids(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let small = window.use_keyed_state("terminal-type-small", cx, |_, cx| {
        cx.new(|cx| {
            let terminal = Terminal::replay(SAMPLE, 44, 5, cx);
            terminal.font_size(11.0).line_height(1.2)
        })
    });
    let large = window.use_keyed_state("terminal-type-large", cx, |_, cx| {
        cx.new(|cx| {
            let terminal = Terminal::replay(LARGE_SAMPLE, 30, 5, cx);
            terminal.font_size(18.0).line_height(1.6)
        })
    });
    div()
        .flex()
        .gap_4()
        .items_start()
        .child(
            div()
                .w(px(500.0))
                .h(px(180.0))
                .child(small.read(cx).clone()),
        )
        .child(
            div()
                .w(px(500.0))
                .h(px(180.0))
                .child(large.read(cx).clone()),
        )
}
