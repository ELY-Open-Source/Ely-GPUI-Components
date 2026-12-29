use gpui::{
    App, Div, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce,
    ShapedLine, SharedString, StatefulInteractiveElement, Styled, TextAlign, TextRun, Window,
    canvas, div, point, prelude::*, relative, transparent_black,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::{
    primitives::Tooltip,
    theme::{ActiveTheme, TextSize},
};

#[doc(hidden)]
pub const LEADING: f32 = 1.4;

/// Keeps `kept` graphemes: half from the front, half from the back.
fn elide(text: &str, kept: usize) -> String {
    let graphemes: Vec<&str> = text.graphemes(true).collect();
    let head = kept.div_ceil(2).min(graphemes.len());
    let tail = (kept / 2).min(graphemes.len() - head);
    let mut out: String = graphemes[..head].concat();
    out.push('…');
    out.push_str(&graphemes[graphemes.len() - tail..].concat());
    out
}

/// How wide `text` sets at `size` in the text style around it.
#[doc(hidden)]
pub fn text_width(text: &str, size: Pixels, window: &Window) -> Pixels {
    let style = window.text_style();
    let run = TextRun {
        len: text.len(),
        font: style.font(),
        color: style.color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .shape_line(SharedString::from(text.to_string()), size, &[run], None)
        .width
}

fn shape(text: &str, window: &mut Window) -> ShapedLine {
    let style = window.text_style();
    let run = style.to_run(text.len());
    let size = style.font_size.to_pixels(window.rem_size());
    window
        .text_system()
        .shape_line(SharedString::from(text.to_string()), size, &[run], None)
}

fn width_of(text: &str, window: &mut Window) -> Pixels {
    shape(text, window).width
}

/// Longest middle cut that fits `width`.
fn fit_middle(text: &str, width: Pixels, window: &mut Window) -> String {
    if width_of(text, window) <= width {
        return text.to_string();
    }
    if width_of("…", window) > width {
        return String::new();
    }
    let count = text.graphemes(true).count();
    let (mut low, mut high) = (0, count);
    while low < high {
        let mid = (low + high).div_ceil(2);
        if width_of(&elide(text, mid), window) <= width {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    elide(text, low)
}

/// `kept` and an ellipsis, less the spaces and stops before it, each a whole grapheme.
fn front(kept: &[&str]) -> String {
    let stop = |ch: char| ch.is_whitespace() || matches!(ch, '.' | ',' | ';' | ':');
    let end = (kept.iter())
        .rposition(|grapheme| !grapheme.chars().all(stop))
        .map_or(0, |last| last + 1);
    let mut out = kept[..end].concat();
    out.push('…');
    out
}

/// Longest front that fits `width` with an ellipsis after it.
fn fit_end(text: &str, width: Pixels, window: &mut Window) -> String {
    if width_of(text, window) <= width {
        return text.to_string();
    }
    if width_of("…", window) > width {
        return String::new();
    }
    let graphemes: Vec<&str> = text.graphemes(true).collect();
    let (mut low, mut high) = (0, graphemes.len());
    while low < high {
        let mid = (low + high).div_ceil(2);
        if width_of(&front(&graphemes[..mid]), window) <= width {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    front(&graphemes[..low])
}

/// Where a line starts in a box with `free` width to spare.
fn offset(align: TextAlign, free: Pixels) -> Pixels {
    let free = free.max(Pixels::ZERO);
    match align {
        TextAlign::Left => Pixels::ZERO,
        TextAlign::Center => free / 2.,
        TextAlign::Right => free,
    }
}

/// One line, cut by `fit` to its box and aligned.
fn cut_line(text: SharedString, fit: fn(&str, Pixels, &mut Window) -> String) -> Div {
    let line = text.clone();
    div()
        .relative()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .child(div().text_color(transparent_black()).child(text))
        .child(overlay(line, fit))
}

fn overlay(line: SharedString, fit: fn(&str, Pixels, &mut Window) -> String) -> impl IntoElement {
    canvas(
        move |bounds, window, _| shape(&fit(&line, bounds.size.width, window), window),
        |bounds, shaped, window, cx| {
            let style = window.text_style();
            let line = style.line_height_in_pixels(window.rem_size());
            let x = offset(style.text_align, bounds.size.width - shaped.width);
            let painted = shaped.paint(
                bounds.origin + point(x, Pixels::ZERO),
                line,
                TextAlign::Left,
                None,
                window,
                cx,
            );
            if painted.is_err() {
                crate::error!("ellipsis: a cut line failed to paint");
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

pub(super) fn end_overlay(text: SharedString) -> impl IntoElement {
    overlay(text, fit_end)
}

/// One line in the text style around it, cut at the end with an ellipsis when its box is too narrow.
///
/// ```
/// use ely_core::typography::Ellipsis;
///
/// let subject = Ellipsis::new("Quarterly numbers, the long version with every appendix");
/// ```
#[derive(IntoElement)]
pub struct Ellipsis {
    text: SharedString,
}

impl Ellipsis {
    /// One line of `text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl RenderOnce for Ellipsis {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        cut_line(self.text, fit_end)
    }
}

/// One line in the text style around it, cut in the middle when its box is too narrow, so both ends stay: paths, file names, hashes.
///
/// ```
/// use ely_core::typography::MiddleEllipsis;
///
/// let path = MiddleEllipsis::new("~/projects/ely/crates/ely-core/src/lib.rs");
/// ```
#[derive(IntoElement)]
pub struct MiddleEllipsis {
    text: SharedString,
}

impl MiddleEllipsis {
    /// One line of `text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl RenderOnce for MiddleEllipsis {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        cut_line(self.text, fit_middle)
    }
}

/// Truncates at the end; the full text shows on hover only when cut.
///
/// ```
/// use ely_core::typography::EllipsisTooltip;
///
/// let subject = EllipsisTooltip::new("subject", "Quarterly numbers, the long version");
/// ```
#[derive(IntoElement)]
pub struct EllipsisTooltip {
    id: ElementId,
    text: SharedString,
}

impl EllipsisTooltip {
    /// One line of `text` under `id`.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
        }
    }
}

impl RenderOnce for EllipsisTooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let cut = window.use_keyed_state(self.id.clone(), cx, |_, _| false);
        let is_cut = *cut.read(cx);
        let theme = cx.theme();
        let measured = self.text.clone();
        div()
            .id(self.id)
            .relative()
            .truncate()
            .text_size(theme.text_size(TextSize::Base))
            .line_height(relative(LEADING))
            .text_color(theme.colors.fg)
            .child(self.text.clone())
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let natural = width_of(&measured, window);
                        let overflow = natural > bounds.size.width;
                        if *cut.read(cx) != overflow {
                            crate::debug!(
                                "ellipsis tooltip: {:?} in {:?}, cut {}",
                                natural,
                                bounds.size.width,
                                overflow
                            );
                            cut.update(cx, |cut, cx| {
                                *cut = overflow;
                                cx.notify();
                                window.request_animation_frame();
                            });
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .when(is_cut, |el| el.tooltip(Tooltip::text(self.text)))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{TextAlign, px};
    use unicode_segmentation::UnicodeSegmentation;

    use super::{elide, front, offset};

    #[test]
    fn a_line_starts_by_its_alignment() {
        assert_eq!(offset(TextAlign::Left, px(40.)), px(0.));
        assert_eq!(offset(TextAlign::Center, px(40.)), px(20.));
        assert_eq!(offset(TextAlign::Right, px(40.)), px(40.));
        assert_eq!(
            offset(TextAlign::Right, px(-8.)),
            px(0.),
            "a cut line fills its box"
        );
    }

    #[test]
    fn a_front_drops_whole_graphemes_before_the_ellipsis() {
        let graphemes: Vec<&str> = "x\u{0600}.,  yyyy".graphemes(true).collect();
        assert_eq!(
            graphemes[1], "\u{0600}.",
            "the stop joins the sign before it"
        );
        assert_eq!(front(&graphemes[..2]), "x\u{0600}.…");
        assert_eq!(front(&graphemes[..5]), "x\u{0600}.…");
        assert_eq!(front(&[".", " "]), "…");
    }

    #[test]
    fn elide_keeps_both_ends() {
        assert_eq!(elide("abcdefghij", 4), "ab…ij");
        assert_eq!(elide("abcdefghij", 5), "abc…ij");
        assert_eq!(elide("abcdefghij", 0), "…");
        assert_eq!(elide("路径/很长/文件.rs", 4), "路径…rs");
        assert_eq!(elide("e\u{301}👩‍👩‍👧‍👦abc", 2), "e\u{301}…c");
    }
}

#[cfg(all(test, feature = "test-support"))]
mod fits {
    use gpui::{Pixels, TestAppContext};
    use unicode_segmentation::UnicodeSegmentation;

    use super::{fit_end, fit_middle, width_of};

    #[gpui::test]
    fn a_middle_cut_keeps_the_front_and_the_extension(cx: &mut TestAppContext) {
        let cx = cx.add_empty_window();
        cx.update(|window, _| {
            let text = "A very long file name that keeps going.pdf";
            let room = width_of("A very long…going.pdf", window);
            let cut = fit_middle(text, room, window);
            assert!(cut.starts_with("A very") && cut.ends_with(".pdf"), "{cut}");
            assert!(width_of(&cut, window) <= room && cut.contains('…'), "{cut}");
        });
    }

    #[gpui::test]
    fn ellipses_never_split_a_grapheme(cx: &mut TestAppContext) {
        let cx = cx.add_empty_window();
        cx.update(|window, _| {
            let text = "a\u{301}👩‍👩‍👧‍👦xyz";
            let graphemes: Vec<&str> = text.graphemes(true).collect();
            let mut prefixes = vec![String::new()];
            let mut suffixes = vec![String::new()];
            for grapheme in &graphemes {
                let prefix = format!("{}{}", prefixes.last().unwrap(), grapheme);
                prefixes.push(prefix);
            }
            for grapheme in graphemes.iter().rev() {
                suffixes.push(format!("{}{}", grapheme, suffixes.last().unwrap()));
            }
            for prefix in &prefixes {
                let room = width_of(&format!("{prefix}…"), window);
                let cut = fit_end(text, room, window);
                let body = cut.strip_suffix('…').unwrap_or(&cut);
                assert!(prefixes.iter().any(|allowed| allowed == body), "{cut:?}");
            }
            for prefix in &prefixes[..3] {
                for suffix in &suffixes[..3] {
                    let room = width_of(&format!("{prefix}…{suffix}"), window);
                    let cut = fit_middle(text, room, window);
                    let Some((front, back)) = cut.split_once('…') else {
                        continue;
                    };
                    assert!(prefixes.iter().any(|allowed| allowed == front), "{cut:?}");
                    assert!(suffixes.iter().any(|allowed| allowed == back), "{cut:?}");
                }
            }
        });
    }

    #[gpui::test]
    fn an_ellipsis_keeps_the_longest_front_that_fits(cx: &mut TestAppContext) {
        let cx = cx.add_empty_window();
        cx.update(|window, _| {
            let text = "Good interfaces. Quiet ones";
            let whole = width_of(text, window);
            assert_eq!(
                fit_end(text, whole, window),
                text,
                "a line that fits stays whole"
            );
            let room = width_of("Good interfaces.…", window);
            assert_eq!(
                fit_end(text, room, window),
                "Good interfaces…",
                "no stop or space before the ellipsis"
            );
            assert_eq!(
                fit_end(text, Pixels::ZERO, window),
                "",
                "no room shows nothing"
            );
        });
    }
}
