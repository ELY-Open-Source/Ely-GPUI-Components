//! Adaptive diff gutters match the editor's strip.

use gpui::{
    Bounds, Context, IntoElement, ParentElement, Pixels, Render, Styled, TestAppContext,
    UniformListScrollHandle, VisualTestContext, Window, div, px,
};

use crate::{
    Blame, BlameColumn, BlameLayout, BlameView, DiffLayout, DiffSide, DiffViewer,
    editor::CodeEditor, theme::Theme,
};
use ely_core::layout::ScrollbarVisibility;

fn settle(cx: &mut VisualTestContext) {
    super::settle(cx);
}

fn bounds(cx: &mut VisualTestContext, selector: impl Into<String>) -> Option<Bounds<Pixels>> {
    let selector: &'static str = Box::leak(selector.into().into_boxed_str());
    cx.debug_bounds(selector)
}

fn editor_gutter(cx: &mut TestAppContext) -> (Bounds<Pixels>, Bounds<Pixels>) {
    let (_, cx) = cx.add_window_view(|window, cx| {
        CodeEditor::new("a\nb", window, cx)
            .gutter_strip(true)
            .adaptive_gutter(true)
            .read_only()
            .font_size(12.0)
    });
    settle(cx);
    (
        cx.debug_bounds("editor-gutter-0").expect("editor gutter"),
        cx.debug_bounds("editor-number-0-1")
            .expect("editor line number"),
    )
}

struct SplitParity {
    old: &'static str,
    new: &'static str,
    path: &'static str,
    folds: bool,
}

impl Render for SplitParity {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(640.0)).h(px(200.0)).child(
            DiffViewer::new("gutter-parity", self.path, self.old, self.new)
                .headless()
                .layout(DiffLayout::Split)
                .gutter_strip(true)
                .adaptive_gutter(true)
                .code_folds(self.folds)
                .font_size(12.0)
                .no_newline_note(false),
        )
    }
}

#[gpui::test]
fn split_adaptive_gutter_matches_read_only_editor(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (editor_gutter, editor_number) = editor_gutter(cx);
    let (diff_gutter, diff_number) = {
        let (_, cx) = cx.add_window_view(|_, _| SplitParity {
            old: "a\nb\n",
            new: "a\nc\n",
            path: "a.txt",
            folds: false,
        });
        settle(cx);
        let gutter = (0..20)
            .find_map(|ix| bounds(cx, format!("diff-gutter-left-{ix}")))
            .expect("split gutter draws");
        let number = (0..20)
            .find_map(|ix| bounds(cx, format!("diff-number-left-{ix}")))
            .expect("split number draws");
        (gutter, number)
    };
    let advance = editor_number.left() - editor_gutter.left();
    assert!(advance > px(2.0), "{advance:?}");
    assert!(
        (diff_gutter.size.width - editor_gutter.size.width).abs() <= px(1.0),
        "split gutter matches the editor: {diff_gutter:?} {editor_gutter:?}"
    );
    assert!(
        (diff_number.left() - diff_gutter.left() - advance).abs() <= px(1.0),
        "split left padding matches the editor: {diff_number:?} {diff_gutter:?} {advance:?}"
    );
    assert!(
        (diff_number.size.width - editor_number.size.width).abs() <= px(1.0),
        "number cells match the editor: {diff_number:?} {editor_number:?}"
    );
    assert!(
        (diff_number.size.width - advance * 2.0).abs() <= px(1.0),
        "number cell is two advances wide: {diff_number:?} {advance:?}"
    );
    assert!(
        (diff_gutter.right() - diff_number.right() - advance * 3.0).abs() <= px(1.0),
        "symmetry holds after the fold slot: {diff_gutter:?} {diff_number:?} {advance:?}"
    );
}

#[gpui::test]
fn adaptive_fold_slot_is_two_advances(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (editor_gutter, editor_number) = editor_gutter(cx);
    let advance = editor_number.left() - editor_gutter.left();
    let (_, cx) = cx.add_window_view(|_, _| SplitParity {
        old: "CREATE TABLE users (\n    id INT,\n    name TEXT\n);\n",
        new: "CREATE TABLE users (\n    id BIGINT,\n    name TEXT,\n    email TEXT\n);\n",
        path: "schema.sql",
        folds: true,
    });
    settle(cx);
    let slot = bounds(cx, "diff-code-fold-new-1").expect("fold control draws");
    assert!(
        (slot.size.width - advance * 2.0).abs() <= px(1.0),
        "adaptive fold slot is two advances: {slot:?} {advance:?}"
    );
}

struct UnifiedRows {
    old: &'static str,
    new: &'static str,
}

impl Render for UnifiedRows {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(640.0)).h(px(200.0)).child(
            DiffViewer::new("gutter-unified", "a.txt", self.old, self.new)
                .headless()
                .layout(DiffLayout::Unified)
                .gutter_strip(true)
                .adaptive_gutter(true)
                .font_size(12.0),
        )
    }
}

#[gpui::test]
fn unified_and_note_rows_keep_adaptive_gutter_padding(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (editor_gutter, editor_number) = editor_gutter(cx);
    let advance = editor_number.left() - editor_gutter.left();
    let (_, cx) = cx.add_window_view(|_, _| UnifiedRows {
        old: "a\nb\n",
        new: "a\nb",
    });
    settle(cx);
    let mut widths = Vec::new();
    let mut saw_note = false;
    let mut saw_line = false;
    for ix in 0..20 {
        let Some(gutter) = bounds(cx, format!("diff-gutter-{ix}")) else {
            continue;
        };
        let Some(old) = bounds(cx, format!("diff-number-{ix}-old")) else {
            continue;
        };
        let new = bounds(cx, format!("diff-number-{ix}-new")).expect("new number cell");
        let note = bounds(cx, format!("diff-note-{ix}")).is_some();
        let line = bounds(cx, format!("diff-text-{ix}")).is_some();
        if note {
            saw_note = true;
        }
        if line {
            saw_line = true;
        }
        assert!(
            (old.left() - gutter.left() - advance).abs() <= px(1.0),
            "row {ix} left padding: {old:?} {gutter:?} {advance:?}"
        );
        assert!(
            (old.size.width - advance * 2.0).abs() <= px(1.0)
                && (new.size.width - advance * 2.0).abs() <= px(1.0),
            "row {ix} number cells: {old:?} {new:?} {advance:?}"
        );
        assert!(
            new.left() - old.right() > px(1.0),
            "row {ix} separates old and new numbers: {old:?} {new:?}"
        );
        assert!(
            (gutter.right() - new.right() - advance * 3.0).abs() <= px(1.0),
            "row {ix} right padding and fold slot: {gutter:?} {new:?} {advance:?}"
        );
        widths.push(gutter.size.width);
    }
    assert!(saw_line, "a unified line row draws");
    assert!(saw_note, "a unified note row draws");
    for width in &widths[1..] {
        assert!(
            (*width - widths[0]).abs() <= px(1.0),
            "unified rows share a gutter width: {widths:?}"
        );
    }
}

#[derive(Default)]
struct Scrollable {
    scroll: UniformListScrollHandle,
}

impl Render for Scrollable {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let old = "x".repeat(600);
        let new = "y".to_string();
        let blame = Blame {
            commit: "a1".into(),
            author: "Ada".into(),
            when: "today".into(),
            subject: "first".into(),
            age: 0.0,
            avatar: None,
            timestamp: None,
            offset_minutes: 0,
        };
        let layout = BlameLayout::new().columns([BlameColumn::Author]);
        let old_blame = BlameView::sparse("old-blame", old.clone(), [Some(0)], [blame.clone()])
            .layout(layout.clone());
        let new_blame = BlameView::sparse(
            "new-blame",
            new.clone(),
            [Some(0)],
            [Blame {
                author: "Alexandria".into(),
                ..blame
            }],
        )
        .layout(layout);
        div()
            .w(px(900.0))
            .h(px(180.0))
            .flex()
            .flex_col()
            .gap_2()
            .child(diff_viewer(
                "scroll-split",
                DiffLayout::Split,
                &old,
                &new,
                &self.scroll,
                Some((old_blame.clone(), new_blame.clone())),
            ))
            .child(diff_viewer(
                "scroll-unified",
                DiffLayout::Unified,
                "",
                &old,
                &self.scroll,
                Some((old_blame, new_blame)),
            ))
    }
}

fn diff_viewer(
    id: &'static str,
    layout: DiffLayout,
    old: &str,
    new: &str,
    scroll: &UniformListScrollHandle,
    blame: Option<(BlameView, BlameView)>,
) -> gpui::AnyElement {
    let mut viewer = DiffViewer::new(id, "a.txt", old, new)
        .headless()
        .layout(layout)
        .gutter_strip(true)
        .adaptive_gutter(true)
        .font_size(12.0)
        .hunk_headers(false)
        .fold_controls(false)
        .track_scroll(scroll)
        .scrollbar_style(false, false, ScrollbarVisibility::Always);
    if let Some((old_blame, new_blame)) = blame {
        viewer = viewer
            .blame(DiffSide::Old, old_blame)
            .blame(DiffSide::New, new_blame);
    }
    div()
        .w(px(900.0))
        .h(px(160.0))
        .child(viewer)
        .into_any_element()
}

#[gpui::test]
fn adaptive_scroll_layout_aligns_tracks_with_padded_gutters(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let (_, cx) = cx.add_window_view(|_, _| Scrollable::default());
    settle(cx);
    let left = cx
        .debug_bounds("diff-scrollbar-x-1")
        .expect("left split track");
    let left_text = cx
        .debug_bounds("diff-text-left-0")
        .expect("left split text");
    assert!(
        (left.origin.x - left_text.origin.x).abs() <= px(0.5),
        "split left track meets its text: {left:?} {left_text:?}"
    );
    let right = cx
        .debug_bounds("diff-scrollbar-x-2")
        .expect("right split track");
    let right_text = cx
        .debug_bounds("diff-text-right-0")
        .expect("right split text");
    assert!(
        (right.origin.x - right_text.origin.x).abs() <= px(0.5),
        "split right track meets its text: {right:?} {right_text:?}"
    );
    let unified = cx
        .debug_bounds("diff-scrollbar-x-0")
        .expect("unified track");
    let unified_text = cx.debug_bounds("diff-text-0").expect("unified text");
    assert!(
        (unified.origin.x - unified_text.origin.x).abs() <= px(0.5),
        "unified track meets its text: {unified:?} {unified_text:?}"
    );
}
