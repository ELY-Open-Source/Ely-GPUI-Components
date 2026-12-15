use gpui::{AppContext as _, Entity, FontWeight, TestAppContext, VisualTestContext, px};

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
fn replayed_grid_has_no_process_id(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed(b"$ ls\r\n", cx);
    terminal.read_with(cx, |terminal, _| {
        assert_eq!(terminal.process_id(), None);
    });
}

#[cfg(any(unix, windows))]
#[gpui::test]
fn a_spawned_program_reports_its_process_id(cx: &mut TestAppContext) {
    use crate::Launch;
    #[cfg(unix)]
    let program = ("/bin/sh".into(), vec!["-c".into(), "true".into()]);
    #[cfg(windows)]
    let program = ("cmd.exe".into(), vec!["/c".into(), "exit".into()]);
    let launch = Launch {
        program: Some(program),
        ..Launch::default()
    };
    let terminal = cx.new(|cx| Terminal::spawn(launch, cx).expect("the program starts"));
    terminal.read_with(cx, |terminal, _| {
        let pid = terminal.process_id().expect("a spawned program");
        assert_ne!(pid, 0);
    });
    terminal.update(cx, |terminal, _| {
        terminal.shutdown();
        assert_eq!(terminal.process_id(), None, "shutdown clears the pid");
    });
}

#[cfg(any(unix, windows))]
#[gpui::test]
fn a_program_that_ends_drops_its_process_id(cx: &mut TestAppContext) {
    use crate::Launch;
    use alacritty_terminal::event::Event;
    #[cfg(unix)]
    use std::os::unix::process::ExitStatusExt as _;
    #[cfg(windows)]
    use std::os::windows::process::ExitStatusExt as _;
    #[cfg(unix)]
    let program = ("/bin/sh".into(), vec!["-c".into(), "true".into()]);
    #[cfg(windows)]
    let program = ("cmd.exe".into(), vec!["/c".into(), "exit".into()]);
    let launch = Launch {
        program: Some(program),
        ..Launch::default()
    };
    let terminal = cx.new(|cx| Terminal::spawn(launch, cx).expect("the program starts"));
    terminal.update(cx, |terminal, cx| {
        assert!(terminal.process_id().is_some(), "a spawned program");
        let status = std::process::ExitStatus::from_raw(0);
        terminal.handle(vec![Event::ChildExit(status)], cx);
        assert_eq!(terminal.process_id(), None, "an ended program has no pid");
        terminal.shutdown();
    });
}

#[gpui::test]
fn replayed_output_shows_without_its_codes(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed(b"\x1b[32mok\x1b[0m done\r\n\x1b]0;build\x07next", cx);
    terminal.read_with(cx, |terminal, _| {
        assert_eq!(terminal.text(), "ok done\nnext");
        assert_eq!(terminal.title().as_ref(), "build", "OSC 0 names it");
        assert_eq!(
            terminal.program_title().map(|title| title.as_ref()),
            Some("build"),
            "the program set it"
        );
        assert_eq!(terminal.shown.cursor, None, "a replay shows no cursor");
    });
}

#[gpui::test]
fn program_title_is_none_until_the_program_sets_one(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed(b"$ ls\r\n", cx);
    terminal.read_with(cx, |terminal, _| {
        assert_eq!(terminal.title().as_ref(), "Output");
        assert_eq!(terminal.program_title(), None);
    });
}

#[gpui::test]
fn an_empty_title_returns_to_the_host_fallback(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed(b"\x1b]0;build\x07\x1b]0;\x07", cx);
    terminal.read_with(cx, |terminal, _| {
        assert_eq!(terminal.title().as_ref(), "Terminal");
        assert_eq!(terminal.program_title(), None);
    });
}

#[gpui::test]
fn resetting_the_title_clears_the_program_title(cx: &mut TestAppContext) {
    use alacritty_terminal::vte::ansi::Handler as _;
    let (terminal, cx) = replayed(b"\x1b]0;build\x07", cx);
    terminal.update(cx, |terminal, _| terminal.term.lock().set_title(None));
    cx.run_until_parked();
    terminal.read_with(cx, |terminal, _| {
        assert_eq!(terminal.title().as_ref(), "Terminal");
        assert_eq!(terminal.program_title(), None);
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
/// Program output the grid takes, then the wakeup that tells the view.
fn output(terminal: &Entity<Terminal>, bytes: &[u8], cx: &mut VisualTestContext) {
    use alacritty_terminal::{event::Event, vte::ansi::Processor};
    terminal.update(cx, |terminal, cx| {
        let mut parser: Processor = Processor::new();
        parser.advance(&mut *terminal.term.lock(), bytes);
        terminal.handle(vec![Event::Wakeup], cx);
    });
    cx.run_until_parked();
}

#[gpui::test]
fn output_is_found_at_the_next_draw_and_keeps_the_current_match(cx: &mut TestAppContext) {
    use std::{cell::Cell, rc::Rc};
    let (terminal, cx) = replayed(b"one two", cx);
    terminal.update(cx, |terminal, cx| {
        assert_eq!(terminal.find("one", FindOptions::default(), cx), Ok(1));
    });
    cx.run_until_parked();
    let notes = Rc::new(Cell::new(0));
    let counted = notes.clone();
    let _watch =
        cx.update(|_, cx| cx.observe(&terminal, move |_, _| counted.set(counted.get() + 1)));
    output(&terminal, b" one", cx);
    assert_eq!(
        terminal.read_with(cx, |terminal, _| terminal.matches()),
        (2, Some(0)),
        "the new match is found and no line moved"
    );
    assert!(notes.get() >= 2, "a host hears the draw's new matches");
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
    assert_eq!(
        terminal.read_with(cx, |terminal, _| terminal.matches()),
        (3, Some(0)),
        "the view moved, no line did"
    );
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

#[gpui::test]
fn a_scroll_drops_a_hovered_link(cx: &mut TestAppContext) {
    use alacritty_terminal::grid::Scroll;
    let (terminal, cx) = replayed(b"https://e.dev/x\r\nnext", cx);
    terminal.update(cx, |terminal, cx| {
        let link = terminal.link_at(0, 0).expect("a link");
        terminal.hovered = Some(link);
        terminal.scroll(Scroll::Delta(1), cx);
        assert_eq!(
            terminal.hovered, None,
            "the link no longer sits on that row"
        );
    });
}

#[gpui::test]
fn new_output_drops_a_hovered_link(cx: &mut TestAppContext) {
    use alacritty_terminal::event::Event;
    let (terminal, cx) = replayed(b"https://e.dev/x\r\nnext", cx);
    terminal.update(cx, |terminal, cx| {
        let link = terminal.link_at(0, 0).expect("a link");
        terminal.hovered = Some(link);
        terminal.handle(vec![Event::Wakeup], cx);
        assert_eq!(terminal.hovered, None, "new output moves the link");
    });
}

#[gpui::test]
fn a_resize_or_clear_drops_a_hovered_link(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed(b"https://e.dev/x\r\nnext", cx);
    terminal.update(cx, |terminal, cx| {
        let link = terminal.link_at(0, 0).expect("a link");
        terminal.hovered = Some(link.clone());
        terminal.resize(20, 3);
        assert_eq!(terminal.hovered, None, "a grid refit moves its rows");
        terminal.hovered = Some(link.clone());
        terminal
            .find("https", FindOptions::default(), cx)
            .expect("a search");
        assert_eq!(terminal.hovered, None, "a reveal moves the grid");
        terminal.hovered = Some(link);
        terminal.clear(cx);
        assert_eq!(terminal.hovered, None, "a clear removes the rows");
    });
}

#[gpui::test]
fn set_typography_refits_the_grid(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed(b"ok", cx);
    let before = terminal.read_with(cx, |terminal, _| terminal.cell);
    let family = terminal.read_with(cx, |terminal, _| terminal.font.family.clone());
    terminal.update(cx, |terminal, cx| {
        terminal.set_typography(family, 20.0, FontWeight::BOLD, 1.0, cx)
    });
    cx.run_until_parked();
    let after = terminal.read_with(cx, |terminal, _| terminal.cell);
    assert_eq!(after.height, px(20.0));
    assert!(after.width > before.width);
}

#[gpui::test]
fn a_grid_keeps_its_font_size_and_line_height(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (terminal, cx) = cx.add_window_view(|_, cx| {
        Terminal::replay(b"ok", 30, 4, cx)
            .font_size(20.0)
            .line_height(1.0)
    });
    cx.run_until_parked();
    assert_eq!(
        terminal.read_with(cx, |terminal, _| terminal.cell.height),
        px(20.0)
    );
}

#[gpui::test]
fn a_zero_size_or_line_height_keeps_a_grid_it_can_hold(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let cases = [
        (0.0, 1.35),
        (14.0, 0.0),
        (-3.0, -1.0),
        (f32::NAN, f32::NAN),
        (14.0, 0.01),
        (0.01, 1.0),
        (14.0, f32::MAX),
        (f32::MAX, 1.0),
    ];
    for (size, leading) in cases {
        let (terminal, cx) = cx.add_window_view(|_, cx| {
            Terminal::replay(b"ok", 30, 4, cx)
                .font_size(size)
                .line_height(leading)
        });
        cx.run_until_parked();
        let (cell, grid) = terminal.read_with(cx, |terminal, _| (terminal.cell, terminal.size));
        assert!(
            cell.width > px(0.0) && cell.height > px(0.0) && f32::from(cell.height).is_finite(),
            "{size} {leading}: {cell:?}"
        );
        assert!(
            grid.0 < 10_000 && grid.1 < 10_000,
            "{size} {leading}: {grid:?}"
        );
    }
}

/// A grid in a box 110 px high, where cells 19 and 20 px high both fit five lines.
struct Boxed(Entity<Terminal>);

impl gpui::Render for Boxed {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use gpui::{ParentElement as _, Styled as _};
        gpui::div().w(px(400.0)).h(px(110.0)).child(self.0.clone())
    }
}

#[gpui::test]
fn a_new_cell_height_reaches_the_program_with_the_same_lines(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (host, cx) = cx.add_window_view(|_, cx| {
        Boxed(cx.new(|cx| {
            Terminal::replay(b"ok", 30, 4, cx)
                .font_size(14.0)
                .line_height(19.0 / 14.0)
        }))
    });
    cx.run_until_parked();
    let terminal = host.read_with(cx, |host, _| host.0.clone());
    let before = terminal.read_with(cx, |terminal, _| (terminal.size, terminal.sent_cell));
    assert_eq!(before.1.1, 19, "{before:?}");
    terminal.update(cx, |terminal, cx| {
        let family = terminal.font.family.clone();
        terminal.set_typography(family, 14.0, FontWeight::NORMAL, 20.0 / 14.0, cx)
    });
    cx.run_until_parked();
    let after = terminal.read_with(cx, |terminal, _| (terminal.size, terminal.sent_cell));
    assert_eq!(after.0, before.0, "the same lines and columns");
    assert_eq!(after.1.1, 20, "the program hears the new cell height");
}

#[gpui::test]
fn a_new_cell_height_paints_no_old_hover(cx: &mut TestAppContext) {
    use crate::theme::ActiveTheme as _;
    cx.update(Theme::init);
    let (host, cx) = cx.add_window_view(|_, cx| {
        Boxed(cx.new(|cx| {
            Terminal::replay(b"see https://ely.dev now", 30, 4, cx)
                .font_size(14.0)
                .line_height(19.0 / 14.0)
        }))
    });
    cx.run_until_parked();
    let terminal = host.read_with(cx, |host, _| host.0.clone());
    let link = cx.update(|_, cx| cx.theme().colors.link);
    let underlines = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            let quads = window.painted_quads().into_iter();
            quads
                .filter(|quad| quad.background.as_solid() == Some(link))
                .count()
        })
    };
    terminal.update(cx, |terminal, cx| {
        terminal.hovered = terminal.link_at(0, 6);
        assert!(terminal.hovered.is_some(), "a link under column 6");
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(underlines(cx), 1, "the hovered link is underlined");
    let size = terminal.read_with(cx, |terminal, _| terminal.size);
    terminal.update(cx, |terminal, cx| {
        let family = terminal.font.family.clone();
        terminal.set_typography(family, 14.0, FontWeight::NORMAL, 20.0 / 14.0, cx)
    });
    cx.run_until_parked();
    assert_eq!(terminal.read_with(cx, |terminal, _| terminal.size), size);
    assert_eq!(underlines(cx), 0, "no underline stays where the link was");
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
fn a_link_across_wide_characters_keeps_its_columns(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed("https://例え.jp/x".as_bytes(), cx);
    terminal.read_with(cx, |terminal, _| {
        let (_, columns, target) = terminal.link_at(0, 10).expect("a link under column 10");
        assert_eq!(columns, 0..17);
        assert_eq!(target, Target::Url("https://例え.jp/x".into()));
    });
}

#[gpui::test]
fn a_path_across_a_wide_character_keeps_its_columns(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed("src/项目/main.rs".as_bytes(), cx);
    terminal.read_with(cx, |terminal, _| {
        let wanted = Target::Path {
            path: "src/项目/main.rs".into(),
            line: None,
            column: None,
        };
        for column in [0, 5] {
            let (_, columns, target) = terminal.link_at(0, column).expect("a link over the path");
            assert_eq!(columns, 0..16);
            assert_eq!(target, wanted);
        }
    });
}

#[gpui::test]
fn a_link_ends_before_a_wide_character_wrapped_to_the_next_row(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (terminal, cx) =
        cx.add_window_view(|_, cx| Terminal::replay("https://a.b/x例".as_bytes(), 14, 4, cx));
    cx.run_until_parked();
    terminal.read_with(cx, |terminal, _| {
        let (_, columns, _) = terminal.link_at(0, 0).expect("a link at column 0");
        assert_eq!(columns, 0..13);
        assert!(terminal.link_at(0, 13).is_none(), "column 13 is blank");
    });
}

#[gpui::test]
fn an_osc8_hyperlink_links_the_cells_it_marks(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed(b"\x1b]8;;https://ely.dev/docs\x07link\x1b]8;;\x07", cx);
    terminal.read_with(cx, |terminal, _| {
        let (_, columns, target) = terminal.link_at(0, 1).expect("a link under an OSC 8 cell");
        assert_eq!(columns, 0..4);
        assert_eq!(target, Target::Url("https://ely.dev/docs".into()));
        assert!(terminal.link_at(0, 4).is_none(), "after the link");
    });
}

#[gpui::test]
fn an_osc8_hyperlink_opens_only_the_schemes_a_typed_url_does(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed(
        b"\x1b]8;;ms-msdt:/id x\x07click\x1b]8;;\x07 \x1b]8;;FILE:///tmp/a.txt\x07file\x1b]8;;\x07",
        cx,
    );
    terminal.read_with(cx, |terminal, _| {
        assert!(
            terminal.link_at(0, 1).is_none(),
            "another scheme links nothing"
        );
        let (_, _, target) = terminal.link_at(0, 7).expect("a file link");
        assert_eq!(target, Target::Url("FILE:///tmp/a.txt".into()));
    });
    let (terminal, cx) = replayed(
        b"\x1b]8;;javascript:alert(1)\x07https://shown.dev\x1b]8;;\x07",
        cx,
    );
    terminal.read_with(cx, |terminal, _| {
        let (_, _, target) = terminal.link_at(0, 0).expect("the text's own URL");
        assert_eq!(target, Target::Url("https://shown.dev".into()));
    });
}

#[gpui::test]
fn an_osc8_hyperlink_wins_over_text_that_looks_like_a_url(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed(
        b"\x1b]8;;https://explicit.dev\x07https://shown.dev\x1b]8;;\x07",
        cx,
    );
    terminal.read_with(cx, |terminal, _| {
        let (_, _, target) = terminal.link_at(0, 0).expect("the explicit link");
        assert_eq!(target, Target::Url("https://explicit.dev".into()));
    });
}

#[gpui::test]
fn a_link_cut_by_the_views_edge_is_not_offered(cx: &mut TestAppContext) {
    use alacritty_terminal::grid::Scroll;
    let (terminal, cx) = replayed(b"", cx);
    let (columns, lines) = terminal.read_with(cx, |terminal, _| terminal.size);
    // The URL's second row reads as a path on its own.
    let url = format!("https://e.dev/{}dir/file.txt", "a".repeat(columns - 14));
    let filler = "\r\nx".repeat(lines + 4);
    output(
        &terminal,
        format!("{url}{filler}\r\n{url}\r\nend").as_bytes(),
        cx,
    );
    terminal.update(cx, |terminal, cx| {
        let (_, _, whole) = terminal.link_at(lines - 3, 0).expect("the whole URL");
        assert_eq!(whole, Target::Url(url.clone().into()));
        terminal.scroll(Scroll::Delta(2), cx);
    });
    cx.run_until_parked();
    terminal.update(cx, |terminal, cx| {
        assert_eq!(
            terminal.link_at(lines - 1, 0),
            None,
            "its end is below the view"
        );
        terminal.scroll(Scroll::Top, cx);
        terminal.scroll(Scroll::Delta(-1), cx);
    });
    cx.run_until_parked();
    terminal.read_with(cx, |terminal, _| {
        assert_eq!(terminal.link_at(0, 0), None, "its start is above the view");
    });
}

#[gpui::test]
fn a_url_wrapped_across_rows_stays_one_link(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (terminal, cx) =
        cx.add_window_view(|_, cx| Terminal::replay(b"https://ely.dev/abcdef", 10, 4, cx));
    cx.run_until_parked();
    terminal.read_with(cx, |terminal, _| {
        let wanted = Target::Url("https://ely.dev/abcdef".into());
        let (_, first, target) = terminal.link_at(0, 0).expect("the first row");
        assert_eq!(first, 0..10);
        assert_eq!(target, wanted);
        let (_, second, target) = terminal.link_at(1, 0).expect("the second row");
        assert_eq!(second, 0..10);
        assert_eq!(target, wanted);
        let (_, third, target) = terminal.link_at(2, 0).expect("the last row");
        assert_eq!(third, 0..2);
        assert_eq!(target, wanted);
    });
}

#[gpui::test]
fn wrapped_spaces_do_not_join_a_path(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (terminal, cx) =
        cx.add_window_view(|_, cx| Terminal::replay(b"foo/      bar.txt", 10, 4, cx));
    cx.run_until_parked();
    terminal.read_with(cx, |terminal, _| {
        assert!(terminal.link_at(0, 0).is_none());
        assert!(terminal.link_at(1, 0).is_none());
    });
}

#[gpui::test]
fn an_osc8_link_breaks_up_an_adjacent_text_link(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed(
        b"https://a.dev\x1b]8;;https://b.dev\x07https://b.dev\x1b]8;;\x07",
        cx,
    );
    terminal.read_with(cx, |terminal, _| {
        let (_, _, first) = terminal.link_at(0, 0).expect("the plain link");
        assert_eq!(first, Target::Url("https://a.dev".into()));
        let (_, _, second) = terminal.link_at(0, 13).expect("the explicit link");
        assert_eq!(second, Target::Url("https://b.dev".into()));
    });
}

#[gpui::test]
fn adjacent_osc8_links_with_the_same_uri_stay_separate(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed(
        b"\x1b]8;id=a;https://same.dev\x07one\x1b]8;id=b;https://same.dev\x07two\x1b]8;;\x07",
        cx,
    );
    terminal.read_with(cx, |terminal, _| {
        let (_, first, _) = terminal.link_at(0, 0).expect("the first link");
        assert_eq!(first, 0..3);
        let (_, second, _) = terminal.link_at(0, 3).expect("the second link");
        assert_eq!(second, 3..6);
    });
}

#[gpui::test]
fn a_wide_character_adds_no_space_to_the_screen_text(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed("例x".as_bytes(), cx);
    terminal.read_with(cx, |terminal, _| assert_eq!(terminal.text(), "例x"));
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

/// A view that holds a grid under a light italic parent.
struct Styled(Entity<Terminal>);

impl gpui::Render for Styled {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use gpui::{ParentElement, Styled as _};
        gpui::div()
            .size_full()
            .font_weight(gpui::FontWeight::LIGHT)
            .italic()
            .child(self.0.clone())
    }
}

#[gpui::test]
fn the_grid_draws_in_the_weight_and_style_it_inherits(cx: &mut TestAppContext) {
    use gpui::{AppContext as _, FontStyle, FontWeight};
    let (terminal, cx) = replayed(b"plain", cx);
    terminal.read_with(cx, |terminal, _| {
        assert_eq!(terminal.font.weight, FontWeight::NORMAL, "a plain parent");
        assert_eq!(terminal.font.style, FontStyle::Normal);
    });
    let held = cx.new(|cx| Terminal::replay(b"light", 30, 4, cx));
    let shown = held.clone();
    cx.update(|window, cx| {
        window.replace_root(cx, |_, _| Styled(shown));
    });
    cx.run_until_parked();
    held.read_with(cx, |terminal, _| {
        assert_eq!(
            terminal.font.weight,
            FontWeight::LIGHT,
            "the parent's weight"
        );
        assert_eq!(terminal.font.style, FontStyle::Italic, "and its style");
    });
}

#[cfg(target_os = "linux")]
#[gpui::test]
fn a_program_that_takes_sighup_ends_after_shutdown_and_a_second_call_does_nothing(
    cx: &mut TestAppContext,
) {
    use crate::Launch;
    use gpui::AppContext as _;
    use rustix::{
        event::{PollFd, PollFlags, Timespec, poll},
        process::{Pid, PidfdFlags, pidfd_open},
    };
    let launch = Launch {
        program: Some(("/bin/sh".into(), vec!["-c".into(), "exec cat".into()])),
        ..Launch::default()
    };
    let terminal = cx.new(|cx| Terminal::spawn(launch, cx).expect("sh starts"));
    let program = terminal.read_with(cx, |terminal, _| {
        terminal.process_id().expect("a spawned program")
    });
    let pid = i32::try_from(program)
        .ok()
        .and_then(Pid::from_raw)
        .expect("a pid is positive");
    let handle = pidfd_open(pid, PidfdFlags::empty()).expect("the program is alive");
    terminal.update(cx, |terminal, _| {
        terminal.shutdown();
        assert!(terminal.pty.is_none(), "the shutdown gives it up");
        terminal.shutdown();
        assert!(terminal.pty.is_none(), "a second call does nothing");
    });
    let mut fds = [PollFd::new(&handle, PollFlags::IN)];
    let limit = Timespec {
        tv_sec: 10,
        tv_nsec: 0,
    };
    let ready = poll(&mut fds, Some(&limit)).expect("poll waits on the program");
    assert_eq!(ready, 1, "the program ended within 10 s of the shutdown");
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

fn sent(terminal: &Entity<Terminal>, cx: &mut VisualTestContext) -> Vec<u8> {
    terminal.update(cx, |terminal, _| std::mem::take(&mut terminal.sent))
}

/// Makes the test window the active one; a test window opens inactive.
fn activate(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
}

#[gpui::test]
fn a_grid_focused_before_its_first_draw_reports_its_arrival(cx: &mut TestAppContext) {
    let (_, cx) = replayed(b"", cx);
    activate(cx);
    let terminal = cx.update(|window, cx| {
        window.replace_root(cx, |window, cx| {
            let terminal = Terminal::replay(b"\x1b[?1004h", 30, 4, cx);
            window.focus(&terminal.focus, cx);
            terminal
        })
    });
    cx.run_until_parked();
    assert_eq!(sent(&terminal, cx), b"\x1b[I");
    cx.update(|window, cx| window.blur(cx));
    cx.run_until_parked();
    assert_eq!(sent(&terminal, cx), b"\x1b[O");
}

#[gpui::test]
fn a_grid_first_drawn_in_an_inactive_window_arrives_when_it_activates(cx: &mut TestAppContext) {
    let (_, cx) = replayed(b"", cx);
    let terminal = cx.update(|window, cx| {
        window.replace_root(cx, |window, cx| {
            let terminal = Terminal::replay(b"\x1b[?1004h", 30, 4, cx);
            window.focus(&terminal.focus, cx);
            terminal
        })
    });
    cx.run_until_parked();
    assert_eq!(
        sent(&terminal, cx),
        b"",
        "an inactive window has no focus to report"
    );
    activate(cx);
    assert_eq!(sent(&terminal, cx), b"\x1b[I");
}

#[gpui::test]
fn a_redraw_while_the_window_is_inactive_reports_no_arrival(cx: &mut TestAppContext) {
    let (terminal, cx) = replayed(b"\x1b[?1004h", cx);
    activate(cx);
    cx.update(|window, cx| terminal.update(cx, |terminal, cx| window.focus(&terminal.focus, cx)));
    cx.run_until_parked();
    assert_eq!(sent(&terminal, cx), b"\x1b[I");
    cx.deactivate_window();
    assert_eq!(sent(&terminal, cx), b"\x1b[O");
    terminal.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    assert_eq!(
        sent(&terminal, cx),
        b"",
        "the window still holds the grid's focus, yet it is not active"
    );
    activate(cx);
    assert_eq!(sent(&terminal, cx), b"\x1b[I", "one arrival on its return");
}

/// An app's root that moves focus on Tab, as ely-core's focus scope binds it.
struct Host(Entity<Terminal>);

impl gpui::Render for Host {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use gpui::{InteractiveElement, ParentElement, Styled};
        gpui::div()
            .key_context("Host")
            .size_full()
            .child(self.0.clone())
    }
}

#[gpui::test]
fn tab_reaches_the_program_as_a_key_ahead_of_focus_moves(cx: &mut TestAppContext) {
    use gpui::{KeyBinding, KeyDownEvent, Keystroke};
    use std::{cell::Cell, rc::Rc};
    let moved = Rc::new(Cell::new(false));
    cx.update(|cx| {
        super::bind_keys(cx);
        cx.bind_keys([KeyBinding::new(
            "tab",
            crate::primitives::FocusNext,
            Some("Host"),
        )]);
        let moved = moved.clone();
        cx.on_action(move |_: &crate::primitives::FocusNext, _| moved.set(true));
    });
    let (terminal, cx) = replayed(b"\x1b[>11u", cx);
    activate(cx);
    cx.update(|window, cx| {
        window.replace_root(cx, |_, _| Host(terminal.clone()));
        terminal.update(cx, |terminal, cx| window.focus(&terminal.focus, cx));
    });
    cx.run_until_parked();
    let tab = |is_held| KeyDownEvent {
        keystroke: Keystroke::parse("tab").expect("a keystroke"),
        is_held,
        prefer_character_input: false,
    };
    cx.simulate_event(tab(false));
    cx.simulate_event(tab(true));
    assert_eq!(
        sent(&terminal, cx),
        b"\x1b[9u\x1b[9;1:2u",
        "a press, then its repeat"
    );
    assert!(!moved.get(), "focus stays in the grid");
}

#[gpui::test]
fn a_press_made_elsewhere_and_held_into_the_grid_reports_nothing(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton, MouseMoveEvent, point, px};
    let (terminal, cx) = replayed(b"\x1b[?1002h\x1b[?1006h", cx);
    let inside = point(px(10.0), px(10.0));
    let none = Modifiers::default();
    cx.simulate_event(MouseMoveEvent {
        position: inside,
        pressed_button: Some(MouseButton::Left),
        modifiers: none,
    });
    cx.simulate_mouse_up(inside, MouseButton::Left, none);
    assert_eq!(
        sent(&terminal, cx),
        b"",
        "no drag and no release without a press"
    );
    cx.simulate_mouse_down(inside, MouseButton::Left, none);
    cx.simulate_event(MouseMoveEvent {
        position: point(px(30.0), px(10.0)),
        pressed_button: Some(MouseButton::Left),
        modifiers: Modifiers::shift(),
    });
    let report = String::from_utf8(sent(&terminal, cx)).expect("SGR reports are text");
    assert!(
        report.starts_with("\x1b[<0;") && report.contains("\x1b[<36;"),
        "the press, then its drag with Shift held: {report:?}"
    );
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
