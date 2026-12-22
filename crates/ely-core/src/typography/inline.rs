use std::ops::Range;

use gpui::{
    AnyElement, App, FontWeight, HighlightStyle, InteractiveElement, IntoElement, Keystroke,
    ParentElement, RenderOnce, SharedString, Styled, StyledText, Window, div,
    prelude::FluentBuilder,
};
use regex::RegexBuilder;
use smallvec::SmallVec;

use super::keys::{keystroke, keystroke_labels};
use crate::theme::{ActiveTheme, Platform, Radius, TextSize};

/// Monospace fragment on a quiet fill.
///
/// ```
/// use ely_core::typography::Code;
///
/// let command = Code::new("cargo build");
/// ```
#[derive(IntoElement)]
pub struct Code {
    text: SharedString,
}

impl Code {
    /// `text` in monospace.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl RenderOnce for Code {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .px_1()
            .rounded(theme.radius(Radius::Sm))
            .bg(theme.colors.sunken)
            .border_1()
            .border_color(theme.colors.border)
            .font_family(theme.mono_family.clone())
            .text_size(theme.text_size(TextSize::Sm))
            .text_color(theme.colors.fg)
            .child(self.text)
    }
}

fn cap(label: String, cx: &App) -> gpui::Div {
    let theme = cx.theme();
    div()
        .min_w(theme.text_size(TextSize::Xs) * 1.8)
        .px_1()
        .flex()
        .justify_center()
        .rounded(theme.radius(Radius::Sm))
        .border_1()
        .border_b_2()
        .border_color(theme.colors.border_strong)
        .bg(theme.colors.surface)
        .text_size(theme.text_size(TextSize::Xs))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.colors.fg_muted)
        .child(label)
}

/// A cap held to its room; its label wraps.
fn narrow_cap(label: String, cx: &App) -> gpui::Div {
    let text = div()
        .debug_selector(|| "kbd-label".into())
        .min_w_0()
        .child(label.clone());
    let cap = cap(String::new(), cx)
        .debug_selector(|| "kbd-cap".into())
        .min_w_0()
        .max_w_full()
        .overflow_hidden();
    cap.child(text)
}

/// One key, labeled for the theme's platform. Takes gpui key syntax.
///
/// ```
/// use ely_core::typography::Kbd;
///
/// let save = Kbd::new("secondary-s");
/// ```
#[derive(IntoElement)]
pub struct Kbd {
    source: SharedString,
}

impl Kbd {
    /// `"secondary-s"` reads ⌘S for the Mac and Ctrl S for the others.
    pub fn new(source: &str) -> Self {
        Self {
            source: SharedString::from(source.to_string()),
        }
    }
}

impl RenderOnce for Kbd {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let platform = cx.theme().platform;
        let labels = keystroke_labels(&keystroke(&self.source, platform), platform);
        div()
            .flex()
            .gap_0p5()
            .children(labels.into_iter().map(|label| cap(label, cx)))
    }
}

/// A chord sequence such as `"cmd-k cmd-s"`.
///
/// ```
/// use ely_core::typography::KbdCombo;
///
/// let save_all = KbdCombo::new("cmd-k cmd-s");
/// ```
#[derive(IntoElement)]
pub struct KbdCombo {
    source: SharedString,
    wrap: bool,
}

impl KbdCombo {
    /// Chords separated by spaces, each in gpui key syntax.
    pub fn new(source: &str) -> Self {
        Self {
            source: SharedString::from(source.to_string()),
            wrap: false,
        }
    }

    /// Keys wrap onto more lines, ended at the right, where the chord's room is narrower than it.
    pub(crate) fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }
}

impl RenderOnce for KbdCombo {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let platform = cx.theme().platform;
        let strokes: Vec<Keystroke> = self
            .source
            .split_whitespace()
            .map(|source| keystroke(source, platform))
            .collect();
        let subtle = cx.theme().colors.fg_subtle;
        let spelled = platform != Platform::Mac;
        let wrap = |line: gpui::Div| line.flex_wrap().justify_end().min_w_0();
        div()
            .debug_selector(|| "kbd-combo".into())
            .flex()
            .items_center()
            .gap_2()
            .when(self.wrap, wrap)
            .children(strokes.iter().map(|stroke| {
                let labels = keystroke_labels(stroke, platform);
                let last = labels.len() - 1;
                let keys = labels.into_iter().enumerate().map(|(ix, label)| {
                    // A key keeps its plus on its line.
                    div()
                        .flex()
                        .items_center()
                        .gap_0p5()
                        .when(self.wrap, |key| key.min_w_0().max_w_full())
                        .child(if self.wrap {
                            narrow_cap(label, cx)
                        } else {
                            cap(label, cx)
                        })
                        .when(spelled && ix < last, |key| {
                            key.child(div().text_color(subtle).child("+"))
                        })
                });
                div()
                    .flex()
                    .items_center()
                    .gap_0p5()
                    .when(self.wrap, wrap)
                    .children(keys)
            }))
    }
}

/// Chords at a row's end, after `lead`; they wrap, ended at the right.
pub(crate) fn chords(lead: Option<AnyElement>, keys: &[SharedString]) -> gpui::Div {
    div()
        .flex()
        .flex_wrap()
        .justify_end()
        .gap_2()
        .children(lead)
        .children(keys.iter().map(|keys| KbdCombo::new(keys).wrap()))
}

/// Quoted passage behind a rule.
///
/// ```
/// use ely_core::typography::Blockquote;
/// use gpui::ParentElement;
///
/// let quote = Blockquote::new().child("Simplicity is prerequisite for reliability.");
/// ```
#[derive(IntoElement)]
pub struct Blockquote {
    children: SmallVec<[AnyElement; 2]>,
}

impl Blockquote {
    /// An empty quote; its children are the passage.
    pub fn new() -> Self {
        Self {
            children: SmallVec::new(),
        }
    }
}

impl Default for Blockquote {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Blockquote {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Blockquote {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .pl_4()
            .border_l_2()
            .border_color(theme.colors.border_strong)
            .text_color(theme.colors.fg_muted)
            .text_size(theme.text_size(TextSize::Md))
            .children(self.children)
    }
}

/// Text with marked ranges, as for search matches.
///
/// ```
/// use ely_core::typography::Highlight;
///
/// let hit = Highlight::matching("Quarterly report.pdf", "report");
/// ```
#[derive(IntoElement)]
pub struct Highlight {
    text: SharedString,
    ranges: Vec<Range<usize>>,
}

impl Highlight {
    /// Byte ranges on char boundaries.
    pub fn new(text: impl Into<SharedString>, ranges: Vec<Range<usize>>) -> Self {
        Self {
            text: text.into(),
            ranges,
        }
    }

    /// Marks every case-insensitive occurrence of `query`.
    pub fn matching(text: impl Into<SharedString>, query: &str) -> Self {
        let text = text.into();
        let ranges = if query.is_empty() {
            Vec::new()
        } else {
            match RegexBuilder::new(&regex::escape(query))
                .case_insensitive(true)
                .build()
            {
                Ok(found) => found.find_iter(&text).map(|found| found.range()).collect(),
                Err(_) => {
                    crate::error!("highlight: no marks for a {}-byte query", query.len());
                    Vec::new()
                }
            }
        };
        Self { text, ranges }
    }
}

impl RenderOnce for Highlight {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = &cx.theme().colors;
        let mark = HighlightStyle {
            background_color: Some(colors.warning_subtle),
            color: Some(colors.fg),
            ..Default::default()
        };
        StyledText::new(self.text)
            .with_highlights(self.ranges.into_iter().map(|range| (range, mark)))
    }
}

#[cfg(test)]
mod tests {
    use super::{Highlight, Range};

    #[test]
    fn a_query_past_the_regex_limit_marks_nothing() {
        let long = "a".repeat(500_000);
        assert!(Highlight::matching("aaa", &long).ranges.is_empty());
    }

    #[test]
    fn matching_finds_every_case_insensitive_hit() {
        let found = Highlight::matching("Ely, ely, ELY and élan", "ely");
        assert_eq!(found.ranges, [0..3, 5..8, 10..13]);
        let none = Highlight::matching("abc", "");
        assert!(none.ranges.is_empty());
        let literal = Highlight::matching("a.b ab", ".");
        assert_eq!(literal.ranges, vec![Range { start: 1, end: 2 }]);
    }
}
