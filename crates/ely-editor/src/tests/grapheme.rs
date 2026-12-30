//! Grapheme-safe editing, movement and visual columns.

use std::iter;

use gpui::{
    Bounds, EntityInputHandler as _, HighlightStyle, Hsla, Pixels, TestAppContext,
    VisualTestContext, px,
};

use super::editor;
use crate::{GhostText, InlayHint, cursor::Motion, layout::Shown, view::minimap_spans};

#[gpui::test]
fn arrows_and_deletion_keep_graphemes_whole(cx: &mut TestAppContext) {
    let emoji = "👩‍👩‍👧‍👦";
    let text = format!("xe\u{301}{emoji}y");
    let (editor, cx) = editor(&text, cx);
    editor.update(cx, |editor, cx| {
        let cluster_end = 1 + "e\u{301}".len();
        let emoji_end = cluster_end + emoji.len();
        editor.motion(Motion::Right, false, cx);
        assert_eq!(editor.primary().head, 1);
        editor.motion(Motion::Right, false, cx);
        assert_eq!(editor.primary().head, cluster_end);
        editor.motion(Motion::Right, false, cx);
        assert_eq!(editor.primary().head, emoji_end);
        editor.motion(Motion::Left, false, cx);
        assert_eq!(editor.primary().head, cluster_end);
        editor.motion(Motion::Right, false, cx);
        editor.delete_by(|buffer, at| buffer.previous(at)..at, cx);
        assert_eq!(editor.text(), "xe\u{301}y");
        editor.select(iter::once(1..1), cx);
        editor.delete_by(|buffer, at| at..buffer.next(at), cx);
        assert_eq!(editor.text(), "xy");
    });
}

#[gpui::test]
fn indent_follows_visual_columns_of_graphemes(cx: &mut TestAppContext) {
    let (editor, cx) = editor("😄x", cx);
    editor.update(cx, |editor, cx| {
        editor.select(iter::once("😄".len().."😄".len()), cx);
        editor.indent(cx);
        assert_eq!(editor.text(), "😄  x");
    });
}

#[gpui::test]
fn word_motion_keeps_grapheme_words_whole(cx: &mut TestAppContext) {
    let emoji = "👩‍👩‍👧‍👦";
    let text = format!("e\u{301} {emoji}z");
    let (editor, cx) = editor(&text, cx);
    editor.update(cx, |editor, cx| {
        let emoji_start = "e\u{301} ".len();
        let emoji_end = emoji_start + emoji.len();
        editor.select(iter::once(emoji_start..emoji_start), cx);
        editor.motion(Motion::WordRight, false, cx);
        assert_eq!(editor.primary().head, emoji_end);
        editor.motion(Motion::WordLeft, false, cx);
        assert_eq!(editor.primary().head, emoji_start);
        editor.motion(Motion::WordLeft, false, cx);
        assert_eq!(editor.primary().head, 0);
        editor.select(iter::once("e\u{301}".len().."e\u{301}".len()), cx);
        editor.delete_by(|buffer, at| buffer.word_start(at)..at, cx);
        assert_eq!(editor.text(), format!(" {emoji}z"));
    });
}

#[gpui::test]
fn vertical_motion_keeps_visual_columns_across_clusters(cx: &mut TestAppContext) {
    let first = "a\u{301}\t😄x\n";
    let second = "abcdefgh\n";
    let third = "a\u{301}b\n";
    let fourth = "abcdefgh";
    let text = format!("{first}{second}{third}{fourth}");
    let (editor, cx) = editor(&text, cx);
    editor.update(cx, |editor, cx| {
        let head = "a\u{301}\t😄".len();
        editor.select(iter::once(head..head), cx);
        editor.motion(Motion::Down, false, cx);
        assert_eq!(editor.primary().head, first.len() + 6);
        editor.motion(Motion::Down, false, cx);
        assert_eq!(
            editor.primary().head,
            first.len() + second.len() + "a\u{301}b".len()
        );
        editor.motion(Motion::Down, false, cx);
        assert_eq!(
            editor.primary().head,
            first.len() + second.len() + third.len() + 6
        );
        assert_eq!(editor.primary().goal, Some(6));
    });
}

#[gpui::test]
fn drawn_tab_stops_follow_grapheme_visual_columns(cx: &mut TestAppContext) {
    let source = "e\u{301}\t😄\tb";
    let expanded = "e\u{301}   😄  b";
    let text = format!("{source}\n{expanded}");
    let (editor, cx) = editor(&text, cx);
    cx.run_until_parked();
    let x = |offset: usize, cx: &mut VisualTestContext| -> Pixels {
        editor.update_in(cx, |editor, window, cx| {
            editor
                .bounds_for_range(offset..offset, Bounds::default(), window, cx)
                .expect("a drawn caret")
                .origin
                .x
        })
    };
    let after_combining = "e\u{301}".encode_utf16().count();
    let after_first_tab = after_combining + 1;
    let after_emoji = after_first_tab + "😄".encode_utf16().count();
    let after_second_tab = after_emoji + 1;
    let expected = format!("{source}\n").encode_utf16().count();
    let expanded_after_emoji = expected
        + expanded[..expanded.find('😄').expect("emoji")]
            .encode_utf16()
            .count()
        + "😄".encode_utf16().count();
    let expanded_after_second_tab = expanded_after_emoji + 2;
    for (actual, expected) in [
        (after_combining, expected + after_combining),
        (after_first_tab, expected + after_combining + 3),
        (after_emoji, expanded_after_emoji),
        (after_second_tab, expanded_after_second_tab),
    ] {
        let actual = x(actual, cx);
        let expected = x(expected, cx);
        assert!(
            (actual - expected).abs() < px(0.05),
            "tab stops must render at the same x as their visual spaces: {actual:?} vs {expected:?}"
        );
    }
}

#[gpui::test]
fn select_and_edit_reject_mid_grapheme_offsets(cx: &mut TestAppContext) {
    let text = "ae\u{301}b";
    let (editor, cx) = editor(text, cx);
    editor.update(cx, |editor, cx| {
        let range = "ae".len().."ae".len();
        let before = editor.primary();
        editor.select(iter::once(range.clone()), cx);
        assert_eq!(
            editor.primary(),
            before,
            "mid-grapheme selection is refused"
        );
        editor.edit(iter::once((range, "x".into())), cx);
        assert_eq!(editor.text(), text, "mid-grapheme edit is refused");
    });
}

#[test]
fn minimap_spans_use_visual_columns() {
    let text = "😄a\u{301}b";
    let emoji = "😄".len();
    let style = HighlightStyle {
        color: Some(Hsla::default()),
        ..HighlightStyle::default()
    };
    let shown = Shown::new(
        text,
        Vec::new(),
        vec![(0..emoji, style), (emoji..text.len(), style)],
    )
    .with_tabs(4);
    let spans: Vec<(usize, usize)> = minimap_spans(&shown)
        .into_iter()
        .map(|(start, len, _)| (start, len))
        .collect();
    assert_eq!(spans, vec![(0, 2), (2, 2)]);
}

#[gpui::test]
fn a_carriage_return_and_its_line_feed_are_one_step(cx: &mut TestAppContext) {
    let (editor, cx) = editor("a\r\nb", cx);
    editor.update(cx, |editor, cx| {
        assert_eq!(editor.buffer().line(0), "a");
        editor.motion(Motion::LineEnd, false, cx);
        assert_eq!(editor.primary().head, 1, "the line ends before its break");
        editor.motion(Motion::Right, false, cx);
        assert_eq!(editor.primary().head, 3);
        editor.motion(Motion::Left, false, cx);
        assert_eq!(editor.primary().head, 1);
        editor.edit(iter::once((2..3, String::new())), cx);
        assert_eq!(editor.text(), "a\r\nb", "half a break is refused");
        editor.delete_by(|buffer, at| at..buffer.next(at), cx);
        assert_eq!(editor.text(), "ab", "a break goes whole");
    });
}

#[gpui::test]
fn vertical_motion_over_wrapped_rows_keeps_visual_columns(cx: &mut TestAppContext) {
    for (first, head, down) in [("😄x", "😄".len(), 2), ("e\u{301}x", "e\u{301}".len(), 1)] {
        let text = format!("{first}\nabcdef");
        let (editor, cx) = editor(&text, cx);
        editor.update(cx, |editor, cx| editor.set_soft_wrap(true, cx));
        cx.run_until_parked();
        editor.update(cx, |editor, cx| {
            editor.select(iter::once(head..head), cx);
            editor.motion(Motion::Down, false, cx);
            assert_eq!(editor.primary().head, first.len() + 1 + down, "{first}");
            editor.motion(Motion::Up, false, cx);
            assert_eq!(editor.primary().head, head, "{first}");
        });
    }
}

#[gpui::test]
fn select_next_passes_a_match_inside_a_grapheme(cx: &mut TestAppContext) {
    let text = "e e\u{301} e";
    let (editor, cx) = editor(text, cx);
    editor.update(cx, |editor, cx| {
        editor.select(iter::once(0..1), cx);
        editor.select_next(cx);
        assert_eq!(editor.primary().range(), text.len() - 1..text.len());
        assert_eq!(editor.selections().len(), 2);
    });
}

#[gpui::test]
fn input_over_part_of_a_grapheme_is_refused_outside_its_composition(cx: &mut TestAppContext) {
    let text = "ae\u{301}b";
    let (editor, cx) = editor(text, cx);
    editor.update_in(cx, |editor, window, cx| {
        editor.replace_text_in_range(Some(1..2), "x", window, cx);
        assert_eq!(editor.text(), text, "the accent would be left alone");
        editor.replace_text_in_range(Some(1..3), "x", window, cx);
        assert_eq!(editor.text(), "axb", "a whole grapheme is replaced");
        editor.select(iter::once(1..1), cx);
        editor.replace_and_mark_text_in_range(None, "\u{301}", None, window, cx);
        assert_eq!(editor.text(), "a\u{301}xb");
        editor.replace_text_in_range(Some(1..2), "\u{302}", window, cx);
        assert_eq!(editor.text(), "a\u{302}xb", "a composition ends inside one");
    });
}

#[gpui::test]
fn select_next_finds_a_whole_match_that_overlaps_a_refused_one(cx: &mut TestAppContext) {
    for (text, first, next) in [
        ("\n\nx\r\n\n\n", 0..2, 5..7),
        ("x\r\n\n\ny\n\n", 6..8, 3..5),
    ] {
        let (editor, cx) = editor(text, cx);
        editor.update(cx, |editor, cx| {
            editor.select(iter::once(first), cx);
            editor.select_next(cx);
            assert_eq!(editor.primary().range(), next, "{text:?}");
        });
    }
}

#[gpui::test]
fn notes_inside_a_line_break_are_refused(cx: &mut TestAppContext) {
    let (editor, cx) = editor("a\r\nb", cx);
    for ghost in ["one", "one\ntwo"] {
        for (offset, kept) in [(2, false), (1, true)] {
            editor.update(cx, |editor, cx| {
                editor.set_ghost_text(
                    Some(GhostText {
                        offset,
                        text: ghost.into(),
                    }),
                    cx,
                );
                assert_eq!(editor.marks.ghost.is_some(), kept, "{ghost:?} at {offset}");
            });
            cx.run_until_parked();
        }
    }
    editor.update(cx, |editor, cx| {
        let hint = |offset| InlayHint {
            offset,
            text: "hint".into(),
        };
        editor.set_inlay_hints(vec![hint(1), hint(2)], cx);
        assert_eq!(editor.marks.hints, vec![hint(1)]);
    });
}

#[gpui::test]
fn lines_pasted_at_each_cursor_leave_their_breaks_behind(cx: &mut TestAppContext) {
    let (editor, cx) = editor("a\r\nb\r\n", cx);
    editor.update(cx, |editor, cx| {
        editor.select([1..1, 4..4], cx);
        editor.paste("x\r\ny", cx);
        assert_eq!(editor.text(), "ax\r\nby\r\n");
        let heads: Vec<usize> = editor.selections().iter().map(|it| it.head).collect();
        assert_eq!(heads, [2, 6], "no caret sits inside a break");
    });
}

#[gpui::test]
fn the_last_line_pasted_at_each_cursor_keeps_its_lone_return(cx: &mut TestAppContext) {
    let (editor, cx) = editor("a\nb", cx);
    editor.update(cx, |editor, cx| {
        editor.select([1..1, 3..3], cx);
        editor.paste("x\ny\r", cx);
        assert_eq!(editor.text(), "ax\nby\r");
    });
}

#[gpui::test]
fn a_caret_rests_past_the_grapheme_its_insert_joined(cx: &mut TestAppContext) {
    let (editor, cx) = editor("\u{301}b", cx);
    editor.update(cx, |editor, cx| {
        editor.type_text("e", cx);
        assert_eq!(editor.primary().head, "e\u{301}".len());
        editor.delete_by(|buffer, at| buffer.previous(at)..at, cx);
        assert_eq!(editor.text(), "b", "Backspace takes the whole grapheme");
    });
}

#[gpui::test]
fn a_caret_kept_as_a_comment_goes_rests_past_what_joined(cx: &mut TestAppContext) {
    let (editor, cx) = editor(" // \u{301}x", cx);
    editor.update(cx, |editor, cx| {
        editor.select(iter::once(1..1), cx);
        editor.toggle_comment(cx);
        assert_eq!(editor.text(), " \u{301}x");
        assert_eq!(editor.primary().head, " \u{301}".len());
    });
}

#[gpui::test]
fn a_ghost_stays_out_of_a_break_an_edit_rewrote(cx: &mut TestAppContext) {
    let (editor, cx) = editor("a\r\nb", cx);
    editor.update(cx, |editor, cx| {
        let ghost = GhostText {
            offset: 1,
            text: "one\ntwo".into(),
        };
        editor.set_ghost_text(Some(ghost.clone()), cx);
        editor.edit([(0..1, "a\r".into()), (1..3, "\n".into())], cx);
        assert_eq!(editor.text(), "a\r\nb");
        assert_eq!(editor.marks.ghost, Some(ghost));
    });
    cx.run_until_parked();
}

#[gpui::test]
fn undo_puts_no_caret_inside_a_grapheme(cx: &mut TestAppContext) {
    let (editor, cx) = editor("e\u{301}b", cx);
    editor.update(cx, |editor, cx| {
        let ghost = GhostText {
            offset: 1,
            text: "X".into(),
        };
        editor.set_ghost_text(Some(ghost), cx);
        editor.indent(cx);
        editor.undo(cx);
        assert_eq!(editor.text(), "e\u{301}b");
        assert_eq!(editor.primary().head, "e\u{301}".len());
    });
}

#[gpui::test]
fn home_stops_past_an_indent_an_accent_joined(cx: &mut TestAppContext) {
    let (editor, cx) = editor(" \u{301}x", cx);
    editor.update(cx, |editor, cx| {
        editor.motion(Motion::LineEnd, false, cx);
        for head in [" \u{301}".len(), 0, " \u{301}".len()] {
            editor.motion(Motion::LineStart, false, cx);
            assert_eq!(editor.primary().head, head);
        }
        editor.insert("y", false, cx);
        editor.undo(cx);
        assert_eq!(editor.primary().head, " \u{301}".len());
    });
}

#[gpui::test]
fn a_comment_after_another_space_is_not_cut(cx: &mut TestAppContext) {
    for text in ["\u{3000}//x", "\r//x"] {
        let (editor, cx) = editor(text, cx);
        editor.update(cx, |editor, cx| {
            editor.toggle_comment(cx);
            assert_eq!(editor.text(), format!("// {text}"));
            editor.toggle_comment(cx);
            assert_eq!(editor.text(), text);
        });
    }
}

/// Seeded draws below a bound, the same on every machine.
fn draws(mut state: u64) -> impl FnMut(usize) -> usize {
    move |below| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) as usize % below
    }
}

/// Text that joins what it lands beside.
fn joining(draw: &mut impl FnMut(usize) -> usize, most: usize) -> String {
    const PIECES: [&str; 15] = [
        "a",
        "b ",
        " ",
        "\t",
        "(",
        "// ",
        "\n",
        "\r",
        "\r\n",
        "\u{301}",
        "\u{200d}",
        "👩",
        "\u{1f3fd}",
        "\u{1f1ef}",
        "\u{600}",
    ];
    let count = draw(most + 1);
    (0..count).map(|_| PIECES[draw(PIECES.len())]).collect()
}

#[gpui::test]
fn random_edits_leave_every_place_whole(cx: &mut TestAppContext) {
    let (editor, cx) = editor("", cx);
    for seed in 0..200 {
        let mut draw = draws(seed);
        let text = joining(&mut draw, 12);
        editor.update(cx, |editor, cx| editor.set_text(text, cx));
        for step in 0..12 {
            let (before, kind) = editor.update_in(cx, |editor, window, cx| {
                let len = editor.buffer().len();
                let whole: Vec<usize> = (0..=len)
                    .filter(|at| editor.buffer().is_grapheme_boundary(*at))
                    .collect();
                let at = |draw: &mut dyn FnMut(usize) -> usize| whole[draw(whole.len())];
                let hints = (0..3).map(|_| InlayHint {
                    offset: at(&mut draw),
                    text: "hint".into(),
                });
                let hints = hints.collect();
                editor.set_inlay_hints(hints, cx);
                let ghost = ["one", "one\ntwo"][draw(2)];
                let ghost = GhostText {
                    offset: at(&mut draw),
                    text: ghost.into(),
                };
                editor.set_ghost_text(Some(ghost), cx);
                // A wash may start and end inside either.
                let cuts: Vec<usize> = (0..=len)
                    .filter(|at| editor.text().is_char_boundary(*at))
                    .collect();
                let (one, other) = (cuts[draw(cuts.len())], cuts[draw(cuts.len())]);
                let wash = one.min(other)..one.max(other);
                editor.set_backgrounds(vec![(wash, Hsla::default())], cx);
                let mut ranges: Vec<_> = (0..1 + draw(3))
                    .map(|_| (at(&mut draw), at(&mut draw)))
                    .map(|(a, b)| a.min(b)..a.max(b))
                    .collect();
                if draw(3) > 0 {
                    ranges = ranges.iter().map(|it| it.end..it.end).collect();
                }
                editor.select(ranges, cx);
                let before = editor.text().to_string();
                let kind = draw(14);
                let text = joining(&mut draw, 3);
                match kind {
                    0 => editor.type_text(&text, cx),
                    1 => editor.insert(&text, false, cx),
                    2 => editor.paste(&format!("{text}\n{}", joining(&mut draw, 2)), cx),
                    3 => editor.delete_by(|buffer, at| buffer.previous(at)..at, cx),
                    4 => editor.delete_by(|buffer, at| at..buffer.next(at), cx),
                    5 => editor.newline(cx),
                    6 => editor.indent(cx),
                    7 => editor.outdent(cx),
                    8 => editor.toggle_comment(cx),
                    9 => editor.undo(cx),
                    10 => editor.redo(cx),
                    13 => editor.motion(Motion::LineStart, false, cx),
                    11 => {
                        let end = text.encode_utf16().count();
                        let inner = draw(end + 1);
                        let inner = Some(inner..inner);
                        editor.replace_and_mark_text_in_range(None, &text, inner, window, cx);
                    }
                    // The same text, written in two pieces cut anywhere.
                    _ => {
                        let mut cuts = [at(&mut draw), at(&mut draw), at(&mut draw)];
                        cuts.sort_unstable();
                        let [start, middle, end] = cuts;
                        let mut split = start + draw(end - start + 1);
                        while !before.is_char_boundary(split) {
                            split += 1;
                        }
                        let first = (start..middle, before[start..split].to_string());
                        let second = (middle..end, before[split..end].to_string());
                        editor.edit([first, second], cx);
                        assert_eq!(editor.text(), before, "seed {seed}, step {step}");
                    }
                }
                (before, kind)
            });
            cx.run_until_parked();
            editor.read_with(cx, |editor, _| {
                let carets = editor
                    .selections()
                    .iter()
                    .flat_map(|it| [it.anchor, it.head]);
                let hints = editor.marks.hints.iter().map(|hint| hint.offset);
                let ghost = editor.marks.ghost.iter().map(|ghost| ghost.offset);
                for place in carets.chain(hints).chain(ghost) {
                    assert!(
                        editor.buffer().is_grapheme_boundary(place),
                        "seed {seed}, step {step}, edit {kind}: {place} in {:?}, once {before:?}",
                        editor.text()
                    );
                }
            });
        }
    }
}
