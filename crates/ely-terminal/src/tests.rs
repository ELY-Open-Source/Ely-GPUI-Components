use gpui::{Entity, TestAppContext, VisualTestContext};

use super::{Target, Terminal};
use crate::{editor::FindOptions, theme::Theme};

fn replayed<'a>(
    bytes: &'static [u8],
    cx: &'a mut TestAppContext,
) -> (Entity<Terminal>, &'a mut VisualTestContext) {
    cx.update(Theme::init);
    let (terminal, cx) = cx.add_window_view(move |_, cx| Terminal::replay(bytes, 30, 4, cx));
    cx.run_until_parked();
    (terminal, cx)
}

#[gpui::test]
fn replayed_output_shows_without_its_codes(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed(b"\x1b[32mok\x1b[0m done\r\n\x1b]0;build\x07next", cx);
    terminal.read_with(cx, |terminal, _| {
        assert_eq!(terminal.text(), "ok done\nnext");
        assert_eq!(terminal.title().as_ref(), "build", "OSC 0 names it");
        assert_eq!(terminal.shown.cursor, None, "a replay shows no cursor");
    });
}

#[gpui::test]
fn a_scroll_redraws_once(cx: &mut TestAppContext) {
    use alacritty_terminal::grid::Scroll;
    use std::{cell::Cell, rc::Rc};
    let (terminal, cx) = replayed(
        b"1
2
3
4
5
6
7",
        cx,
    );
    let notes = Rc::new(Cell::new(0));
    let counted = notes.clone();
    let _watch =
        cx.update(|_, cx| cx.observe(&terminal, move |_, _| counted.set(counted.get() + 1)));
    terminal.update(cx, |terminal, cx| terminal.scroll(Scroll::Delta(1), cx));
    cx.run_until_parked();
    assert_eq!(notes.get(), 1, "the grid's cursor note draws nothing");
}

#[gpui::test]
fn find_counts_matches_and_steps_round(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed(b"one two one\r\nthree one", cx);
    terminal.update(cx, |terminal, cx| {
        assert_eq!(terminal.find("one", FindOptions::default(), cx), Ok(3));
        assert_eq!(terminal.matches(), (3, Some(2)), "the newest match first");
        terminal.step(true, cx);
        assert_eq!(
            terminal.matches(),
            (3, Some(0)),
            "past the last comes the first"
        );
        assert!(
            terminal
                .find(
                    "(",
                    FindOptions {
                        regex: true,
                        ..FindOptions::default()
                    },
                    cx
                )
                .is_err()
        );
    });
}

#[gpui::test]
fn tab_reaches_the_terminal(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed(b"ok", cx);
    let focused = cx.update(|window, cx| {
        window.focus_next(cx);
        terminal.read(cx).focus.is_focused(window)
    });
    assert!(focused);
}

#[gpui::test]
fn clearing_drops_the_matches(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed(b"one two one", cx);
    terminal.update(cx, |terminal, cx| {
        assert_eq!(terminal.find("one", FindOptions::default(), cx), Ok(2));
        terminal.clear(cx);
        assert_eq!(terminal.matches(), (0, None));
    });
}

#[gpui::test]
fn a_link_keeps_its_combining_marks(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed("a https://e.dev/cafe\u{301}/x".as_bytes(), cx);
    terminal.read_with(cx, |terminal, _| {
        let (_, columns, target) = terminal.link_at(0, 10).expect("a link under column 10");
        assert_eq!(columns, 2..22);
        assert_eq!(target, Target::Url("https://e.dev/cafe\u{301}/x".into()));
    });
}

#[gpui::test]
fn a_pixel_size_query_of_a_wide_grid_answers(cx: &mut TestAppContext) {
    use gpui::AppContext as _;
    cx.update(Theme::init);
    for columns in [80, 8192] {
        let terminal = cx.new(|cx| Terminal::replay(b"\x1b[14t", columns, 1, cx));
        cx.run_until_parked();
        terminal.read_with(cx, |terminal, _| {
            assert_eq!(terminal.title().as_ref(), "Output")
        });
    }
}

#[gpui::test]
fn each_press_the_program_took_ends_at_its_own_release_in_the_grid_or_out(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton, point, px};
    let (terminal, cx) = replayed(b"\x1b[?1000h\x1b[?1006h", cx);
    let inside = point(px(10.0), px(10.0));
    let none = Modifiers::default();
    cx.simulate_mouse_down(inside, MouseButton::Left, none);
    cx.simulate_mouse_down(inside, MouseButton::Right, none);
    let captured = |cx: &mut VisualTestContext| terminal.read_with(cx, |t, _| t.captured.clone());
    assert_eq!(captured(cx), [MouseButton::Left, MouseButton::Right]);
    cx.simulate_mouse_up(inside, MouseButton::Left, none);
    assert_eq!(
        captured(cx),
        [MouseButton::Right],
        "the other press stays the program's"
    );
    cx.simulate_mouse_up(point(px(-5.0), px(-5.0)), MouseButton::Right, none);
    assert_eq!(captured(cx), [], "a release outside the grid still ends it");
}

#[gpui::test]
fn a_grid_focused_before_its_first_draw_notes_its_arrival(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (terminal, cx) = cx.add_window_view(|window, cx| {
        let terminal = Terminal::replay(b"\x1b[?1004h", 30, 4, cx);
        window.focus(&terminal.focus, cx);
        terminal
    });
    cx.run_until_parked();
    assert!(terminal.read_with(cx, |terminal, _| terminal.focused));
    cx.update(|window, cx| window.blur(cx));
    cx.run_until_parked();
    assert!(!terminal.read_with(cx, |terminal, _| terminal.focused));
}

#[cfg(windows)]
#[test]
fn more_cells_than_a_windows_pty_holds_resize_it() {
    use alacritty_terminal::{event::OnResize, term::test::TermSize, tty};
    let options = tty::Options {
        shell: Some(tty::Shell::new(
            "cmd.exe".into(),
            vec!["/c".into(), "exit".into()],
        )),
        escape_args: true,
        ..tty::Options::default()
    };
    let size = |columns| super::pty::window_size(&TermSize::new(columns, 24), (8, 16));
    let mut pty = tty::new(&options, size(80), 0).expect("a pty starts");
    pty.on_resize(size(80));
    pty.on_resize(size(70_000));
}
