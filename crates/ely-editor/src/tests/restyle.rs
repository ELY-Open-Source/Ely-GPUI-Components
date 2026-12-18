//! A host's highlighter that changes its weights while the text stays.

use std::{borrow::Cow, cell::Cell, rc::Rc, sync::Arc};

use gpui::{
    AppContext as _, Bounds, Context, DevicePixels, Entity, Font, FontId, FontMetrics, FontRun,
    FontWeight, GlyphId, IntoElement, LineLayout, NoopTextSystem, ParentElement as _, Pixels,
    PlatformTextSystem, Render, RenderGlyphParams, ScrollStrategy, Size, Styled as _,
    TestAppContext, TestDispatcher, TextRenderingMode, VisualTestContext, Window, px,
};

use crate::{CodeEditor, GhostText, forms::Highlight, theme::Theme};

const BOLD: FontId = FontId(2);

/// Gpui's test text, a line with bold in it twice as wide.
struct WideBold;

impl PlatformTextSystem for WideBold {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> gpui::Result<()> {
        NoopTextSystem.add_fonts(fonts)
    }

    fn all_font_names(&self) -> Vec<String> {
        NoopTextSystem.all_font_names()
    }

    fn font_id(&self, descriptor: &Font) -> gpui::Result<FontId> {
        match descriptor.weight >= FontWeight::BOLD {
            true => Ok(BOLD),
            false => NoopTextSystem.font_id(descriptor),
        }
    }

    fn font_metrics(&self, font_id: FontId) -> FontMetrics {
        NoopTextSystem.font_metrics(font_id)
    }

    fn typographic_bounds(&self, font_id: FontId, glyph_id: GlyphId) -> gpui::Result<Bounds<f32>> {
        NoopTextSystem.typographic_bounds(font_id, glyph_id)
    }

    fn advance(&self, font_id: FontId, glyph_id: GlyphId) -> gpui::Result<Size<f32>> {
        NoopTextSystem.advance(font_id, glyph_id)
    }

    fn glyph_for_char(&self, font_id: FontId, ch: char) -> Option<GlyphId> {
        NoopTextSystem.glyph_for_char(font_id, ch)
    }

    fn glyph_raster_bounds(
        &self,
        params: &RenderGlyphParams,
    ) -> gpui::Result<Bounds<DevicePixels>> {
        NoopTextSystem.glyph_raster_bounds(params)
    }

    fn rasterize_glyph(
        &self,
        params: &RenderGlyphParams,
        raster_bounds: Bounds<DevicePixels>,
    ) -> gpui::Result<(Size<DevicePixels>, Vec<u8>)> {
        NoopTextSystem.rasterize_glyph(params, raster_bounds)
    }

    fn layout_line(&self, text: &str, font_size: Pixels, runs: &[FontRun]) -> LineLayout {
        let mut layout = NoopTextSystem.layout_line(text, font_size, runs);
        if runs.iter().any(|run| run.font_id == BOLD) {
            layout.width *= 2.0;
        }
        layout
    }

    fn recommended_rendering_mode(&self, font_id: FontId, font_size: Pixels) -> TextRenderingMode {
        NoopTextSystem.recommended_rendering_mode(font_id, font_size)
    }
}

struct Pane(Entity<CodeEditor>);

impl Render for Pane {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::div().w(px(480.0)).h(px(240.0)).child(self.0.clone())
    }
}

/// The highlighter's switch, and how often it ran.
#[derive(Clone, Default)]
struct Host {
    bold: Rc<Cell<bool>>,
    calls: Rc<Cell<usize>>,
}

/// 400 lines, the others `rest` and line `at` the widest; the switch turns that one bold.
fn pane<'a>(
    cx: &'a mut TestAppContext,
    at: usize,
    rest: &str,
) -> (Entity<CodeEditor>, Host, &'a mut VisualTestContext) {
    cx.update(Theme::init);
    let mut lines = vec![rest.to_string(); 400];
    lines[at] = "wide ".repeat(40);
    let (host, text) = (Host::default(), lines.join("\n"));
    let held = host.clone();
    let (view, cx) = cx.add_window_view(move |window, cx| {
        Pane(cx.new(|cx| {
            CodeEditor::new(text, window, cx)
                .sticky_scroll()
                .highlighter(move |line, _| {
                    held.calls.set(held.calls.get() + 1);
                    let bold = held.bold.get() && line.starts_with("wide");
                    let style = Highlight {
                        weight: bold.then_some(FontWeight::BOLD),
                        ..Highlight::new(gpui::red())
                    };
                    vec![(0..line.len(), style)]
                })
        }))
    });
    let editor = view.read_with(cx, |view, _| view.0.clone());
    cx.run_until_parked();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    (editor, host, cx)
}

fn bold() -> TestAppContext {
    TestAppContext::build_with_text_system(TestDispatcher::new(0), None, Arc::new(WideBold))
}

/// The unwrapped width and how far it scrolls sideways.
fn spans(editor: &Entity<CodeEditor>, cx: &mut VisualTestContext) -> [Pixels; 2] {
    editor.read_with(cx, |editor, _| {
        [
            editor.content_width(),
            editor.scroll_handle().max_offset().x,
        ]
    })
}

/// Both spans grew by the wide line's own width, or neither did.
#[track_caller]
fn assert_grown(now: [Pixels; 2], plain: [Pixels; 2], by: Pixels) {
    for (now, plain) in now.into_iter().zip(plain) {
        assert!(
            (now - plain - by).abs() <= px(1.0),
            "{plain:?} and {by:?} make {now:?}"
        );
    }
}

/// The wide line's plain width.
fn wide(editor: &Entity<CodeEditor>, cx: &mut VisualTestContext) -> Pixels {
    editor.read_with(cx, |editor, _| editor.metrics().advance * 200.0)
}

#[test]
fn a_line_turned_bold_by_the_host_widens_the_sideways_range() {
    let mut app = bold();
    let (editor, host, cx) = pane(&mut app, 3, "short");
    let (plain, wide) = (spans(&editor, cx), wide(&editor, cx));
    host.bold.set(true);
    editor.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    assert_grown(spans(&editor, cx), plain, wide);
    host.calls.set(0);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert!(host.calls.get() < 100, "settled, yet {:?}", host.calls);
    host.bold.set(false);
    editor.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    assert_grown(spans(&editor, cx), plain, Pixels::ZERO);
    app.quit();
}

#[test]
fn an_offscreen_line_turned_bold_is_measured_once_it_shows() {
    let mut app = bold();
    let (editor, host, cx) = pane(&mut app, 300, "short");
    let (plain, wide) = (spans(&editor, cx), wide(&editor, cx));
    host.bold.set(true);
    editor.update(cx, |editor, cx| {
        editor
            .scroll
            .scroll_to_item_strict(300, ScrollStrategy::Center);
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("editor-line-300").is_some());
    assert_grown(spans(&editor, cx), plain, wide);
    app.quit();
}

#[test]
fn source_text_after_a_ghost_turned_bold_widens_the_sideways_range() {
    let mut app = bold();
    let (editor, host, cx) = pane(&mut app, 3, "short");
    editor.update(cx, |editor, cx| {
        let offset = editor.buffer.line_range(3).start;
        editor.set_ghost_text(
            Some(GhostText {
                offset,
                text: "a\n".into(),
            }),
            cx,
        );
    });
    cx.run_until_parked();
    let (plain, wide) = (spans(&editor, cx), wide(&editor, cx));
    host.bold.set(true);
    editor.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    assert_grown(spans(&editor, cx), plain, wide);
    host.calls.set(0);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert!(host.calls.get() < 100, "settled, yet {:?}", host.calls);
    app.quit();
}

#[test]
fn a_pinned_header_turned_bold_widens_the_sideways_range() {
    let mut app = bold();
    // Not line 0: the list always lays out its first row.
    let (editor, host, cx) = pane(&mut app, 5, "    short");
    editor.update(cx, |editor, cx| {
        editor
            .scroll
            .scroll_to_item_strict(200, ScrollStrategy::Center);
        cx.notify();
    });
    cx.run_until_parked();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("editor-line-5").is_none(),
        "only the pinned header shows line 5"
    );
    let (plain, wide) = (spans(&editor, cx), wide(&editor, cx));
    host.bold.set(true);
    editor.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    assert_grown(spans(&editor, cx), plain, wide);
    host.calls.set(0);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert!(host.calls.get() < 100, "settled, yet {:?}", host.calls);
    app.quit();
}

#[test]
fn a_pinned_header_a_ghost_splits_keeps_its_whole_line_in_range() {
    let mut app = bold();
    let (editor, host, cx) = pane(&mut app, 5, "    short");
    let (whole, wide) = (spans(&editor, cx), wide(&editor, cx));
    for part in [100, 0] {
        editor.update(cx, |editor, cx| {
            let offset = editor.buffer.line_range(5).start + part;
            editor.set_ghost_text(
                Some(GhostText {
                    offset,
                    text: "a\n".into(),
                }),
                cx,
            );
            editor
                .scroll
                .scroll_to_item_strict(200, ScrollStrategy::Center);
        });
        cx.run_until_parked();
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        assert!(
            cx.debug_bounds("editor-line-5").is_none(),
            "only the pinned header shows line 5"
        );
        assert_grown(spans(&editor, cx), whole, Pixels::ZERO);
        host.bold.set(true);
        editor.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        assert_grown(spans(&editor, cx), whole, wide);
        host.calls.set(0);
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        assert!(host.calls.get() < 100, "settled, yet {:?}", host.calls);
        host.bold.set(false);
        editor.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        assert_grown(spans(&editor, cx), whole, Pixels::ZERO);
    }
    app.quit();
}
