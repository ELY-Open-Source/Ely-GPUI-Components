use std::ops::Range;
use std::rc::Rc;

mod chrome;
mod fold;
mod gutter;
mod measure;
mod options;
mod paint;

use ely_core::layout::{ScrollbarVisibility, on_axis};
use ely_editor::{GutterColumn, fold_marker};
use gpui::{
    AnyElement, App, DragMoveEvent, ElementId, FontWeight, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement,
    Styled, Window, canvas, div, prelude::*, px, relative, transparent_black, uniform_list,
};
use measure::unchanged;
use options::{OnCodeFold, OnIndex, OnLayout, OnLine};

use super::{
    badges::DiffStat,
    diff::{DiffLine, LineKind, Stretch, diff, side_numbers},
    rows::{Place, Shown, ShownOptions, code, shown, washes},
};
use crate::{
    blame::BlameView,
    buttons::{Button, ButtonVariant, SegmentedControl},
    code_fold::{CodeFolds, Hidden, visible_rows},
    forms::{Highlight, Syntax, syntax_of},
    i18n,
    primitives::{Disclosure, FocusRing, tab_stop},
    split::{self, SPLIT_MAX, SPLIT_MIN, SplitBounds, SplitDrag, ratio_at},
    theme::{ActiveTheme, ControlSize, IconSize, TextSize},
    typography::{LEADING, selection},
};

/// How a diff lays out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffLayout {
    /// Old and new lines in one column.
    Unified,
    /// Old lines left, new lines right.
    Split,
}

/// Which side of a diff a text or pane belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffSide {
    /// The old text (left pane in split layout; removed and kept lines in unified).
    Old,
    /// The new text (right pane in split layout; added and kept lines in unified).
    New,
}

/// One search hit in the old or new text of a diff.
#[derive(Clone, Debug)]
pub struct FindSpan {
    /// Side whose text holds the hit (`Old` matches only the left pane in split; in unified, kept lines match either side).
    pub side: DiffSide,
    /// 1-based line number in that side's text, matching `DiffLine::old` / `DiffLine::new`.
    pub line: usize,
    /// Byte range in that line's text; a reversed, out-of-bounds, or mid-character range is logged and skipped.
    pub range: Range<usize>,
    /// Whether this is the active hit the host stepped to, washed over other hits and under selection.
    pub current: bool,
}

/// Colors each line with the host's spans instead of the path's syntax; a new handle is measured again.
pub type DiffHighlighter = Rc<dyn Fn(&str, &App) -> Vec<(Range<usize>, Highlight)>>;

/// A file's changes, unified or split; fills its box.
///
/// ```
/// use ely_git::{DiffLayout, DiffViewer};
///
/// let change = DiffViewer::new("change", "src/lib.rs", "let a = 1;\n", "let a = 2;\n")
///     .layout(DiffLayout::Split)
///     .on_layout(|_layout, _, _| {});
/// ```
#[derive(IntoElement)]
pub struct DiffViewer {
    id: ElementId,
    path: SharedString,
    /// How its lines read, from the path.
    pub(super) syntax: Option<&'static Syntax>,
    highlighter: Option<DiffHighlighter>,
    stretches: Rc<Vec<Stretch>>,
    stat: (usize, usize),
    layout: DiffLayout,
    split_ratio: f32,
    open: Vec<usize>,
    on_open: Option<OnIndex>,
    on_close: Option<OnIndex>,
    on_layout: Option<OnLayout>,
    on_split_ratio_change: Option<split::OnSplitRatio>,
    headless: bool,
    selected: Rc<Vec<Place>>,
    on_line: Option<OnLine>,
    hunk_action: Option<(SharedString, OnIndex)>,
    no_newline_note: bool,
    fold_controls: bool,
    code_folds: bool,
    folded_code: Vec<(DiffSide, usize)>,
    on_code_fold: Option<OnCodeFold>,
    hunk_headers: bool,
    gutter_strip: bool,
    adaptive_gutter: bool,
    show_caret: bool,
    old_blame: Option<BlameView>,
    new_blame: Option<BlameView>,
    find: Rc<Vec<FindSpan>>,
    font_family: Option<SharedString>,
    font_size: Option<f32>,
    font_weight: Option<FontWeight>,
    line_height: Option<f32>,
    scroll: Option<gpui::UniformListScrollHandle>,
    scrollbar: Option<chrome::ScrollbarStyle>,
}

impl RenderOnce for DiffViewer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shown_rows = shown(
            &self.stretches,
            ShownOptions {
                layout: self.layout,
                open: &self.open,
                closable: self.on_close.is_some(),
                notes: self.no_newline_note,
                folds: self.fold_controls,
                headers: self.hunk_headers,
            },
        );
        let folds = self
            .code_folds
            .then(|| Rc::new(CodeFolds::from_stretches(&self.stretches)));
        let hidden = folds
            .as_ref()
            .map(|folds| Hidden::new(folds, &self.folded_code));
        let rows = Rc::new(match &hidden {
            Some(hidden) => visible_rows(shown_rows, hidden),
            None => shown_rows,
        });
        let find = self.find.clone();
        let document = |right: bool| {
            Rc::new(
                rows.iter()
                    .map(|row| match row {
                        Shown::Line(_, line) => Some(line.text.clone()),
                        Shown::Pair(left, other) => if right { other } else { left }
                            .as_ref()
                            .map(|(_, line)| line.text.clone()),
                        _ => None,
                    })
                    .collect(),
            )
        };
        let left = selection::state(
            (self.id.clone(), "text-left"),
            document(false),
            false,
            window,
            cx,
        );
        let right = selection::state(
            (self.id.clone(), "text-right"),
            document(true),
            false,
            window,
            cx,
        );
        let scroll = match self.scroll.clone() {
            Some(scroll) => scroll,
            None => window
                .use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| {
                    gpui::UniformListScrollHandle::new()
                })
                .read(cx)
                .clone(),
        };
        selection::scroll(&left, scroll.clone(), cx);
        selection::scroll(&right, scroll.clone(), cx);
        selection::show_caret(&left, self.show_caret, cx);
        selection::show_caret(&right, self.show_caret, cx);
        let (left_rows, right_rows) = (left.clone(), right.clone());
        let split_bounds = window.use_keyed_state((self.id.clone(), "split-bounds"), cx, |_, _| {
            SplitBounds::default()
        });
        let drag_owner = split_bounds.entity_id();
        let draggable = self.on_split_ratio_change.is_some();
        // A divider stands only while some shown row splits in two.
        let divided = self.layout == DiffLayout::Split
            && rows
                .iter()
                .any(|row| matches!(row, Shown::Pair(..) | Shown::Note { .. }));
        let focus = tab_stop(
            (self.id.clone(), "split-focus").into(),
            draggable && divided,
            window,
            cx,
        );
        let measure_bounds = split_bounds.clone();
        let scrollbar = self.scrollbar;
        let split = self.layout == DiffLayout::Split;
        let track = scrollbar.map_or(Pixels::ZERO, |style| style.track(window, cx));
        let hairline = cx.theme().hairline();
        let split_scrollbars = split && scrollbar.is_some() && track > Pixels::ZERO;
        let divider_width = if split_scrollbars {
            hairline
        } else if scrollbar.is_some() && track > Pixels::ZERO {
            track * 2.0
        } else {
            cx.theme()
                .icon_size(IconSize::Xs)
                .to_pixels(window.rem_size())
        };
        let handle_width = if split_scrollbars {
            cx.theme()
                .icon_size(IconSize::Xs)
                .to_pixels(window.rem_size())
                .max(cx.theme().scrollbar_track().to_pixels(window.rem_size()))
        } else {
            divider_width
        };
        let colors = cx.theme().colors.clone();
        let layout = SegmentedControl::new(
            (self.id.clone(), "layout"),
            match self.layout {
                DiffLayout::Unified => "unified",
                DiffLayout::Split => "split",
            },
        )
        .size(ControlSize::Sm)
        .segment("unified", i18n::text(cx, "git.diff.unified", &[]), None)
        .segment("split", i18n::text(cx, "git.diff.split", &[]), None);
        let layout = match self.on_layout.clone() {
            Some(on_layout) => layout.on_change(move |key, window, cx| {
                let next = if key.as_ref() == "split" {
                    DiffLayout::Split
                } else {
                    DiffLayout::Unified
                };
                on_layout(next, window, cx)
            }),
            None => layout,
        };
        let digits = gutter::digits(&self.stretches);
        let family = self.font_family.clone();
        let family = family.unwrap_or_else(|| cx.theme().mono_family.clone());
        let theme_size = cx
            .theme()
            .text_size(TextSize::Xs)
            .to_pixels(window.rem_size());
        let small_text_size = cx.theme().text_size(TextSize::Sm);
        let rem_size = window.rem_size();
        let font_size = self.font_size.map(px).unwrap_or(theme_size);
        let font_weight = self.font_weight;
        let leading = self.line_height.unwrap_or(LEADING);
        let custom_typography = self.font_family.is_some()
            || self.font_size.is_some()
            || self.font_weight.is_some()
            || self.line_height.is_some();
        let advance = gutter::advance(family.clone(), font_size, font_weight, window);
        let number_width = gutter::number_width(
            self.adaptive_gutter,
            custom_typography,
            digits,
            advance,
            font_size,
            theme_size,
        );
        let old_blame_width = self.old_blame.as_ref().map_or(Pixels::ZERO, |view| {
            paint::blame_total(
                GutterColumn::width(view, advance, rem_size, window, cx),
                advance,
                cx.theme().hairline(),
            )
        });
        let new_blame_width = self.new_blame.as_ref().map_or(Pixels::ZERO, |view| {
            paint::blame_total(
                GutterColumn::width(view, advance, rem_size, window, cx),
                advance,
                cx.theme().hairline(),
            )
        });
        let unified_blame_width = old_blame_width.max(new_blame_width);
        let old_blame = self.old_blame.clone();
        let new_blame = self.new_blame.clone();
        // The whole row list uses the code size, headers included, so one height fits all.
        let row_height = custom_typography.then(|| (font_size * leading).ceil());
        let (id, on_open, on_close) =
            (self.id.clone(), self.on_open.clone(), self.on_close.clone());
        let syntax = self.syntax;
        let highlighter = self.highlighter.clone();
        let (button, button_height) = (
            self.hunk_action.is_some(),
            cx.theme().control_height(ControlSize::Sm),
        );
        let button_height_px = button_height.to_pixels(window.rem_size());
        let row_height = row_height.map(|height| {
            if button {
                height.max(button_height_px)
            } else {
                height
            }
        });
        let (selected, on_line, hunk_action) = (
            self.selected.clone(),
            self.on_line.clone(),
            self.hunk_action.clone(),
        );
        let folded_code = Rc::new(self.folded_code.clone());
        let on_code_fold = self.on_code_fold.clone();
        let fold_size = cx
            .theme()
            .icon_size(IconSize::Xs)
            .to_pixels(window.rem_size());
        let fold_width = gutter::fold_width(self.adaptive_gutter, advance, fold_size);
        let fold_label = i18n::text(cx, "git.diff.code_fold", &[]);
        let adaptive = self.adaptive_gutter;
        let gutter_strip = self.gutter_strip;
        let gap = window.rem_size() * 0.5;
        let gutter_geometry = gutter::Geometry {
            adaptive,
            gutter_strip,
            advance,
            gap,
            number_width,
            fold_width,
            fold_slot: folds.is_some() || adaptive,
        };
        let split_ratio = self.split_ratio.clamp(SPLIT_MIN, SPLIT_MAX);
        let split_label = split::label(cx);
        let left_track = if split {
            if split_scrollbars {
                track
            } else {
                (track - divider_width * 0.5).max(Pixels::ZERO)
            }
        } else {
            track
        };
        let horizontal = window
            .use_keyed_state((self.id.clone(), "hscroll"), cx, |_, _| {
                Rc::new(chrome::HorizontalState::default())
            })
            .read(cx)
            .clone();
        let geometry =
            chrome::geometry(&split_bounds, split, divider_width, split_ratio, window, cx);
        let scroll_layout = measure::scroll_layout(
            &self,
            rows.as_ref(),
            &colors,
            &family,
            measure::Metrics {
                font_size,
                leading,
                weight: font_weight.unwrap_or_default(),
                number_width,
                fold_width,
                divider_width,
                split,
                split_ratio,
                viewport_width: geometry.row_width,
                track,
                left_track,
                gutter_strip,
                adaptive,
                advance,
                old_blame_width,
                new_blame_width,
                unified_blame_width,
                folds: gutter_geometry.fold_slot,
                gap,
            },
            window,
            cx,
        );
        if scrollbar.is_some() {
            horizontal.configure(&scroll_layout, split);
        }
        let horizontal_rows = horizontal.clone();
        let list = uniform_list(
            (self.id.clone(), "rows"),
            rows.len(),
            move |range, window, cx| {
                let window: &Window = window;
                let blame_cell =
                    |blame: Option<(&BlameView, Option<usize>)>, at: &str, width, cx: &App| {
                        blame.map(|(view, line)| {
                            paint::blame_cell(paint::BlameCell {
                                view,
                                line,
                                at,
                                width,
                                advance,
                                rem_size,
                                window,
                                cx,
                            })
                        })
                    };
                let colors = cx.theme().colors.clone();
                let hairline = cx.theme().hairline();
                let offsets = [
                    horizontal_rows.offset_x(0),
                    horizontal_rows.offset_x(1),
                    horizontal_rows.offset_x(2),
                ];
                let fold_view = fold::FoldControls {
                    id: &id,
                    handler: on_code_fold.clone(),
                    label: &fold_label,
                    width: fold_width,
                    colors: &colors,
                    leading,
                };
                let number = |value, at| paint::number(value, at, number_width, colors.fg_subtle);
                let content_padding = gutter_geometry.content_padding();
                let fold_slot = gutter_geometry.fold_slot;
                // A pickable split side adds its own border inside the row's; the strip reaches past both.
                let gutter = |at, nested| {
                    paint::gutter(at, nested, gutter_strip, adaptive, hairline, colors.sunken)
                };
                let fold_target =
                    |old, new| gutter::fold_target(folds.as_deref(), &folded_code, old, new);
                let side = paint::Side {
                    id: &id,
                    window,
                    colors: &colors,
                    hairline,
                    gutter_strip,
                    adaptive,
                    content_padding,
                    fold_slot,
                    number_width,
                    fold_width,
                    advance,
                    rem_size,
                    offsets,
                    split,
                    track,
                    left_track,
                    syntax,
                    highlighter: highlighter.as_ref(),
                    find: &find,
                    old_blame: &old_blame,
                    new_blame: &new_blame,
                    old_blame_width,
                    new_blame_width,
                    selected: &selected,
                    on_line: on_line.as_ref(),
                    on_code_fold: on_code_fold.as_ref(),
                    fold_label: &fold_label,
                    leading,
                };
                let divider = |ix: usize| split::divider_gap(&id, ix, divider_width);
                range
                    .map(|ix| {
                        let row = div()
                            .w_full()
                            .flex()
                            .px_2()
                            .border_1()
                            .border_color(transparent_black())
                            .whitespace_nowrap()
                            .line_height(relative(leading))
                            .when(track > Pixels::ZERO, |row| row.px_0())
                            .when(track > Pixels::ZERO && !split, |row| row.pr(track))
                            .when(track > Pixels::ZERO && !split && !gutter_strip, |row| {
                                row.pl_2()
                            })
                            // Rows share one height; the hunk button sets it.
                            .when_some(row_height, |row, height| row.h(height))
                            .when(button && row_height.is_none(), |row| row.h(button_height))
                            .when(button, |row| row.items_center());
                        match &rows[ix] {
                            Shown::Header(stretch, header) => {
                                let stretch = *stretch;
                                let action = hunk_action.clone().map(|(label, run)| {
                                    Button::new((id.clone(), format!("hunk-{stretch}")), label)
                                        .variant(ButtonVariant::Ghost)
                                        .size(ControlSize::Sm)
                                        .on_click(move |_, window, cx| run(stretch, window, cx))
                                });
                                row.id(ix)
                                    .debug_selector(move || format!("diff-hunk-{stretch}"))
                                    .role(Role::Heading)
                                    .aria_label(header.clone())
                                    .bg(colors.hover)
                                    .items_center()
                                    .text_color(colors.fg_muted)
                                    .child(div().flex_1().min_w_0().child(header.clone()))
                                    .children(action)
                                    .into_any_element()
                            }
                            Shown::Line(place, line) => {
                                let (wash, _) = washes(line.kind, &colors);
                                let sign = match line.kind {
                                    LineKind::Same => " ",
                                    LineKind::Added => "+",
                                    LineKind::Removed => "−",
                                };
                                let fold = fold_target(line.old, line.new);
                                let marker = fold
                                    .filter(|(_, _, folded)| *folded)
                                    .map(|(side, line, _)| fold_view.marker(side, line, cx));
                                let blame = match (new_blame.as_ref(), line.new) {
                                    (Some(view), Some(line)) => Some((view, Some(line - 1))),
                                    _ => old_blame
                                        .as_ref()
                                        .zip(line.old)
                                        .map(|(view, line)| (view, Some(line - 1))),
                                };
                                let row = row
                                    .when(gutter_strip, |row| row.pl_0())
                                    .when(!gutter_strip, |row| row.gap_2())
                                    .when_some(wash, |row, wash| row.bg(wash));
                                let gutter = gutter(ix.to_string(), false).children(blame_cell(
                                    blame,
                                    &ix.to_string(),
                                    unified_blame_width,
                                    cx,
                                ));
                                let gutter = if adaptive {
                                    gutter.child(
                                        paint::adaptive_content(content_padding)
                                            .child(number(line.old, format!("{ix}-old")))
                                            .child(paint::spacer(gap))
                                            .child(number(line.new, format!("{ix}-new")))
                                            .when(fold_slot, |gutter| {
                                                gutter.child(match fold {
                                                    Some((side, line, folded)) => {
                                                        fold_view.control(side, line, folded, cx)
                                                    }
                                                    None => div()
                                                        .flex_none()
                                                        .w(fold_width)
                                                        .into_any_element(),
                                                })
                                            }),
                                    )
                                } else {
                                    gutter
                                        .child(number(line.old, format!("{ix}-old")))
                                        .child(number(line.new, format!("{ix}-new")))
                                        .when(fold_slot, |gutter| {
                                            gutter.child(match fold {
                                                Some((side, line, folded)) => {
                                                    fold_view.control(side, line, folded, cx)
                                                }
                                                None => div()
                                                    .flex_none()
                                                    .w(fold_width)
                                                    .into_any_element(),
                                            })
                                        })
                                };
                                paint::pick_line(
                                    paint::Pick {
                                        element: row,
                                        own: ElementId::from(ix),
                                        place: *place,
                                        line,
                                        washed: true,
                                        selected: &selected,
                                        on_line: on_line.as_ref(),
                                        id: &id,
                                        colors: &colors,
                                    },
                                    cx,
                                )
                                .child(gutter)
                                .child(
                                    div()
                                        .flex_none()
                                        .text_color(colors.fg_subtle)
                                        .when(gutter_strip, |sign| sign.pr_2())
                                        .child(sign),
                                )
                                .child(
                                    div()
                                        .debug_selector(move || format!("diff-text-{ix}"))
                                        .flex_1()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .child(
                                            div()
                                                .debug_selector(move || format!("diff-code-{ix}"))
                                                .whitespace_nowrap()
                                                .relative()
                                                .left(offsets[0])
                                                .child(selection::fragment(
                                                    (id.clone(), format!("text-{ix}")),
                                                    left_rows.clone(),
                                                    ix,
                                                    code(
                                                        line,
                                                        &colors,
                                                        syntax,
                                                        highlighter.as_ref(),
                                                        selection::range(&left_rows, ix, cx),
                                                        (&find, None),
                                                        cx,
                                                    ),
                                                )),
                                        )
                                        .children(marker),
                                )
                                .into_any_element()
                            }
                            Shown::Pair(left, right) => {
                                let (old, new) = side_numbers(
                                    left.as_ref().map(|(_, line)| line),
                                    right.as_ref().map(|(_, line)| line),
                                );
                                let right_fold = right
                                    .as_ref()
                                    .and_then(|(_, line)| fold_target(None, line.new));
                                let left_fold = left
                                    .as_ref()
                                    .and_then(|(_, line)| fold_target(line.old, None));
                                let pair_wash = |line: Option<&(Place, DiffLine)>| match line {
                                    Some((place, _)) if selected.contains(place) => {
                                        Some(colors.selection)
                                    }
                                    Some((_, line)) => washes(line.kind, &colors).0,
                                    None => Some(colors.hover.opacity(0.5)),
                                };
                                row.id(ix)
                                    .when(gutter_strip, |row| row.pl_0())
                                    .child(
                                        div()
                                            .debug_selector(move || format!("diff-split-{ix}"))
                                            .relative()
                                            .flex_1()
                                            .min_w_0()
                                            .flex()
                                            .child(paint::pair_background(
                                                ix,
                                                split_ratio,
                                                divider_width,
                                                hairline,
                                                pair_wash(left.as_ref()),
                                                pair_wash(right.as_ref()),
                                            ))
                                            .child(side.render(
                                                paint::SideRow {
                                                    line: left.as_ref(),
                                                    shown: old,
                                                    at: &format!("left-{ix}"),
                                                    ix,
                                                    selection: &left_rows,
                                                    noted: false,
                                                    pane: DiffSide::Old,
                                                    grow: split_ratio,
                                                    fold: left_fold,
                                                },
                                                cx,
                                            ))
                                            .child(divider(ix))
                                            .child(side.render(
                                                paint::SideRow {
                                                    line: right.as_ref(),
                                                    shown: new,
                                                    at: &format!("right-{ix}"),
                                                    ix,
                                                    selection: &right_rows,
                                                    noted: false,
                                                    pane: DiffSide::New,
                                                    grow: 1.0 - split_ratio,
                                                    fold: right_fold,
                                                },
                                                cx,
                                            ))
                                            .child(paint::divider_canvas(measure_bounds.clone())),
                                    )
                                    .into_any_element()
                            }
                            Shown::Note { old, new } if split => row
                                .id(ix)
                                .when(gutter_strip, |row| row.pl_0())
                                .child(
                                    div()
                                        .debug_selector(move || format!("diff-split-{ix}"))
                                        .relative()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .child(paint::pair_background(
                                            ix,
                                            split_ratio,
                                            divider_width,
                                            hairline,
                                            (!*old).then_some(colors.hover.opacity(0.5)),
                                            (!*new).then_some(colors.hover.opacity(0.5)),
                                        ))
                                        .child(side.render(
                                            paint::SideRow {
                                                line: None,
                                                shown: None,
                                                at: &format!("left-{ix}"),
                                                ix,
                                                selection: &left_rows,
                                                noted: *old,
                                                pane: DiffSide::Old,
                                                grow: split_ratio,
                                                fold: None,
                                            },
                                            cx,
                                        ))
                                        .child(divider(ix))
                                        .child(side.render(
                                            paint::SideRow {
                                                line: None,
                                                shown: None,
                                                at: &format!("right-{ix}"),
                                                ix,
                                                selection: &right_rows,
                                                noted: *new,
                                                pane: DiffSide::New,
                                                grow: 1.0 - split_ratio,
                                                fold: None,
                                            },
                                            cx,
                                        ))
                                        .child(paint::divider_canvas(measure_bounds.clone())),
                                )
                                .into_any_element(),
                            Shown::Note { .. } => {
                                let gutter = gutter(ix.to_string(), false).children(blame_cell(
                                    new_blame.as_ref().or(old_blame.as_ref()).zip(Some(None)),
                                    &ix.to_string(),
                                    unified_blame_width,
                                    cx,
                                ));
                                let gutter = if adaptive {
                                    gutter.child(
                                        paint::adaptive_content(content_padding)
                                            .child(number(None, format!("{ix}-old")))
                                            .child(paint::spacer(gap))
                                            .child(number(None, format!("{ix}-new")))
                                            .when(fold_slot, |gutter| {
                                                gutter.child(div().flex_none().w(fold_width))
                                            }),
                                    )
                                } else {
                                    gutter
                                        .child(number(None, format!("{ix}-old")))
                                        .child(number(None, format!("{ix}-new")))
                                        .when(fold_slot, |gutter| {
                                            gutter.child(div().flex_none().w(fold_width))
                                        })
                                };
                                row.id(ix)
                                    .when(gutter_strip, |row| row.pl_0())
                                    .when(!gutter_strip, |row| row.gap_2())
                                    .child(gutter)
                                    .child(
                                        div()
                                            .flex_none()
                                            .text_color(colors.fg_subtle)
                                            .when(gutter_strip, |sign| sign.pr_2())
                                            .child(" "),
                                    )
                                    .child(paint::note(&id, ix.to_string(), colors.fg_muted, cx))
                                    .into_any_element()
                            }
                            Shown::Fold(fold) => {
                                let (stretch, count, expanded) =
                                    (fold.stretch, fold.count, fold.expanded);
                                let run = if expanded {
                                    on_close.clone()
                                } else {
                                    on_open.clone()
                                };
                                let said = unchanged(cx, count);
                                let role = if run.is_some() {
                                    Role::Button
                                } else {
                                    Role::Label
                                };
                                row.id((id.clone(), format!("fold-{stretch}")))
                                    .debug_selector(move || format!("diff-fold-{stretch}"))
                                    .role(role)
                                    .aria_label(said.clone())
                                    .justify_center()
                                    .bg(colors.hover.opacity(0.5))
                                    .text_color(colors.fg_subtle)
                                    .when_some(run, |row, run| {
                                        row.tab_index(0)
                                            .border_1()
                                            .border_color(gpui::transparent_black())
                                            .focus_ring(cx)
                                            .aria_expanded(expanded)
                                            .cursor_pointer()
                                            .hover(|row| row.text_color(colors.fg))
                                            .on_mouse_down(MouseButton::Left, |_, window, _| {
                                                window.prevent_default()
                                            })
                                            .on_click(move |_, window, cx| run(stretch, window, cx))
                                    })
                                    .child(format!("⋯ {said}"))
                                    .into_any_element()
                            }
                        }
                    })
                    .collect()
            },
        )
        .track_scroll(&scroll)
        .when(scrollbar.is_some(), on_axis)
        .size_full();
        let line_left = divided
            .then(|| {
                let state = split_bounds.read(cx);
                let row = state.row;
                let area = state.area;
                (area.size.width > Pixels::ZERO && row.size.width > divider_width).then(|| {
                    let divider_left =
                        row.left() - area.left() + (row.size.width - divider_width) * split_ratio;
                    divider_left + divider_width * 0.5 - handle_width * 0.5
                })
            })
            .flatten();
        let area_bounds = split_bounds.clone();
        let area_canvas = canvas(
            move |bounds, window, cx| {
                if area_bounds.read(cx).area != bounds {
                    area_bounds.update(cx, |split, cx| {
                        split.area = bounds;
                        cx.notify();
                    });
                    window.request_animation_frame();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0()
        .into_any_element();
        let gutter = chrome::GutterStrip::new(
            gutter_strip,
            track,
            hairline,
            gap,
            [
                gutter_geometry.unified_width(unified_blame_width),
                gutter_geometry.split_width(old_blame_width),
                gutter_geometry.split_width(new_blame_width),
            ],
            colors.sunken,
        );
        let gutter_backdrop = chrome::gutter_backdrop(geometry, track, gutter);
        let (body, scrollbars) = chrome::frame(chrome::Chrome {
            id: &self.id,
            content: selection::surface(
                (self.id.clone(), "select-left"),
                left,
                selection::surface((self.id.clone(), "select-right"), right, list, cx).size_full(),
                cx,
            )
            .size_full()
            .into_any_element(),
            scroll: &scroll,
            state: horizontal.clone(),
            style: scrollbar,
            track,
            geometry,
            text_left: scroll_layout.text_left,
            gutter,
        });
        let horizontal_wheel = chrome::wheel_handler(horizontal, geometry, split_bounds.clone());
        let drag_bounds = split_bounds;
        let drag_handler = self.on_split_ratio_change.clone();
        div()
            .id((self.id.clone(), "split-surface"))
            .on_drag_move(move |event: &DragMoveEvent<SplitDrag>, window, cx| {
                if !divided || event.drag(cx).owner != drag_owner {
                    return;
                }
                let Some(on_change) = &drag_handler else {
                    return;
                };
                let bounds = drag_bounds.read(cx).row;
                if let Some(next) = ratio_at(event.event.position.x, bounds, divider_width)
                    && (next - split_ratio).abs() > f32::EPSILON
                {
                    on_change(next, window, cx);
                }
            })
            .size_full()
            .flex()
            .flex_col()
            .text_size(small_text_size)
            .when(!self.headless, |view| {
                view.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .px_2()
                        .py_1p5()
                        .border_b_1()
                        .border_color(colors.border)
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(colors.fg)
                                .child(self.path),
                        )
                        .child(DiffStat::new(self.stat.0, self.stat.1))
                        .child(layout),
                )
            })
            .child(
                div()
                    .id((self.id.clone(), "diff-scroll-area"))
                    .on_scroll(horizontal_wheel)
                    .relative()
                    .debug_selector(|| "diff-split-area".to_owned())
                    .flex_1()
                    .min_h_0()
                    .font_family(family)
                    .text_size(font_size)
                    .when_some(font_weight, |view, weight| view.font_weight(weight))
                    .child(gutter_backdrop)
                    .child(body)
                    .child(area_canvas)
                    .when_some(line_left, |view, left| {
                        view.child(split::splitter(
                            split::Splitter {
                                id: &self.id,
                                left,
                                split_ratio,
                                label: split_label,
                                line: colors.border,
                                hairline,
                                divider_width: handle_width,
                                focus: draggable.then_some(focus),
                                drag_owner,
                                on_change: self.on_split_ratio_change,
                            },
                            cx,
                        ))
                    })
                    .children(scrollbars),
            )
    }
}
