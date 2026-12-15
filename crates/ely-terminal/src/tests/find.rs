//! A find's matches as output, scrolls and resizes change the grid.

use gpui::TestAppContext;

use super::{output, replayed};
use crate::editor::FindOptions;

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
fn clearing_search_drops_matches_and_current_without_a_prior_find(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed(b"one two one", cx);
    terminal.update(cx, |terminal, cx| {
        terminal.clear_search(cx);
        assert_eq!(terminal.matches(), (0, None), "no find yet");
        assert_eq!(terminal.find("one", FindOptions::default(), cx), Ok(2));
        terminal.step(true, cx);
        assert_eq!(terminal.matches(), (2, Some(0)), "stepped to the first");
        terminal.clear_search(cx);
        assert_eq!(terminal.matches(), (0, None), "matches and current dropped");
        terminal.clear_search(cx);
        assert_eq!(terminal.matches(), (0, None), "clearing again is harmless");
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
fn output_lights_at_the_next_draw_and_counts_at_the_next_step(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed(b"one two", cx);
    terminal.update(cx, |terminal, cx| {
        assert_eq!(terminal.find("one", FindOptions::default(), cx), Ok(1));
    });
    cx.run_until_parked();
    output(&terminal, b" one", cx);
    terminal.update(cx, |terminal, cx| {
        let (shown, current) = terminal.search.visible();
        assert_eq!(
            (shown.len(), current),
            (2, Some(0)),
            "the draw lights the new match"
        );
        assert_eq!(
            terminal.matches(),
            (1, Some(0)),
            "the count is the last full search's"
        );
        terminal.step(true, cx);
        assert_eq!(
            terminal.matches(),
            (2, Some(1)),
            "a step counts the grid again"
        );
    });
}

#[gpui::test]
fn a_moved_line_drops_the_current_match_rather_than_name_another(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed(b"a one\r\nb one\r\nc one", cx);
    terminal.update(cx, |terminal, cx| {
        assert_eq!(terminal.find("one", FindOptions::default(), cx), Ok(3));
        terminal.step(false, cx);
        assert_eq!(terminal.matches(), (3, Some(1)), "b's match");
    });
    cx.run_until_parked();
    let lines = terminal.read_with(cx, |terminal, _| terminal.size.1);
    output(&terminal, "\r\nx".repeat(lines).as_bytes(), cx);
    terminal.update(cx, |terminal, cx| {
        assert_eq!(terminal.matches(), (3, None), "the lines scrolled");
        terminal.step(true, cx);
        assert_eq!(
            terminal.matches(),
            (3, Some(2)),
            "a step starts at the newest"
        );
    });
}

#[gpui::test]
fn scrolling_the_view_keeps_the_current_match(cx: &mut TestAppContext) {
    use alacritty_terminal::grid::Scroll;
    let (terminal, cx) = replayed(b"one", cx);
    let lines = terminal.read_with(cx, |terminal, _| terminal.size.1);
    output(
        &terminal,
        format!("{}\r\none", "\r\nx".repeat(lines)).as_bytes(),
        cx,
    );
    terminal.update(cx, |terminal, cx| {
        assert_eq!(terminal.find("one", FindOptions::default(), cx), Ok(2));
        terminal.step(false, cx);
        assert_eq!(
            terminal.matches(),
            (2, Some(0)),
            "the match in the scrollback"
        );
        terminal.scroll(Scroll::Bottom, cx);
    });
    cx.run_until_parked();
    output(&terminal, b" one", cx);
    terminal.update(cx, |terminal, cx| {
        let (shown, current) = terminal.search.visible();
        assert_eq!(shown.len(), 2, "a draw searches the rows in view alone");
        assert_eq!(current, None, "the current match is out of view");
        assert_eq!(
            terminal.matches(),
            (2, Some(0)),
            "the view moved, no line did"
        );
        terminal.step(true, cx);
        assert_eq!(terminal.matches(), (3, Some(1)));
    });
}

#[gpui::test]
fn a_step_before_the_wakeup_reads_the_grid_as_it_is(cx: &mut TestAppContext) {
    use alacritty_terminal::vte::ansi::Processor;
    let (terminal, cx) = replayed(b"a one\r\nb one", cx);
    let lines = terminal.read_with(cx, |terminal, _| terminal.size.1);
    terminal.update(cx, |terminal, cx| {
        assert_eq!(terminal.find("one", FindOptions::default(), cx), Ok(2));
        terminal.step(false, cx);
        assert_eq!(terminal.matches(), (2, Some(0)), "a's match");
        let mut parser: Processor = Processor::new();
        let more = format!("{}\r\nc one", "\r\nx".repeat(lines));
        parser.advance(&mut *terminal.term.lock(), more.as_bytes());
        terminal.step(false, cx);
        assert_eq!(
            terminal.matches(),
            (3, Some(2)),
            "the lines moved, so the step starts at the newest"
        );
    });
}

#[gpui::test]
fn a_resize_finds_again_and_drops_the_current_match(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed(b"one two one", cx);
    let (columns, lines) = terminal.read_with(cx, |terminal, _| terminal.size);
    terminal.update(cx, |terminal, cx| {
        assert_eq!(terminal.find("one", FindOptions::default(), cx), Ok(2));
        terminal.resize(columns, lines);
        cx.notify();
    });
    cx.run_until_parked();
    let matches = terminal.read_with(cx, |terminal, _| terminal.matches());
    assert_eq!(matches, (2, Some(1)), "the same grid keeps its place");
    terminal.update(cx, |terminal, cx| {
        terminal.resize(4, lines);
        terminal.step(true, cx);
        let ones = terminal.search.visible().0.to_vec();
        assert_eq!(ones.len(), 2, "both matches, each on its new row");
        assert_ne!(ones[0].start().line, ones[1].start().line, "{ones:?}");
    });
}

#[gpui::test]
fn a_scroll_keeps_the_matches(cx: &mut TestAppContext) {
    use alacritty_terminal::grid::Scroll;
    let (terminal, cx) = replayed(b"1\n2\n3\n4\n5\n6\n7", cx);
    terminal.update(cx, |terminal, cx| {
        assert_eq!(terminal.find("1", FindOptions::default(), cx), Ok(1));
        terminal.scroll(Scroll::Delta(1), cx);
        assert_eq!(terminal.matches(), (1, Some(0)));
    });
}
