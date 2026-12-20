use std::{
    borrow::Cow,
    rc::Rc,
    sync::{Arc, Mutex},
};

use ely_core::layout::ScrollbarVisibility;
use gpui::{
    Bounds, Context, DevicePixels, Font, FontId, FontMetrics, FontRun, FontWeight, GlyphId, Hsla,
    IntoElement, LineLayout, NoopTextSystem, ParentElement, Pixels, PlatformTextSystem, Render,
    RenderGlyphParams, Size, Styled, TestAppContext, TestDispatcher, TextRenderingMode, Window,
    div, hsla, px,
};

use super::super::{DiffHighlighter, DiffLayout, DiffViewer};
use super::settle;
use crate::{
    forms::Highlight,
    theme::{ActiveTheme, Mode, Palette, Theme},
};

/// Gpui's test text, keeping each drawn glyph's color.
#[derive(Default)]
struct Painted(Mutex<Vec<Hsla>>);

impl PlatformTextSystem for Painted {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> gpui::Result<()> {
        NoopTextSystem.add_fonts(fonts)
    }

    fn all_font_names(&self) -> Vec<String> {
        NoopTextSystem.all_font_names()
    }

    fn font_id(&self, descriptor: &Font) -> gpui::Result<FontId> {
        NoopTextSystem.font_id(descriptor)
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
        NoopTextSystem.layout_line(text, font_size, runs)
    }

    fn recommended_rendering_mode(&self, font_id: FontId, font_size: Pixels) -> TextRenderingMode {
        NoopTextSystem.recommended_rendering_mode(font_id, font_size)
    }

    fn glyph_dilation_for_color(&self, color: Hsla) -> u8 {
        self.0.lock().expect("colors").push(color);
        0
    }
}

/// One added line of `path`, drawn in `layout`.
struct Shown {
    path: &'static str,
    line: &'static str,
    layout: DiffLayout,
}

impl Render for Shown {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(640.0)).h(px(240.0)).child(
            DiffViewer::new("diff", self.path, "", &format!("{}\n", self.line))
                .headless()
                .layout(self.layout),
        )
    }
}

/// The glyph colors drawn, then keyword, number, comment.
fn drawn(path: &'static str, line: &'static str, layout: DiffLayout) -> (Vec<Hsla>, [Hsla; 3]) {
    let painted = Arc::new(Painted::default());
    let mut cx =
        TestAppContext::build_with_text_system(TestDispatcher::new(0), None, painted.clone());
    // Hues no other part of the view draws.
    let own = [
        hsla(0.11, 1.0, 0.5, 1.0),
        hsla(0.37, 1.0, 0.5, 1.0),
        hsla(0.83, 1.0, 0.5, 1.0),
    ];
    cx.update(|cx| {
        crate::init_for_tests(cx);
        let mut palette = Palette::light(false);
        [
            palette.syntax.keyword,
            palette.syntax.number,
            palette.syntax.comment,
        ] = own;
        Theme::set_palette(Mode::Light, Some(palette), cx);
        Theme::set_mode_now(Mode::Light, cx);
    });
    let (_, window) = cx.add_window_view(|_, _| Shown { path, line, layout });
    window.run_until_parked();
    window.update(|window, _| window.refresh());
    window.run_until_parked();
    let syntax = window.update(|_, cx| cx.theme().colors.syntax.clone());
    assert_eq!([syntax.keyword, syntax.number, syntax.comment], own);
    cx.quit();
    let colors = painted.0.lock().expect("colors").clone();
    (colors, own)
}

/// A diff whose lines take the host's colors.
struct Highlighted {
    path: &'static str,
    old: &'static str,
    new: &'static str,
    layout: DiffLayout,
    highlighter: DiffHighlighter,
}

impl Render for Highlighted {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(640.0)).h(px(240.0)).child(
            DiffViewer::new("highlighted", self.path, self.old, self.new)
                .headless()
                .layout(self.layout)
                .highlighter(self.highlighter.clone()),
        )
    }
}

/// The glyph colors drawn with a custom highlighter, and a syntax hue it replaces.
fn custom_drawn(
    path: &'static str,
    old: &'static str,
    new: &'static str,
    layout: DiffLayout,
    highlighter: DiffHighlighter,
) -> (Vec<Hsla>, Hsla) {
    let painted = Arc::new(Painted::default());
    let mut cx =
        TestAppContext::build_with_text_system(TestDispatcher::new(0), None, painted.clone());
    let keyword = hsla(0.11, 1.0, 0.5, 1.0);
    cx.update(|cx| {
        crate::init_for_tests(cx);
        let mut palette = Palette::light(false);
        palette.syntax.keyword = keyword;
        Theme::set_palette(Mode::Light, Some(palette), cx);
        Theme::set_mode_now(Mode::Light, cx);
    });
    let (_, window) = cx.add_window_view(move |_, _| Highlighted {
        path,
        old,
        new,
        layout,
        highlighter,
    });
    window.run_until_parked();
    window.update(|window, _| window.refresh());
    window.run_until_parked();
    cx.quit();
    let colors = painted.0.lock().expect("colors").clone();
    (colors, keyword)
}

#[test]
fn a_custom_highlighter_colors_both_sides_in_both_layouts() {
    let old_color = hsla(0.31, 1.0, 0.5, 1.0);
    let new_color = hsla(0.67, 1.0, 0.5, 1.0);
    let highlighter: DiffHighlighter = Rc::new(move |line, _| {
        let color = if line.contains("old") {
            old_color
        } else {
            new_color
        };
        let range = 0..line.len();
        vec![(range, Highlight::new(color))]
    });
    for layout in [DiffLayout::Unified, DiffLayout::Split] {
        let (painted, keyword) = custom_drawn(
            "src/main.rs",
            "return old\n",
            "return new\n",
            layout,
            highlighter.clone(),
        );
        assert!(
            painted.contains(&old_color) && painted.contains(&new_color),
            "{layout:?}: old and new take the host's colors: {painted:?}"
        );
        assert!(
            !painted.contains(&keyword),
            "{layout:?}: the host's colors replace syntax"
        );
    }
}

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

struct Measured {
    text: String,
    highlighter: DiffHighlighter,
}

impl Render for Measured {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(600.0)).h(px(160.0)).child(
            DiffViewer::new("measured", "a.txt", "", &self.text)
                .headless()
                .gutter_strip(true)
                .hunk_headers(false)
                .fold_controls(false)
                .scrollbar_style(false, false, ScrollbarVisibility::Overflow)
                .highlighter(self.highlighter.clone()),
        )
    }
}

#[test]
fn a_changed_highlighter_handle_replaces_measured_width() {
    let mut cx =
        TestAppContext::build_with_text_system(TestDispatcher::new(0), None, Arc::new(WideBold));
    cx.update(|cx| {
        crate::init_for_tests(cx);
        Theme::set_mode_now(Mode::Light, cx);
    });
    let color = hsla(0.5, 1.0, 0.5, 1.0);
    let bold: DiffHighlighter = Rc::new(move |line, _| {
        vec![(
            0..line.len(),
            Highlight {
                weight: Some(FontWeight::BOLD),
                ..Highlight::new(color)
            },
        )]
    });
    let plain: DiffHighlighter =
        Rc::new(move |line, _| vec![(0..line.len(), Highlight::new(color))]);
    let bold_again: DiffHighlighter = Rc::new(move |line, _| {
        vec![(
            0..line.len(),
            Highlight {
                weight: Some(FontWeight::BOLD),
                ..Highlight::new(color)
            },
        )]
    });
    let (view, cx) = cx.add_window_view(|_, _| Measured {
        text: format!("{}\n", "x".repeat(70)),
        highlighter: bold,
    });
    settle(cx);
    assert!(
        cx.debug_bounds("scrollbar-thumb").is_some(),
        "the host's bold widens the measured line"
    );
    view.update(cx, |measured, cx| {
        measured.highlighter = plain;
        cx.notify();
    });
    settle(cx);
    assert!(
        cx.debug_bounds("scrollbar-thumb").is_none(),
        "a new handle measures again"
    );
    view.update(cx, |measured, cx| {
        measured.highlighter = bold_again;
        cx.notify();
    });
    settle(cx);
    assert!(
        cx.debug_bounds("scrollbar-thumb").is_some(),
        "the next handle widens it again"
    );
}

#[test]
fn the_drawn_diff_reads_its_own_language() {
    for layout in [DiffLayout::Unified, DiffLayout::Split] {
        let (rust, [keyword, number, comment]) = drawn("main.rs", "return 42", layout);
        assert!(
            rust.contains(&keyword) && rust.contains(&number),
            "{layout:?}: Rust is code"
        );
        let (markdown, _) = drawn("notes.md", "return 42", layout);
        assert!(
            !markdown.contains(&keyword) && !markdown.contains(&number),
            "{layout:?}: Markdown is prose"
        );
        let (python, _) = drawn("a.py", "# return 42", layout);
        assert!(
            python.contains(&comment) && !python.contains(&keyword),
            "{layout:?}: Python's # opens a comment"
        );
    }
}
