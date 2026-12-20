use std::{borrow::Cow, cell::RefCell, rc::Rc, sync::Arc};

use gpui::{
    Bounds, DevicePixels, Entity, Font, FontId, FontMetrics, FontRun, GlyphId, IntoElement,
    LineLayout, Modifiers, NoopTextSystem, ParentElement, Pixels, PlatformTextSystem, Render,
    RenderGlyphParams, Size, Styled, TestAppContext, TestDispatcher, TextRenderingMode,
    VisualTestContext, Window, div, px,
};
use jiff::Timestamp;

use crate::{
    Blame, BlameAlignment, BlameAuthor, BlameColumn, BlameLayout, BlameTime, BlameView, BlameWidth,
    DiffLayout, DiffSide, DiffViewer,
    editor::{CodeEditor, GutterColumn},
    theme::Theme,
};

fn at(second: i64) -> Timestamp {
    Timestamp::from_second(second).expect("a timestamp in range")
}

fn blame(author: &str, subject: &str, second: i64) -> Blame {
    Blame {
        commit: "a1".into(),
        author: author.into(),
        when: "today".into(),
        subject: subject.into(),
        age: 0.0,
        avatar: None,
        timestamp: Some(at(second)),
        offset_minutes: 0,
    }
}

fn settle(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

const CUSTOM_MONO: &str = "Custom Mono";
const PROPORTIONAL_FONT: FontId = FontId(1);
const MONO_FONT: FontId = FontId(2);

/// Test text with narrow `1`s except in the custom monospaced family.
struct FamilyTextSystem;

impl PlatformTextSystem for FamilyTextSystem {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> gpui::Result<()> {
        NoopTextSystem.add_fonts(fonts)
    }

    fn all_font_names(&self) -> Vec<String> {
        NoopTextSystem.all_font_names()
    }

    fn font_id(&self, descriptor: &Font) -> gpui::Result<FontId> {
        Ok(match descriptor.family.as_ref() {
            CUSTOM_MONO => MONO_FONT,
            _ => PROPORTIONAL_FONT,
        })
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
        if runs.iter().any(|run| run.font_id == PROPORTIONAL_FONT) {
            let ems: f32 = text
                .chars()
                .map(|ch| match ch {
                    '1' | ' ' => 0.35,
                    _ => 0.6,
                })
                .sum();
            layout.width = font_size * ems;
        }
        layout
    }

    fn recommended_rendering_mode(&self, font_id: FontId, font_size: Pixels) -> TextRenderingMode {
        NoopTextSystem.recommended_rendering_mode(font_id, font_size)
    }
}

fn family_text() -> TestAppContext {
    TestAppContext::build_with_text_system(TestDispatcher::new(0), None, Arc::new(FamilyTextSystem))
}

fn set_column(editor: &Entity<CodeEditor>, cx: &mut VisualTestContext, view: BlameView) {
    editor.update(cx, |editor, cx| {
        let column: Box<dyn GutterColumn> = Box::new(view);
        editor.set_gutter_column(Some(column), cx);
    });
    settle(cx);
}

fn shown<'a>(
    cx: &'a mut TestAppContext,
    code: &str,
    view: BlameView,
) -> (Entity<CodeEditor>, &'a mut VisualTestContext) {
    cx.update(Theme::init);
    let code = code.to_string();
    let (editor, cx) = cx.add_window_view(move |window, cx| CodeEditor::new(code, window, cx));
    set_column(&editor, cx, view);
    (editor, cx)
}

#[gpui::test]
fn blame_columns_follow_order_and_visibility(cx: &mut TestAppContext) {
    let view = BlameView::sparse(
        "blame",
        "one\ntwo",
        [Some(0), Some(1)],
        [
            blame("Ada", "First", 1_700_000_000),
            blame("Bob", "Second", 1_700_000_000),
        ],
    )
    .layout(
        BlameLayout::new()
            .columns([BlameColumn::Subject, BlameColumn::Author])
            .subject_width(BlameWidth::Full),
    );
    let (_editor, cx) = shown(cx, "one\ntwo", view);
    let subject = cx
        .debug_bounds("blame-view-subject-0")
        .expect("the subject column draws");
    let author = cx
        .debug_bounds("blame-view-author-0")
        .expect("the author column draws");
    assert!(
        subject.origin.x < author.origin.x,
        "subject comes before author: {subject:?} {author:?}"
    );
    assert!(
        cx.debug_bounds("blame-view-date-0").is_none(),
        "a hidden column draws nothing"
    );
}

#[gpui::test]
fn author_date_layout_hides_subject_and_keeps_a_separate_column(cx: &mut TestAppContext) {
    let view = BlameView::sparse(
        "blame",
        "one",
        [Some(0)],
        [blame("Ada", "Subject", 1_700_000_000)],
    )
    .layout(
        BlameLayout::new()
            .columns([BlameColumn::Author, BlameColumn::Date])
            .time(BlameTime::Absolute),
    );
    let (_editor, cx) = shown(cx, "one", view);
    let author = cx
        .debug_bounds("blame-view-author-0")
        .expect("the author column draws");
    let date = cx
        .debug_bounds("blame-view-date-0")
        .expect("the date column draws");
    let column = cx
        .debug_bounds("blame-view-0")
        .expect("the blame column draws");
    assert!(cx.debug_bounds("blame-view-subject-0").is_none());
    assert!(author.origin.x < date.origin.x);
    assert!(
        column.origin.x + column.size.width >= date.origin.x + date.size.width,
        "the blame column covers its columns: {column:?} {date:?}"
    );
}

#[gpui::test]
fn aligned_columns_share_widths_and_natural_rows_pack(cx: &mut TestAppContext) {
    let blames = vec![
        blame("A", "First", 1_700_000_000),
        blame("Long Name", "Second", 1_700_000_000),
    ];
    let make = |alignment| {
        BlameView::sparse("blame", "one\ntwo", [Some(0), Some(1)], blames.clone()).layout(
            BlameLayout::new()
                .columns([BlameColumn::Author, BlameColumn::Subject])
                .alignment(alignment)
                .subject_width(BlameWidth::Full),
        )
    };
    let (editor, cx) = shown(cx, "one\ntwo", make(BlameAlignment::Columns));
    let aligned_left = cx
        .debug_bounds("blame-view-subject-0")
        .expect("first row subject");
    let aligned_right = cx
        .debug_bounds("blame-view-subject-1")
        .expect("second row subject");
    assert!(
        (aligned_left.origin.x - aligned_right.origin.x).abs() < px(0.5),
        "aligned subjects start together: {aligned_left:?} {aligned_right:?}"
    );
    set_column(&editor, cx, make(BlameAlignment::Natural));
    let left = cx
        .debug_bounds("blame-view-subject-0")
        .expect("first row subject");
    let right = cx
        .debug_bounds("blame-view-subject-1")
        .expect("second row subject");
    assert!(
        left.origin.x < right.origin.x,
        "natural subjects follow their author: {left:?} {right:?}"
    );
}

#[gpui::test]
fn a_subject_limit_cuts_the_column_while_full_keeps_it(cx: &mut TestAppContext) {
    let subject = "A long commit subject that keeps going";
    let make = |width| {
        BlameView::sparse(
            "blame",
            "one",
            [Some(0)],
            [blame("Ada", subject, 1_700_000_000)],
        )
        .layout(
            BlameLayout::new()
                .columns([BlameColumn::Subject])
                .subject_width(width),
        )
    };
    let (editor, cx) = shown(cx, "one", make(BlameWidth::Max(8)));
    let cut = cx
        .debug_bounds("blame-view-subject-0")
        .expect("the capped subject draws");
    let advance = editor.read_with(cx, |editor, _| editor.metrics().advance);
    assert!(
        cut.size.width <= advance * 8.0 + px(0.5),
        "the cap holds: {cut:?} {advance:?}"
    );
    set_column(&editor, cx, make(BlameWidth::Full));
    let full = cx
        .debug_bounds("blame-view-subject-0")
        .expect("the full subject draws");
    assert!(full.size.width > cut.size.width, "{full:?} {cut:?}");
}

fn author_width(
    editor: &Entity<CodeEditor>,
    cx: &mut VisualTestContext,
    layout: BlameLayout,
    source: Blame,
) -> Pixels {
    set_column(
        editor,
        cx,
        BlameView::sparse("blame", "one", [Some(0)], [source]).layout(layout),
    );
    cx.debug_bounds("blame-view-author-0")
        .expect("the author column draws")
        .size
        .width
}

#[gpui::test]
fn blame_author_modes_and_time_modes_change_the_gutter(cx: &mut TestAppContext) {
    let source = blame("Ada Lovelace", "Subject", 0);
    let (editor, cx) = shown(
        cx,
        "one",
        BlameView::sparse("blame", "one", [Some(0)], [source.clone()]),
    );
    let name = author_width(
        &editor,
        cx,
        BlameLayout::new()
            .columns([BlameColumn::Author])
            .author(BlameAuthor::Name),
        source.clone(),
    );
    let avatar = author_width(
        &editor,
        cx,
        BlameLayout::new()
            .columns([BlameColumn::Author])
            .author(BlameAuthor::Avatar),
        source.clone(),
    );
    let both = author_width(
        &editor,
        cx,
        BlameLayout::new()
            .columns([BlameColumn::Author])
            .author(BlameAuthor::AvatarAndName),
        source.clone(),
    );
    assert!(avatar < name, "{avatar:?} {name:?}");
    assert!(both > name, "{both:?} {name:?}");
    set_column(
        &editor,
        cx,
        BlameView::sparse("blame", "one", [Some(0)], [source.clone()]).layout(
            BlameLayout::new()
                .columns([BlameColumn::Date])
                .time(BlameTime::Absolute),
        ),
    );
    let absolute = cx
        .debug_bounds("blame-view-date-0")
        .expect("the absolute date draws")
        .size
        .width;
    set_column(
        &editor,
        cx,
        BlameView::sparse("blame", "one", [Some(0)], [source]).layout(
            BlameLayout::new()
                .columns([BlameColumn::Date])
                .time(BlameTime::Relative),
        ),
    );
    let relative = cx
        .debug_bounds("blame-view-date-0")
        .expect("the relative date draws")
        .size
        .width;
    assert_ne!(absolute, relative, "{absolute:?} {relative:?}");
}

#[gpui::test]
fn invalid_offsets_and_missing_times_fall_back(cx: &mut TestAppContext) {
    let mut invalid = blame("Ada", "Subject", 1_700_000_000);
    invalid.offset_minutes = 100_000;
    let make = |source: Blame, time| {
        BlameView::sparse("blame", "one", [Some(0)], [source])
            .layout(BlameLayout::new().columns([BlameColumn::Date]).time(time))
    };
    let (editor, cx) = shown(cx, "one", make(invalid, BlameTime::Absolute));
    let fallback = cx
        .debug_bounds("blame-view-date-0")
        .expect("an invalid offset still draws a date")
        .size
        .width;
    set_column(
        &editor,
        cx,
        make(blame("Ada", "Subject", 1_700_000_000), BlameTime::Absolute),
    );
    let utc = cx
        .debug_bounds("blame-view-date-0")
        .expect("the UTC date draws")
        .size
        .width;
    assert!(
        (fallback - utc).abs() < px(0.01),
        "an invalid offset falls back to UTC: {fallback:?} {utc:?}"
    );
    let mut missing = blame("Ada", "Subject", 1_700_000_000);
    missing.timestamp = None;
    missing.when = "today".into();
    set_column(&editor, cx, make(missing.clone(), BlameTime::Absolute));
    let when = cx
        .debug_bounds("blame-view-date-0")
        .expect("a missing timestamp falls back to when")
        .size
        .width;
    assert!(when < utc, "{when:?} {utc:?}");
    set_column(&editor, cx, make(missing, BlameTime::Relative));
    let relative_when = cx
        .debug_bounds("blame-view-date-0")
        .expect("a missing timestamp falls back to when")
        .size
        .width;
    assert!(
        (relative_when - when).abs() < px(0.01),
        "{relative_when:?} {when:?}"
    );
}

#[gpui::test]
fn shared_blame_runs_draw_only_at_their_heads(cx: &mut TestAppContext) {
    let view = BlameView::sparse(
        "blame",
        "one\ntwo\nthree",
        [Some(0), Some(0), Some(1)],
        [
            blame("Ada", "First", 1_700_000_000),
            blame("Bob", "Second", 1_700_000_000),
        ],
    );
    let (_editor, cx) = shown(cx, "one\ntwo\nthree", view);
    assert!(cx.debug_bounds("blame-view-author-0").is_some());
    assert!(cx.debug_bounds("blame-view-author-1").is_none());
    assert!(cx.debug_bounds("blame-view-author-2").is_some());
}

#[gpui::test]
fn empty_attribution_parts_draw_no_gutter_cells(cx: &mut TestAppContext) {
    let mut empty = blame("", "", 1_700_000_000);
    empty.when = "".into();
    empty.timestamp = None;
    let view = BlameView::sparse("blame", "one", [Some(0)], [empty]).layout(
        BlameLayout::new()
            .columns([BlameColumn::Author, BlameColumn::Date, BlameColumn::Subject])
            .author(BlameAuthor::Name),
    );
    let (_editor, cx) = shown(cx, "one", view);
    assert!(cx.debug_bounds("blame-view-author-0").is_none());
    assert!(cx.debug_bounds("blame-view-date-0").is_none());
    assert!(cx.debug_bounds("blame-view-subject-0").is_none());
}

#[gpui::test]
fn an_empty_layout_hides_the_column(cx: &mut TestAppContext) {
    let view = BlameView::sparse(
        "blame",
        "one",
        [Some(0)],
        [blame("Ada", "First", 1_700_000_000)],
    )
    .layout(BlameLayout::new().columns([]));
    let (_editor, cx) = shown(cx, "one", view);
    assert!(cx.debug_bounds("blame-view-0").is_none());
    assert!(cx.debug_bounds("blame-view-author-0").is_none());
}

#[gpui::test]
fn a_gutter_blame_head_picks_its_commit_on_click(cx: &mut TestAppContext) {
    let picked = Rc::new(RefCell::new(Vec::new()));
    let held = picked.clone();
    let view = BlameView::sparse(
        "blame",
        "one\ntwo",
        [Some(0), Some(0)],
        [blame("Ada", "First", 1_700_000_000)],
    )
    .on_commit(move |commit, _, _| held.borrow_mut().push(commit.to_string()));
    let (_editor, cx) = shown(cx, "one\ntwo", view);
    cx.update(|window, _| window.activate_window());
    settle(cx);
    let head = cx.debug_bounds("blame-view-0").expect("the run head draws");
    cx.simulate_click(head.center(), Modifiers::none());
    settle(cx);
    assert_eq!(picked.borrow().as_slice(), ["a1"]);
}

#[gpui::test]
fn sparse_owners_draw_lines_without_attribution(cx: &mut TestAppContext) {
    let blames = vec![
        blame("Ada", "First", 1_700_000_000),
        blame("Bob", "Second", 1_700_000_000),
    ];
    let view = BlameView::sparse(
        "blame",
        "one\ntwo\nthree",
        [Some(0), None, Some(1)],
        blames.clone(),
    );
    let (editor, cx) = shown(cx, "one\ntwo\nthree", view);
    assert!(cx.debug_bounds("blame-view-author-0").is_some());
    assert!(cx.debug_bounds("blame-view-author-1").is_none());
    assert!(cx.debug_bounds("blame-view-date-1").is_none());
    assert!(cx.debug_bounds("blame-view-subject-1").is_none());
    assert!(cx.debug_bounds("blame-view-author-2").is_some());
    let invalid = BlameView::sparse(
        "blame",
        "one\ntwo\nthree",
        [Some(0), Some(9), None],
        blames.clone(),
    );
    set_column(&editor, cx, invalid);
    assert!(cx.debug_bounds("blame-view-author-0").is_some());
    assert!(cx.debug_bounds("blame-view-author-1").is_none());
    assert!(cx.debug_bounds("blame-view-author-2").is_none());
    let short = BlameView::sparse("blame", "one\ntwo\nthree", [Some(0), Some(1)], blames);
    set_column(&editor, cx, short);
    assert!(cx.debug_bounds("blame-view-author-0").is_some());
    assert!(cx.debug_bounds("blame-view-author-1").is_some());
    assert!(cx.debug_bounds("blame-view-author-2").is_none());
}

struct Standing {
    picked: Rc<RefCell<Vec<String>>>,
}

impl Render for Standing {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        let picked = self.picked.clone();
        let blame = |commit: &str| Blame {
            commit: commit.into(),
            author: "Ann".into(),
            when: "today".into(),
            subject: "first".into(),
            age: 0.0,
            avatar: None,
            timestamp: None,
            offset_minutes: 0,
        };
        div().w(px(600.0)).h(px(200.0)).child(
            BlameView::new(
                "blame",
                "one\ntwo\nthree",
                [0, 0, 1],
                [blame("a1"), blame("b2")],
            )
            .on_commit(move |commit, _, _| picked.borrow_mut().push(commit.to_string())),
        )
    }
}

#[gpui::test]
fn a_standalone_run_head_picks_its_commit_on_click(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let picked = Rc::new(RefCell::new(Vec::new()));
    let held = picked.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Standing { picked: held });
    cx.update(|window, _| window.activate_window());
    settle(cx);
    let head = cx.debug_bounds("blame-view-0").expect("the run head draws");
    cx.simulate_click(head.center(), Modifiers::none());
    settle(cx);
    assert_eq!(picked.borrow().as_slice(), ["a1"]);
}

#[gpui::test]
fn line_breaks_in_attribution_draw_on_one_line(cx: &mut TestAppContext) {
    let mut broken = blame("Ada\nLovelace", "first\nsecond", 1_700_000_000);
    broken.when = "to\nday".into();
    broken.timestamp = None;
    let view = BlameView::sparse(
        "blame",
        "one\ntwo",
        [Some(0), Some(1)],
        [broken, blame("Bob", "Second", 1_700_000_000)],
    )
    .layout(
        BlameLayout::new()
            .columns([BlameColumn::Author, BlameColumn::Date, BlameColumn::Subject])
            .author(BlameAuthor::Name)
            .subject_width(BlameWidth::Full),
    );
    let (_editor, cx) = shown(cx, "one\ntwo", view);
    let broken = cx
        .debug_bounds("blame-view-subject-0")
        .expect("the broken subject draws");
    let plain = cx
        .debug_bounds("blame-view-subject-1")
        .expect("the plain subject draws");
    assert_eq!(broken.size.height, plain.size.height);
}

#[gpui::test]
fn a_head_with_nothing_to_name_it_is_not_a_button(cx: &mut TestAppContext) {
    let mut empty = blame("", "", 1_700_000_000);
    empty.commit = "".into();
    empty.when = "".into();
    empty.timestamp = None;
    empty.avatar = Some("https://example.invalid/a.png".into());
    let picked = Rc::new(RefCell::new(false));
    let pick = picked.clone();
    let view = BlameView::sparse("blame", "one", [Some(0)], [empty])
        .layout(
            BlameLayout::new()
                .columns([BlameColumn::Author])
                .author(BlameAuthor::Avatar),
        )
        .on_commit(move |_, _, _| *pick.borrow_mut() = true);
    let (_editor, cx) = shown(cx, "one", view);
    assert!(
        cx.debug_bounds("blame-view-author-0").is_some(),
        "the avatar draws"
    );
    let at = cx.debug_bounds("blame-view-0").expect("the head draws");
    cx.simulate_click(at.center(), Modifiers::none());
    assert!(!*picked.borrow(), "a nameless head picks nothing");
}

#[gpui::test]
fn a_long_author_is_capped_by_default_while_full_keeps_it(cx: &mut TestAppContext) {
    let long = "An author whose name runs on far past any column".repeat(2);
    let (editor, cx) = shown(cx, "one", BlameView::sparse("blame", "one", [Some(0)], []));
    let advance = editor.read_with(cx, |editor, _| editor.metrics().advance);
    let layout = BlameLayout::new()
        .columns([BlameColumn::Author])
        .author(BlameAuthor::Name);
    let cut = author_width(&editor, cx, layout.clone(), blame(&long, "", 1_700_000_000));
    assert!(cut <= advance * 24.0 + px(0.5), "the cap holds: {cut:?}");
    let full = author_width(
        &editor,
        cx,
        layout.author_width(BlameWidth::Full),
        blame(&long, "", 1_700_000_000),
    );
    assert!(full > cut, "{full:?} {cut:?}");
}

struct DiffBlameView {
    layout: DiffLayout,
}

impl Render for DiffBlameView {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        let old_blame = BlameView::sparse(
            "diff-old-blame",
            "one\ntwo",
            [Some(0), None],
            [blame("Ada", "Old", 1_700_000_000)],
        );
        let new_blame = BlameView::sparse(
            "diff-new-blame",
            "one\nTWO",
            [Some(0), Some(0)],
            [blame("Bob", "New", 1_700_000_000)],
        );
        div().w(px(640.0)).h(px(200.0)).child(
            DiffViewer::new("blamed-diff", "a.txt", "one\ntwo\n", "one\nTWO\n")
                .headless()
                .layout(self.layout)
                .blame(DiffSide::Old, old_blame)
                .blame(DiffSide::New, new_blame),
        )
    }
}

#[gpui::test]
fn diff_viewer_draws_per_side_blame_columns(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    for layout in [DiffLayout::Unified, DiffLayout::Split] {
        let (_, cx) = cx.add_window_view(|_, _| DiffBlameView { layout });
        settle(cx);
        let author = cx
            .debug_bounds("blame-view-author-0")
            .expect("blame author draws");
        assert!(author.size.width > px(0.0));
        let prefix = match layout {
            DiffLayout::Unified => "",
            DiffLayout::Split => "right-",
        };
        let code = (0..20)
            .find_map(|ix| {
                let selector: &'static str =
                    Box::leak(format!("diff-text-{prefix}{ix}").into_boxed_str());
                cx.debug_bounds(selector)
            })
            .expect("code draws beside blame");
        assert!(code.left() > author.left());
    }
}

struct BlameDividerView {
    layout: DiffLayout,
    gutter_strip: bool,
    adaptive_gutter: bool,
}

impl Render for BlameDividerView {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        let old_blame = BlameView::sparse(
            "diff-old-blame",
            "one\ntwo",
            [Some(0), None],
            [blame("Ada", "Old", 1_700_000_000)],
        )
        .layout(BlameLayout::new().columns([BlameColumn::Author]));
        let new_blame = BlameView::sparse(
            "diff-new-blame",
            "one\nTWO",
            [Some(0), Some(0)],
            [blame("Bob", "New", 1_700_000_000)],
        )
        .layout(BlameLayout::new().columns([BlameColumn::Subject]));
        div().w(px(640.0)).h(px(200.0)).child(
            DiffViewer::new("blamed-diff", "a.txt", "one\ntwo\n", "one\nTWO\n")
                .headless()
                .layout(self.layout)
                .gutter_strip(self.gutter_strip)
                .adaptive_gutter(self.adaptive_gutter)
                .blame(DiffSide::Old, old_blame)
                .blame(DiffSide::New, new_blame),
        )
    }
}

#[gpui::test]
fn diff_viewer_divides_blame_cells_from_line_numbers(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    for layout in [DiffLayout::Unified, DiffLayout::Split] {
        for gutter_strip in [false, true] {
            for adaptive_gutter in [false, true] {
                let (_, cx) = cx.add_window_view(|_, _| BlameDividerView {
                    layout,
                    gutter_strip,
                    adaptive_gutter,
                });
                settle(cx);
                let bounds = |cx: &mut VisualTestContext,
                              selector: String|
                 -> Option<gpui::Bounds<Pixels>> {
                    let selector: &'static str = Box::leak(selector.into_boxed_str());
                    cx.debug_bounds(selector)
                };
                match layout {
                    DiffLayout::Unified => {
                        let blame = cx
                            .debug_bounds("blame-view-0")
                            .expect("unified blame draws");
                        let (divider, number) = (0..20)
                            .find_map(|ix| {
                                let row = bounds(cx, format!("diff-text-{ix}"))?;
                                if row.top() > blame.center().y || blame.center().y > row.bottom() {
                                    return None;
                                }
                                Some((
                                    bounds(cx, format!("diff-blame-divider-{ix}"))?,
                                    bounds(cx, format!("diff-number-{ix}-new"))?,
                                ))
                            })
                            .expect("a unified blame divider");
                        let left_padding = blame.left() - divider.left();
                        let right_padding = divider.right() - px(1.0) - blame.right();
                        assert!(
                            left_padding > px(1.0),
                            "the unified blame shell pads its left: {divider:?} {blame:?}"
                        );
                        assert!(
                            (left_padding - right_padding).abs() <= px(1.0),
                            "the unified blame shell pads symmetrically: {left_padding:?} {right_padding:?} {divider:?} {blame:?}"
                        );
                        assert!(
                            (divider.size.width
                                - blame.size.width
                                - left_padding
                                - right_padding
                                - px(1.0))
                            .abs()
                                <= px(1.0),
                            "the unified divider adds only its padding and border: {divider:?} {blame:?}"
                        );
                        assert!(
                            divider.left() < number.left() && divider.right() <= number.left(),
                            "the unified divider sits before the line numbers: {divider:?} {number:?}"
                        );
                    }
                    DiffLayout::Split => {
                        let author = cx
                            .debug_bounds("blame-view-author-0")
                            .expect("the left blame draws");
                        let subject = cx
                            .debug_bounds("blame-view-subject-0")
                            .expect("the right blame draws");
                        let (left, left_number, right, right_number) = (0..20)
                            .find_map(|ix| {
                                let row = bounds(cx, format!("diff-text-left-{ix}"))?;
                                if row.top() > author.center().y || author.center().y > row.bottom()
                                {
                                    return None;
                                }
                                Some((
                                    bounds(cx, format!("diff-blame-divider-left-{ix}"))?,
                                    bounds(cx, format!("diff-number-left-{ix}"))?,
                                    bounds(cx, format!("diff-blame-divider-right-{ix}"))?,
                                    bounds(cx, format!("diff-number-right-{ix}"))?,
                                ))
                            })
                            .expect("split blame dividers");
                        for (side, divider, cell, number) in [
                            ("left", left, author, left_number),
                            ("right", right, subject, right_number),
                        ] {
                            let left_padding = cell.left() - divider.left();
                            let right_padding = divider.right() - px(1.0) - cell.right();
                            assert!(
                                left_padding > px(1.0),
                                "{side} blame shell pads its left: {divider:?} {cell:?}"
                            );
                            assert!(
                                (left_padding - right_padding).abs() <= px(1.0),
                                "{side} blame shell pads symmetrically: {left_padding:?} {right_padding:?} {divider:?} {cell:?}"
                            );
                            assert!(
                                (divider.size.width
                                    - cell.size.width
                                    - left_padding
                                    - right_padding
                                    - px(1.0))
                                .abs()
                                    <= px(1.0),
                                "{side} divider adds only its padding and border: {divider:?} {cell:?}"
                            );
                            assert!(
                                cell.left() < divider.right() - px(1.0)
                                    && divider.left() < cell.left(),
                                "{side} divider follows its padded blame cell: {divider:?} {cell:?}"
                            );
                            assert!(
                                divider.left() < number.left() && divider.right() <= number.left(),
                                "{side} divider sits before the line numbers: {divider:?} {number:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

/// A standalone blame in a narrow pane.
struct Narrow(BlameAlignment);

impl Render for Narrow {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        let long = "words that run on ".repeat(6);
        div().w(px(300.0)).h(px(200.0)).child(
            BlameView::new("blame", "one", [0], [blame(&long, &long, 1_700_000_000)])
                .layout(BlameLayout::new().alignment(self.0)),
        )
    }
}

#[test]
fn a_custom_font_family_changes_blame_widths_without_stale_cache() {
    let mut app = family_text();
    let view = BlameView::sparse(
        "blame",
        "one",
        [Some(0)],
        [blame("111111", "Subject", 1_700_000_000)],
    )
    .layout(
        BlameLayout::new()
            .columns([BlameColumn::Author])
            .author(BlameAuthor::Name),
    );
    let (editor, cx) = shown(&mut app, "one", view.clone());
    let proportional = cx
        .debug_bounds("blame-view-author-0")
        .expect("the author column draws")
        .size
        .width;
    set_column(&editor, cx, view.clone().font_family(CUSTOM_MONO));
    let monospaced = cx
        .debug_bounds("blame-view-author-0")
        .expect("the author column draws")
        .size
        .width;
    assert_ne!(monospaced, proportional, "{monospaced:?} {proportional:?}");
    set_column(&editor, cx, view);
    let again = cx
        .debug_bounds("blame-view-author-0")
        .expect("the author column draws")
        .size
        .width;
    assert_eq!(again, proportional);
    app.quit();
}

#[test]
fn a_monospaced_font_measures_equal_length_dates_equally() {
    let mut app = family_text();
    let view = BlameView::sparse(
        "blame",
        "one\ntwo",
        [Some(0), Some(1)],
        [
            blame("Ada", "First", 1_782_691_200),
            blame("Ada", "Second", 1_796_947_200),
        ],
    )
    .layout(
        BlameLayout::new()
            .columns([BlameColumn::Date])
            .time(BlameTime::Absolute),
    )
    .font_family(CUSTOM_MONO);
    let (_editor, cx) = shown(&mut app, "one\ntwo", view);
    let first = cx
        .debug_bounds("blame-view-date-0")
        .expect("the first date draws")
        .size
        .width;
    let second = cx
        .debug_bounds("blame-view-date-1")
        .expect("the second date draws")
        .size
        .width;
    assert!(
        (first - second).abs() < px(0.01),
        "equal-length dates share a monospaced width: {first:?} {second:?}"
    );
    app.quit();
}

#[gpui::test]
fn a_standalone_gutter_leaves_half_a_narrow_pane_to_the_code(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    for alignment in [BlameAlignment::Natural, BlameAlignment::Columns] {
        let (_view, cx) = cx.add_window_view(|_, _| Narrow(alignment));
        settle(cx);
        let gutter = cx.debug_bounds("blame-view-0").expect("the gutter draws");
        assert!(
            gutter.size.width <= px(150.5),
            "{alignment:?}: the gutter takes at most half: {gutter:?}"
        );
        for name in [
            "blame-view-author-0",
            "blame-view-date-0",
            "blame-view-subject-0",
        ] {
            let cell = cx.debug_bounds(name).expect("the column draws");
            assert!(
                cell.size.width > px(1.0) && cell.right() <= gutter.right(),
                "{alignment:?}: {name} shows inside the gutter: {cell:?} {gutter:?}"
            );
        }
    }
}
