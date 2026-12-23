use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, Styled, TestAppContext,
    VisualTestContext, Window, div, px, size,
};

use super::super::ScrollArea;
use crate::theme::Theme;

/// A full-width row in an area; tall when it scrolls.
struct Rows(f32);

impl Render for Rows {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        ScrollArea::new("rows")
            .vertical()
            .w(px(300.))
            .h(px(200.))
            .child(div().debug_selector(|| "row".into()).w_full().h(px(self.0)))
    }
}

/// The row's right edge and the area's, when bars stay.
fn edges(cx: &mut TestAppContext, tall: f32) -> (f32, f32) {
    cx.update(Theme::init);
    cx.update(|cx| Theme::update(cx, |theme| theme.scrollbars_shown = true));
    let (_, cx) = cx.add_window_view(move |_, _| Rows(tall));
    cx.run_until_parked();
    let row = cx.debug_bounds("row").expect("the row");
    if tall > 200. {
        let thumb = cx.debug_bounds("scrollbar-thumb").expect("a shown thumb");
        assert!(row.right() <= thumb.left(), "the thumb covers the row");
    }
    (f32::from(row.right()), f32::from(row.left()) + 300.)
}

#[gpui::test]
fn a_shown_bar_never_covers_the_rows(cx: &mut TestAppContext) {
    let (row, area) = edges(cx, 2000.);
    assert_eq!(row, area - 12., "the row leaves the track's strip");
}

#[gpui::test]
fn rows_keep_their_width_when_nothing_scrolls(cx: &mut TestAppContext) {
    let (row, area) = edges(cx, 50.);
    assert_eq!(row, area - 12., "the width jumps at the overflow");
}

/// An area that keeps no gutter, its content named `row`.
struct Bare {
    vertical: bool,
    tall: Option<f32>,
}

impl Render for Bare {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let row = div().debug_selector(|| "row".into()).size_full();
        let area = ScrollArea::new("bare")
            .gutter(false)
            .w(px(300.))
            .h(px(200.));
        let area = if self.vertical { area.vertical() } else { area };
        div()
            .debug_selector(|| "area".into())
            .w(px(300.))
            .child(area.child(match self.tall {
                Some(tall) => row.h(px(tall)),
                None => row,
            }))
    }
}

fn bare(cx: &mut TestAppContext, vertical: bool, tall: Option<f32>) -> &mut VisualTestContext {
    cx.update(Theme::init);
    cx.update(|cx| Theme::update(cx, |theme| theme.scrollbars_shown = true));
    let (_, cx) = cx.add_window_view(move |_, _| Bare { vertical, tall });
    cx.run_until_parked();
    cx
}

#[gpui::test]
fn without_a_gutter_rows_run_under_a_shown_bar(cx: &mut TestAppContext) {
    let cx = bare(cx, true, Some(2000.));
    let mut bounds = |name| cx.debug_bounds(name).expect(name);
    let (area, row, thumb) = (bounds("area"), bounds("row"), bounds("scrollbar-thumb"));
    assert_eq!(row.right(), area.right(), "the row takes the strip");
    assert!(thumb.right() <= row.right(), "{thumb:?} inside {row:?}");
    assert!(thumb.left() > row.left(), "{thumb:?} at the end of {row:?}");
}

#[gpui::test]
fn without_a_gutter_rows_that_fit_take_the_whole_width(cx: &mut TestAppContext) {
    let cx = bare(cx, true, Some(50.));
    let (area, row) = (cx.debug_bounds("area"), cx.debug_bounds("row"));
    let (area, row) = (area.expect("the area"), row.expect("the row"));
    assert_eq!(row.right(), area.right(), "the row takes the strip");
}

#[gpui::test]
fn without_a_gutter_a_two_way_area_gives_its_whole_box(cx: &mut TestAppContext) {
    let cx = bare(cx, false, None);
    let row = cx.debug_bounds("row").expect("the row");
    assert_eq!(row.size, size(px(300.), px(200.)));
}
