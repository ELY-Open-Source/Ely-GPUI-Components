//! Horizontal scrolling: the shared handle spans the widest unwrapped row.

use gpui::{
    AppContext as _, Bounds, Context, Entity, EntityInputHandler, FontWeight, IntoElement,
    ParentElement as _, Pixels, Render, Styled as _, TestAppContext, VisualTestContext, Window,
    point, px,
};

use crate::CodeEditor;
use crate::cursor::Motion;
use crate::layout::Row;
use crate::theme::{ActiveTheme, Theme};

struct Boxed {
    editor: Entity<CodeEditor>,
    width: Pixels,
    height: Pixels,
}

impl Render for Boxed {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::div()
            .w(self.width)
            .h(self.height)
            .child(self.editor.clone())
    }
}

fn boxed(
    text: String,
    cx: &mut TestAppContext,
) -> (Entity<Boxed>, Entity<CodeEditor>, &mut VisualTestContext) {
    cx.update(Theme::init);
    let (view, cx) = cx.add_window_view(move |window, cx| Boxed {
        editor: cx.new(|cx| {
            CodeEditor::new(text, window, cx)
                .font_size(10.0)
                .font_weight(FontWeight::BLACK)
                .line_height(1.0)
        }),
        width: px(480.0),
        height: px(240.0),
    });
    let editor = view.read_with(cx, |view, _| view.editor.clone());
    draw(cx);
    (view, editor, cx)
}

fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

#[gpui::test]
fn both_axes_share_extent_and_clamp_without_wrapping(cx: &mut TestAppContext) {
    let long = format!("{}END", "a".repeat(500));
    let mut lines = vec!["short".to_string(); 80];
    lines[60] = long;
    let (view, editor, cx) = boxed(lines.join("\n"), cx);
    let handle = editor.read_with(cx, |editor, _| editor.scroll_handle());
    assert!(
        handle.max_offset().x > px(1000.0),
        "an offscreen long line supplies the width"
    );
    assert!(handle.max_offset().y > px(240.0));
    let initial = cx
        .debug_bounds("editor-line-0")
        .expect("the first line is drawn");
    assert_eq!(
        initial.size.height,
        px(10.0),
        "configured pixels and leading define the actual row slot"
    );
    editor.read_with(cx, |editor, _| {
        assert_eq!(
            editor
                .frame
                .rows
                .iter()
                .filter(|row| matches!(row, Row::Line(_)))
                .count(),
            80
        );
    });
    cx.simulate_event(gpui::ScrollEvent {
        position: initial.origin + point(px(200.0), px(10.0)),
        delta: gpui::ScrollDelta::Pixels(point(-px(150.0), Pixels::ZERO)),
        ..Default::default()
    });
    draw(cx);
    assert!(
        handle.offset().x < Pixels::ZERO,
        "a horizontal wheel updates the shared handle"
    );
    editor.update(cx, |_, cx| {
        handle.set_offset(point(-handle.max_offset().x, Pixels::ZERO));
        cx.notify();
    });
    draw(cx);
    assert_eq!(
        cx.debug_bounds("editor-line-0"),
        Some(initial),
        "the gutter and code clip stay in place at maximum X"
    );
    editor.update(cx, |editor, cx| {
        editor.scroll_line_to_top(60);
        cx.notify();
    });
    draw(cx);
    assert!(handle.offset().y < Pixels::ZERO);
    assert!(
        (handle.offset().x + handle.max_offset().x).abs() < px(0.1),
        "Y navigation preserves X: offset={:?}, max={:?}",
        handle.offset(),
        handle.max_offset(),
    );
    let compact_extent = handle.max_offset();
    let selection = editor.read_with(cx, |editor, _| editor.selections().to_vec());
    editor.update(cx, |editor, cx| {
        let family = cx.theme().mono_family.clone();
        editor.set_typography(family, 16.0, FontWeight::NORMAL, 1.5, cx);
    });
    draw(cx);
    assert!(
        handle.max_offset().x > compact_extent.x,
        "a live font resize reshapes the cached longest line"
    );
    assert!(
        handle.max_offset().y > compact_extent.y,
        "line-height updates the vertical extent too"
    );
    assert!(
        handle.offset().x < Pixels::ZERO && handle.offset().y < Pixels::ZERO,
        "changing typography does not reset scrolling"
    );
    editor.read_with(cx, |editor, _| {
        assert_eq!(editor.selections(), selection.as_slice())
    });
    editor.update(cx, |editor, cx| {
        handle.set_offset(point(-px(100000.0), -px(100000.0)));
        let family = cx.theme().mono_family.clone();
        editor.set_typography(family, 10.0, FontWeight::BLACK, 1.0, cx);
    });
    draw(cx);
    assert_eq!(
        handle.max_offset(),
        compact_extent,
        "shrinking the font restores both measured ranges"
    );
    assert!((handle.offset().x + compact_extent.x).abs() < px(0.1));
    assert!(
        (handle.offset().y + compact_extent.y).abs() < px(0.1),
        "stale offsets clamp against the new row height"
    );
    editor.update(cx, |_, cx| {
        handle.set_offset(-handle.max_offset());
        cx.notify();
    });
    draw(cx);
    let last = cx
        .debug_bounds("editor-line-79")
        .expect("the final line is drawn");
    assert!(
        last.bottom() <= handle.bounds().bottom() - px(15.0),
        "the last row clears a horizontal track"
    );
    editor.update(cx, |editor, cx| {
        handle.set_offset(point(-px(100000.0), -px(100000.0)));
        editor.set_text("x", cx);
    });
    draw(cx);
    assert_eq!(handle.max_offset(), point(Pixels::ZERO, Pixels::ZERO));
    assert_eq!(
        handle.offset(),
        point(Pixels::ZERO, Pixels::ZERO),
        "both stale offsets clamp after content shrink"
    );
    editor.update(cx, |editor, cx| editor.set_text("b".repeat(200), cx));
    draw(cx);
    editor.update(cx, |_, cx| {
        handle.set_offset(point(-handle.max_offset().x, Pixels::ZERO));
        cx.notify();
    });
    view.update(cx, |view, cx| {
        view.width = px(10000.0);
        cx.notify();
    });
    draw(cx);
    assert_eq!(handle.max_offset().x, Pixels::ZERO);
    assert_eq!(handle.offset().x, Pixels::ZERO, "a wider viewport clamps X");
}

#[gpui::test]
fn end_and_home_reveal_the_caret_without_mutating_read_only_text(cx: &mut TestAppContext) {
    let text = format!("{}END", "a".repeat(500));
    let (_, editor, cx) = boxed(text.clone(), cx);
    editor.update(cx, |editor, cx| {
        editor.set_read_only(true, cx);
        editor.motion(Motion::LineEnd, false, cx);
    });
    draw(cx);
    editor.update_in(cx, |editor, window, cx| {
        let handle = editor.scroll_handle();
        assert!(handle.offset().x < Pixels::ZERO);
        let end = text.encode_utf16().count();
        let caret = editor
            .bounds_for_range(end..end, Bounds::default(), window, cx)
            .expect("the end caret is drawn");
        assert!(
            caret.right() <= handle.bounds().right() - px(15.0),
            "the end caret clears a scrollbar overlay: {caret:?}"
        );
        let gutter_right =
            handle.bounds().left() + editor.metrics.advance * editor.gutter_columns() as f32;
        assert!(caret.left() >= gutter_right);
        editor.type_text("changed", cx);
        editor.undo(cx);
        assert_eq!(editor.text(), text);
        editor.motion(Motion::LineStart, false, cx);
    });
    draw(cx);
    assert_eq!(
        editor.read_with(cx, |editor, _| editor.scroll_handle().offset().x),
        Pixels::ZERO
    );
}

#[gpui::test]
fn scrolled_wide_tabbed_text_keeps_pointer_selection_and_ime_aligned(cx: &mut TestAppContext) {
    let prefix = "a".repeat(100);
    let text = format!("{prefix}\t测😄e\u{301}XYZ");
    let (_, editor, cx) = boxed(text.clone(), cx);
    editor.update_in(cx, |editor, window, cx| {
        editor.set_read_only(true, cx);
        window.focus(&editor.focus.clone(), cx);
        editor.motion(Motion::LineEnd, false, cx);
    });
    draw(cx);
    let (start, end, y) = editor.update_in(cx, |editor, window, cx| {
        let (shown, _) = editor.measured(0, window, cx);
        assert!(
            !shown.text.contains('\t'),
            "tabs use the same expanded text for shaping and painting"
        );
        for (at, _) in text.char_indices().chain([(text.len(), '\0')]) {
            let column = text[..at].chars().count();
            let drawn = shown.column(&text, column);
            assert_eq!(
                shown.back(&text, drawn),
                column,
                "the source column round-trips at byte {at}"
            );
        }
        let from = prefix.len() + 1;
        let to = from + "测😄".len();
        let from_utf16 = text[..from].encode_utf16().count();
        let to_utf16 = text[..to].encode_utf16().count();
        let a = editor
            .bounds_for_range(from_utf16..from_utf16, Bounds::default(), window, cx)
            .unwrap();
        let b = editor
            .bounds_for_range(to_utf16..to_utf16, Bounds::default(), window, cx)
            .unwrap();
        let y = a.origin.y + editor.metrics.line / 2.0;
        assert_eq!(
            editor.character_index_for_point(point(a.origin.x, y), window, cx),
            Some(from_utf16)
        );
        assert_eq!(
            editor.offset_in(0, (0, None), a.origin.x, window, cx),
            Some(from)
        );
        assert_eq!(
            editor.offset_in(0, (0, None), b.origin.x, window, cx),
            Some(to)
        );
        (a.origin.x, b.origin.x, y)
    });
    cx.simulate_mouse_down(
        point(start, y),
        gpui::MouseButton::Left,
        gpui::Modifiers::none(),
    );
    cx.simulate_mouse_move(
        point(end, y),
        Some(gpui::MouseButton::Left),
        gpui::Modifiers::none(),
    );
    cx.simulate_mouse_up(
        point(end, y),
        gpui::MouseButton::Left,
        gpui::Modifiers::none(),
    );
    editor.update(cx, |editor, cx| {
        assert_eq!(&editor.text()[editor.primary().range()], "测😄");
        editor.type_text("changed", cx);
        assert_eq!(
            editor.text(),
            text,
            "read-only selection cannot mutate the preview"
        );
        editor.copy(cx);
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()),
            Some("测😄".to_string())
        );
    });
}

#[gpui::test]
fn soft_wrap_turns_off_horizontal_scroll_and_restores_it(cx: &mut TestAppContext) {
    let text = format!("{}END", "a".repeat(500));
    let (_, editor, cx) = boxed(text, cx);
    let handle = editor.read_with(cx, |editor, _| editor.scroll_handle());
    assert!(handle.max_offset().x > px(1000.0));
    editor.update(cx, |_, cx| {
        handle.set_offset(point(-handle.max_offset().x, Pixels::ZERO));
        cx.notify();
    });
    draw(cx);
    assert!(handle.offset().x < Pixels::ZERO);
    editor.update(cx, |editor, cx| editor.set_soft_wrap(true, cx));
    draw(cx);
    assert_eq!(handle.offset().x, Pixels::ZERO);
    assert_eq!(handle.max_offset().x, Pixels::ZERO);
    editor.update(cx, |editor, cx| {
        assert!(
            editor
                .frame
                .rows
                .iter()
                .any(|row| matches!(row, Row::Wrap(..)))
        );
        editor.set_soft_wrap(false, cx);
    });
    draw(cx);
    assert_eq!(handle.offset().x, Pixels::ZERO);
    assert!(handle.max_offset().x > px(1000.0));
}

#[gpui::test]
fn replacing_or_resetting_text_reveals_the_new_start_horizontally(cx: &mut TestAppContext) {
    let (_, editor, cx) = boxed("a".repeat(500), cx);
    let handle = editor.read_with(cx, |editor, _| editor.scroll_handle());
    editor.update(cx, |_, cx| {
        handle.set_offset(point(-handle.max_offset().x, Pixels::ZERO));
        cx.notify();
    });
    draw(cx);
    assert!(handle.offset().x < Pixels::ZERO);
    editor.update(cx, |editor, cx| editor.set_text("b".repeat(500), cx));
    draw(cx);
    assert_eq!(handle.offset().x, Pixels::ZERO);
    editor.update(cx, |_, cx| {
        handle.set_offset(point(-handle.max_offset().x, Pixels::ZERO));
        cx.notify();
    });
    draw(cx);
    assert!(handle.offset().x < Pixels::ZERO);
    editor.update(cx, |editor, cx| editor.reset("c".repeat(500), cx));
    draw(cx);
    assert_eq!(handle.offset().x, Pixels::ZERO);
}

#[gpui::test]
fn a_gutter_column_moves_unwrapped_text_where_wrapped_text_starts(cx: &mut TestAppContext) {
    let (_, editor, cx) = boxed("short line".into(), cx);
    editor.update(cx, |editor, cx| {
        let column: Box<dyn crate::GutterColumn> = Box::new(super::FixedColumn);
        editor.set_gutter_column(Some(column), cx);
        editor.set_soft_wrap(true, cx);
    });
    draw(cx);
    let painted = editor.read_with(cx, |editor, _| editor.text_left());
    editor.update(cx, |editor, cx| editor.set_soft_wrap(false, cx));
    draw(cx);
    let unwrapped = editor.read_with(cx, |editor, _| (editor.text_left(), editor.metrics.left));
    assert_eq!(
        unwrapped,
        (painted, painted),
        "both modes start the text past the column"
    );
}

#[gpui::test]
fn an_edit_that_brings_a_hint_onto_a_long_line_widens_the_view(cx: &mut TestAppContext) {
    let long = "x".repeat(40);
    let (_view, editor, cx) = boxed(format!("\n{long}\n"), cx);
    let draw = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    };
    editor.update(cx, |editor, cx| {
        let hint = crate::InlayHint {
            offset: 0,
            text: "h".repeat(200).into(),
        };
        editor.set_inlay_hints(vec![hint], cx);
    });
    draw(cx);
    let before = editor.read_with(cx, |editor, _| editor.content_width());
    editor.update(cx, |editor, cx| editor.edit([(0..1, String::new())], cx));
    draw(cx);
    let after = editor.read_with(cx, |editor, _| editor.content_width());
    assert!(after > before, "{after:?} <= {before:?}");
}

/// A column a quarter pixel past a whole width.
struct QuarterColumn;

impl crate::GutterColumn for QuarterColumn {
    fn width(&self, _: Pixels, _: Pixels, _: &Window, _: &gpui::App) -> Pixels {
        px(40.25)
    }

    fn render(
        &self,
        _: Option<usize>,
        width: Pixels,
        _: Pixels,
        _: Pixels,
        _: &Window,
        _: &gpui::App,
    ) -> gpui::AnyElement {
        gpui::div().w(width).h_full().into_any_element()
    }
}

#[gpui::test]
fn a_row_wider_only_before_snapping_scrolls_down_on_a_sideways_wheel(cx: &mut TestAppContext) {
    let mut lines = vec!["short".to_string(); 80];
    lines[0] = "x".repeat(40);
    let (view, editor, cx) = boxed(lines.join("\n"), cx);
    editor.update(cx, |editor, cx| {
        let column: Box<dyn crate::GutterColumn> = Box::new(QuarterColumn);
        editor.set_gutter_column(Some(column), cx);
    });
    draw(cx);
    let width = f32::from(editor.read_with(cx, |editor, _| editor.content_width()));
    let fraction = width - width.floor();
    assert!(fraction > 0.0 && fraction < 0.5, "{width}");
    let handle = editor.read_with(cx, |editor, _| editor.scroll_handle());
    let shown = handle.bounds().size.width;
    view.update(cx, |view, cx| {
        view.width += px(width.floor()) - shown;
        cx.notify();
    });
    draw(cx);
    assert_eq!(handle.bounds().size.width, px(width.floor()));
    assert_eq!(
        handle.max_offset().x,
        Pixels::ZERO,
        "nothing to scroll sideways"
    );
    cx.simulate_event(gpui::ScrollEvent {
        position: handle.bounds().center(),
        delta: gpui::ScrollDelta::Pixels(point(-px(60.0), Pixels::ZERO)),
        ..Default::default()
    });
    draw(cx);
    assert!(handle.offset().y < Pixels::ZERO, "the wheel scrolled down");
}

#[gpui::test]
fn a_custom_highlighter_runs_only_for_rows_drawn_or_changed(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let calls = std::rc::Rc::new(std::cell::Cell::new(0usize));
    let text: String = (0..400).map(|line| format!("line {line}\n")).collect();
    let counted = calls.clone();
    let (view, cx) = cx.add_window_view(move |window, cx| Boxed {
        editor: cx.new(|cx| {
            CodeEditor::new(text, window, cx).highlighter(move |_, _| {
                counted.set(counted.get() + 1);
                Vec::new()
            })
        }),
        width: px(480.0),
        height: px(240.0),
    });
    let editor = view.read_with(cx, |view, _| view.editor.clone());
    draw(cx);
    calls.set(0);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert!(
        calls.get() < 100,
        "an unchanged frame ran it {} times",
        calls.get()
    );
    calls.set(0);
    editor.update(cx, |editor, cx| editor.edit([(0..0, "x".to_string())], cx));
    draw(cx);
    assert!(
        calls.get() < 100,
        "a one-letter edit ran it {} times",
        calls.get()
    );
}
