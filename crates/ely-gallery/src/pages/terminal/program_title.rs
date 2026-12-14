use ely_gpui_component::{terminal::Terminal, typography::Caption};
use gpui::{App, Entity, IntoElement, ParentElement, SharedString, Styled, Window, div, px};

use crate::ui::row;

fn caption(cx: &App, terminal: &Entity<Terminal>) -> SharedString {
    let terminal = terminal.read(cx);
    format!(
        "title: {:?} · program_title: {:?}",
        terminal.title(),
        terminal.program_title()
    )
    .into()
}

/// Two replayed grids, one titled by its program, with what each title call answers.
pub fn grids(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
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
    row()
        .w(px(840.))
        .gap_4()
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
        )
}
