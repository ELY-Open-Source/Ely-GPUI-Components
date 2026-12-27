use std::{ops::Range, rc::Rc};

use gpui::{
    App, ElementId, HighlightStyle, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, StyledText, Window, div, prelude::*,
    relative,
};

use crate::{
    buttons::{Button, ButtonVariant, CopyButton, IconButton},
    documents::CodeSelect,
    editor::code_colors,
    forms::Run,
    layout::on_axis,
    primitives::{Disclosure, IconName},
    theme::{ActiveTheme, ControlSize, Radius, TextSize},
};

/// Lines a block shows before it folds.
const FOLD_AFTER: usize = 14;

/// Where `code` folds after `lines`: the byte end of the lines kept, when there are more.
pub(crate) fn fold_at(code: &str, lines: usize) -> Option<usize> {
    code.match_indices('\n')
        .nth(lines.checked_sub(1)?)
        .map(|(at, _)| at)
        .filter(|at| code[at + 1..].contains(|c: char| !c.is_whitespace()))
}

/// Code in a message: its language, a copy button, and the owner's download, run and apply; long code folds to a few lines until opened.
///
/// ```
/// use ely_chat::CodeBlock;
///
/// let code = CodeBlock::new("code", "fn main() {}").language("rust").on_apply(|_, _| {});
/// ```
#[derive(IntoElement)]
pub struct CodeBlock {
    id: ElementId,
    code: SharedString,
    language: Option<SharedString>,
    on_download: Option<Run>,
    on_run: Option<Run>,
    on_apply: Option<Run>,
    select: Option<CodeSelect>,
}

impl CodeBlock {
    /// A block under `id` of `code`.
    pub fn new(id: impl Into<ElementId>, code: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            code: code.into(),
            language: None,
            on_download: None,
            on_run: None,
            on_apply: None,
            select: None,
        }
    }

    /// Joins the block to the body's pointer selection, as the `code`
    /// hand-off gave; without it the pointer misses the block.
    pub fn select(mut self, select: CodeSelect) -> Self {
        self.select = Some(select);
        self
    }

    /// The language named in its header, such as `rust`; `code` unless set.
    pub fn language(mut self, language: impl Into<SharedString>) -> Self {
        self.language = Some(language.into());
        self
    }

    /// Offers to save the code as a file.
    pub fn on_download(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_download = Some(Rc::new(handler));
        self
    }

    /// Offers to run the code.
    pub fn on_run(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_run = Some(Rc::new(handler));
        self
    }

    /// Puts the code where it belongs, such as into the open file.
    pub fn on_apply(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_apply = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for CodeBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let open = window.use_keyed_state((self.id.clone(), "open"), cx, |_, _| false);
        let opened = *open.read(cx);
        let code = self.code.trim_end_matches('\n').to_string();
        let fold = fold_at(&code, FOLD_AFTER).filter(|_| !opened);
        let hidden = fold.map(|at| code[at..].lines().count() - 1);
        let shown = fold.map_or(code.as_str(), |at| &code[..at]).to_string();
        // The laid-out text joins the body's selection; a folded block selects what it shows.
        let drawn = StyledText::new(shown.clone());
        let mut wash = (self.select.as_ref()).map_or(Vec::new(), |select| {
            select.fill(&shown, drawn.layout().clone(), cx)
        });
        let styles = washed(code_colors(&shown, cx), wash.pop());
        let drawn = drawn.with_highlights(styles);
        let theme = cx.theme();
        let colors = theme.colors.clone();
        let action = |key: &str, icon: IconName, tip: &'static str, run: Option<Run>| {
            run.map(|run| {
                IconButton::new((self.id.clone(), key.to_string()), icon)
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .tooltip(tip)
                    .on_click(move |_, window, cx| run(window, cx))
            })
        };
        let lines = code.lines().count();
        let toggle = open.clone();
        let select = self.select.clone();
        div()
            .when_some(select, |block, select| {
                block.on_children_prepainted(move |_, _, cx| select.prepainted(cx))
            })
            .flex()
            .flex_col()
            .rounded(theme.radius(Radius::Md))
            .border_1()
            .border_color(colors.border)
            .bg(colors.sunken)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .pl_3()
                    .pr_1()
                    .py_0p5()
                    .border_b_1()
                    .border_color(colors.border)
                    .child(
                        div()
                            .flex_1()
                            .text_size(theme.text_size(TextSize::Xs))
                            .text_color(colors.fg_subtle)
                            .child(self.language.clone().unwrap_or_else(|| "code".into())),
                    )
                    .children(action("run", IconName::Play, "Run", self.on_run))
                    .children(action("apply", IconName::Check, "Apply", self.on_apply))
                    .children(action(
                        "download",
                        IconName::Download,
                        "Download",
                        self.on_download,
                    ))
                    .child(CopyButton::new((self.id.clone(), "copy"), code.clone())),
            )
            .child(
                on_axis(div().id((self.id.clone(), "code")))
                    .overflow_x_scroll()
                    .px_3()
                    .py_2()
                    .font_family(theme.mono_family.clone())
                    .text_size(theme.text_size(TextSize::Sm))
                    .line_height(relative(1.55))
                    .text_color(colors.syntax.variable)
                    .whitespace_nowrap()
                    .child(drawn),
            )
            .when(lines > FOLD_AFTER, |block| {
                block.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .px_1()
                        .py_0p5()
                        .border_t_1()
                        .border_color(colors.border)
                        .child(
                            Button::new(
                                (self.id.clone(), "fold"),
                                match hidden {
                                    Some(hidden) => format!("Show {hidden} more lines"),
                                    None => "Show less".to_string(),
                                },
                            )
                            .variant(ButtonVariant::Ghost)
                            .size(ControlSize::Sm)
                            .on_click(move |_, _, cx| {
                                toggle.update(cx, |open, cx| {
                                    *open = !*open;
                                    crate::info!("code block: open {}", *open);
                                    cx.notify();
                                })
                            }),
                        )
                        .child(Disclosure::new((self.id.clone(), "chevron"), opened)),
                )
            })
    }
}

/// `spans`, sorted and apart, with `wash` laid over the bytes it covers, in one pass.
fn washed(
    spans: impl IntoIterator<Item = (Range<usize>, HighlightStyle)>,
    wash: Option<(Range<usize>, HighlightStyle)>,
) -> Vec<(Range<usize>, HighlightStyle)> {
    let Some((wash, over)) = wash else {
        return spans.into_iter().collect();
    };
    let mut out = Vec::new();
    let mut at = wash.start;
    for (range, style) in spans {
        if range.start < wash.start {
            out.push((range.start..range.end.min(wash.start), style));
        }
        let gap = range.start.min(wash.end);
        if at < gap {
            out.push((at..gap, over));
            at = gap;
        }
        let inside = range.start.max(wash.start)..range.end.min(wash.end);
        if !inside.is_empty() {
            at = inside.end;
            out.push((inside, style.highlight(over)));
        }
        if range.end > wash.end {
            out.push((range.start.max(wash.end)..range.end, style));
        }
    }
    if at < wash.end {
        out.push((at..wash.end, over));
    }
    out
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use gpui::{HighlightStyle, hsla};

    use super::{fold_at, washed};

    /// A style told apart by its hue.
    fn hue(h: f32) -> HighlightStyle {
        HighlightStyle {
            color: Some(hsla(h, 1.0, 0.5, 1.0)),
            ..HighlightStyle::default()
        }
    }

    #[test]
    fn a_wash_lays_under_the_colors_it_crosses() {
        let wash = HighlightStyle {
            background_color: Some(hsla(0.5, 1.0, 0.5, 1.0)),
            ..HighlightStyle::default()
        };
        let spans = vec![(0..2, hue(0.1)), (4..6, hue(0.2)), (8..10, hue(0.3))];
        assert_eq!(
            washed(spans.clone(), Some((1..9, wash))),
            vec![
                (0..1, hue(0.1)),
                (1..2, hue(0.1).highlight(wash)),
                (2..4, wash),
                (4..6, hue(0.2).highlight(wash)),
                (6..8, wash),
                (8..9, hue(0.3).highlight(wash)),
                (9..10, hue(0.3)),
            ]
        );
        assert_eq!(
            washed(spans.clone(), None),
            spans,
            "no wash, the colors alone"
        );
        assert_eq!(
            washed(Vec::new(), Some((3..5, wash))),
            vec![(3..5, wash)],
            "a wash over plain text"
        );
    }

    #[test]
    fn a_wash_reads_each_color_once() {
        let count = 10_000;
        let wash = (5..count * 2 - 5, HighlightStyle::default());
        for wash in [None, Some(wash)] {
            let read = Cell::new(0);
            let spans = (0..count).map(|k| {
                read.set(read.get() + 1);
                (k * 2..k * 2 + 1, hue(0.1))
            });
            let out = washed(spans, wash);
            assert_eq!(read.get(), count, "each color read once");
            assert!(out.len() <= count * 2 + 2, "{} runs", out.len());
        }
    }

    #[test]
    fn long_code_folds_after_its_lines() {
        assert_eq!(fold_at("a\nb\nc", 2), Some(3));
        assert_eq!(fold_at("a\nb", 2), None, "two lines fit");
        assert_eq!(
            fold_at("a\nb\n\n", 2),
            None,
            "blank lines past the fold do not count"
        );
        assert_eq!(fold_at("a", 0), None);
    }
}
