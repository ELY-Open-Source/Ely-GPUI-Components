use gpui::{Modifiers, TestAppContext};

use super::{MarkdownMode, open, opened, press, text};

const TWO: &str = "First.\n\nSecond.\n";

#[gpui::test]
fn backspace_at_a_paragraphs_start_joins_the_one_above(cx: &mut TestAppContext) {
    let (document, cx) = open(TWO, MarkdownMode::Visual, cx);
    press(1, Modifiers::none(), cx);
    cx.simulate_keystrokes("home backspace");
    cx.run_until_parked();
    assert_eq!(text(&document, cx), "First.Second.\n");
    assert_eq!(opened(&document, cx), "First.Second.");
    cx.simulate_input("|");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(
        text(&document, cx),
        "First.|Second.\n",
        "the caret sits at the join"
    );
}

#[gpui::test]
fn a_join_keeps_what_was_typed_and_undoes_with_it(cx: &mut TestAppContext) {
    let (document, cx) = open(TWO, MarkdownMode::Visual, cx);
    press(1, Modifiers::none(), cx);
    cx.simulate_keystrokes("end");
    cx.simulate_input("!");
    cx.simulate_keystrokes("home backspace");
    cx.run_until_parked();
    assert_eq!(text(&document, cx), "First.Second.!\n");
    cx.simulate_keystrokes("secondary-z");
    cx.run_until_parked();
    assert_eq!(
        text(&document, cx),
        TWO,
        "the block's edit and the join are one step"
    );
}

#[gpui::test]
fn backspace_under_a_heading_leaves_both_blocks(cx: &mut TestAppContext) {
    let (document, cx) = open("# Title\n\nBody.\n", MarkdownMode::Visual, cx);
    press(1, Modifiers::none(), cx);
    cx.simulate_keystrokes("home backspace");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(text(&document, cx), "# Title\n\nBody.\n");
}

#[gpui::test]
fn a_join_that_would_read_as_a_list_is_refused(cx: &mut TestAppContext) {
    let (document, cx) = open("1\n\n. item\n", MarkdownMode::Visual, cx);
    press(1, Modifiers::none(), cx);
    cx.simulate_keystrokes("home backspace");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(
        text(&document, cx),
        "1\n\n. item\n",
        "both paragraphs stay as written"
    );
}

#[gpui::test]
fn a_join_that_would_make_a_reference_link_is_refused(cx: &mut TestAppContext) {
    let doc = "[词]\n\n[id]\n\n[id]: /target\n";
    let (document, cx) = open(doc, MarkdownMode::Visual, cx);
    press(1, Modifiers::none(), cx);
    cx.simulate_keystrokes("home backspace");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(text(&document, cx), doc, "the definition below decides");
}

#[gpui::test]
fn a_join_that_would_make_a_footnote_is_refused(cx: &mut TestAppContext) {
    let doc = "a[^\n\n1]\n\n[^1]: note\n";
    let (document, cx) = open(doc, MarkdownMode::Visual, cx);
    press(1, Modifiers::none(), cx);
    cx.simulate_keystrokes("home backspace");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(text(&document, cx), doc);
}

#[gpui::test]
fn a_definition_elsewhere_leaves_a_plain_join_alone(cx: &mut TestAppContext) {
    let (document, cx) = open(
        "First.\n\nSecond.\n\n[id]: /target\n",
        MarkdownMode::Visual,
        cx,
    );
    press(1, Modifiers::none(), cx);
    cx.simulate_keystrokes("home backspace");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(text(&document, cx), "First.Second.\n\n[id]: /target\n");
}

#[gpui::test]
fn the_check_reads_what_was_typed(cx: &mut TestAppContext) {
    let (document, cx) = open("1\n\nitem\n", MarkdownMode::Visual, cx);
    press(1, Modifiers::none(), cx);
    cx.simulate_keystrokes("home");
    cx.simulate_input(". ");
    cx.simulate_keystrokes("home backspace");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(
        text(&document, cx),
        "1\n\n. item\n",
        "typing made it a list"
    );
}
