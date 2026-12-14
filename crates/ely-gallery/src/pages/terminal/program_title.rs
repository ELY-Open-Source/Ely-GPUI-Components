use ely_gpui_component::{terminal::Terminal, typography::Caption};
use gpui::{App, Entity, IntoElement, ParentElement, SharedString, Styled, Window, div, px};

use crate::ui::{row, section};

fn caption(cx: &App, terminal: &Entity<Terminal>) -> SharedString {
    let terminal = terminal.read(cx);
    format!(
        "title: {:?} · program_title: {:?}",
        terminal.title(),
        terminal.program_title()
    )
    .into()
}

pub fn program_title(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let named = window.use_keyed_state("terminal-program-title-named", cx, |_, cx| {
        Terminal::replay(
            b"\x1b]0;build\x07$ cargo build\r\nFinished dev [unoptimized]",
            30,
            4,
            cx,
        )
    });
    let unnamed = window.use_keyed_state("terminal-program-title-unnamed", cx, |_, cx| {
        Terminal::replay(b"$ cargo build\r\nFinished dev [unoptimized]", 30, 4, cx)
    });
    let (named_caption, unnamed_caption) = (caption(cx, &named), caption(cx, &unnamed));
    section(
        "Terminal / Program title",
        "A program's OSC 0 title is separate from the host's fallback: `program_title()` is `Some` only while the program set one, and `title()` always has something to show.",
        cx,
    )
    .child(
        row().w(px(840.)).gap_4()
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(div().h(px(120.)).child(named))
                    .child(Caption::new(named_caption)),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(div().h(px(120.)).child(unnamed))
                    .child(Caption::new(unnamed_caption)),
            ),
    )
}
