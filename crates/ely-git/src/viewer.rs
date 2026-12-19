use std::ops::Range;
use std::rc::Rc;

mod options;
mod paint;

use ely_editor::{GutterColumn, fold_marker};
use gpui::{
    AnyElement, App, DragMoveEvent, ElementId, FontWeight, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement,
    Styled, Window, canvas, div, font, prelude::*, px, relative, transparent_black, uniform_list,
};

use super::{
    badges::DiffStat,
    diff::{DiffLine, LineKind, Stretch, diff, side_numbers},
    rows::{Place, Shown, ShownOptions, code, shown, spoken, washes},
};
use crate::{
    blame::BlameView,
    buttons::{Button, ButtonVariant, SegmentedControl},
    code_fold::{CodeFolds, Hidden, visible_rows},
    forms::{Syntax, syntax_of},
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

/// Unchanged lines kept around each change.
const CONTEXT: usize = 3;

type OnIndex = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type OnLayout = Rc<dyn Fn(DiffLayout, &mut Window, &mut App)>;
type OnLine = Rc<dyn Fn(Place, bool, &mut Window, &mut App)>;
type OnCodeFold = Rc<dyn Fn(DiffSide, usize, &mut Window, &mut App)>;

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
    old_blame: Option<BlameView>,
    new_blame: Option<BlameView>,
    find: Rc<Vec<FindSpan>>,
    font_family: Option<SharedString>,
    font_size: Option<f32>,
    font_weight: Option<FontWeight>,
    line_height: Option<f32>,
}

/// A folded stretch's size, as the viewer says it.
fn unchanged(cx: &App, count: usize) -> SharedString {
    i18n::text(
        cx,
        if count == 1 {
            "git.diff.unchanged.one"
        } else {
            "git.diff.unchanged.other"
        },
        &[("n", &count.to_string())],
    )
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
        let scroll = window
            .use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| {
                gpui::UniformListScrollHandle::new()
            })
            .read(cx)
            .clone();
        selection::scroll(&left, scroll.clone(), cx);
        selection::scroll(&right, scroll.clone(), cx);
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
        let theme = cx.theme();
        let divider_width = theme.icon_size(IconSize::Xs).to_pixels(window.rem_size());
        let hairline = theme.hairline();
        let colors = theme.colors.clone();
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
        let layout = match self.on_layout {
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
        let digits = self
            .stretches
            .iter()
            .flat_map(|stretch| match stretch {
                Stretch::Hunk { lines, .. } | Stretch::Folded(lines) => lines.iter(),
            })
            .flat_map(|line| [line.old, line.new])
            .flatten()
            .max()
            .unwrap_or(1)
            .to_string()
            .len()
            .max(2);
        let family = self.font_family.clone();
        let family = family.unwrap_or_else(|| theme.mono_family.clone());
        let rem_size = window.rem_size();
        let theme_size = theme.text_size(TextSize::Xs).to_pixels(rem_size);
        let font_size = self.font_size.map(px).unwrap_or(theme_size);
        let font_weight = self.font_weight;
        let leading = self.line_height.unwrap_or(LEADING);
        let custom_typography = self.font_family.is_some()
            || self.font_size.is_some()
            || self.font_weight.is_some()
            || self.line_height.is_some();
        let advance = {
            let mut code_font = font(family.clone());
            code_font.weight = font_weight.unwrap_or_default();
            let resolved = window.text_system().resolve_font(&code_font);
            window
                .text_system()
                .advance(resolved, font_size, '0')
                .map(|size| size.width)
                .unwrap_or_else(|error| {
                    log::error!("diff viewer: no code font advance: {error:#}; gutter guessed");
                    font_size * 0.62
                })
        };
        let number_width = if custom_typography {
            advance * digits as f32 + font_size * 0.8
        } else {
            theme_size * (digits as f32 * 0.62 + 0.8)
        };
        let old_blame_width = self.old_blame.as_ref().map_or(Pixels::ZERO, |view| {
            GutterColumn::width(view, advance, rem_size, window, cx)
        });
        let new_blame_width = self.new_blame.as_ref().map_or(Pixels::ZERO, |view| {
            GutterColumn::width(view, advance, rem_size, window, cx)
        });
        let unified_blame_width = old_blame_width.max(new_blame_width);
        let old_blame = self.old_blame.clone();
        let new_blame = self.new_blame.clone();
        // The whole row list uses the code size, headers included, so one height fits all.
        let row_height = custom_typography.then(|| (font_size * leading).ceil());
        let (id, on_open, on_close) =
            (self.id.clone(), self.on_open.clone(), self.on_close.clone());
        let syntax = self.syntax;
        let (button, button_height) = (
            self.hunk_action.is_some(),
            theme.control_height(ControlSize::Sm),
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
        let fold_size = theme.icon_size(IconSize::Xs).to_pixels(window.rem_size());
        let fold_width = fold_size * 4.0 / 3.0;
        let fold_label = i18n::text(cx, "git.diff.code_fold", &[]);
        let gutter_strip = self.gutter_strip;
        let split = self.layout == DiffLayout::Split;
        let split_ratio = self.split_ratio.clamp(SPLIT_MIN, SPLIT_MAX);
        let split_label = split::label(cx);
        let list = uniform_list(
            (self.id.clone(), "rows"),
            rows.len(),
            move |range, window, cx| {
                let window: &Window = window;
                let colors = cx.theme().colors.clone();
                let hairline = cx.theme().hairline();
                let number = |value: Option<usize>| {
                    div()
                        .flex_none()
                        .w(number_width)
                        .text_right()
                        .text_color(colors.fg_subtle)
                        .children(value.map(|value| value.to_string()))
                };
                let gutter =
                    |at, nested| paint::gutter(at, nested, gutter_strip, hairline, colors.sunken);
                // Changed lines toggle when the owner picks lines; a split row washes them behind.
                let pick = |element: gpui::Div,
                            own: ElementId,
                            place: Place,
                            line: &DiffLine,
                            washed: bool,
                            cx: &App|
                 -> gpui::Stateful<gpui::Div> {
                    let picked = selected.contains(&place);
                    let element =
                        element.when(picked && washed, |element| element.bg(colors.selection));
                    match (&on_line, line.kind) {
                        (Some(on_line), LineKind::Added | LineKind::Removed) => {
                            let on_line = on_line.clone();
                            element
                                .id((id.clone(), format!("line-{}-{}", place.0, place.1)))
                                .role(Role::ListItem)
                                .aria_label(spoken(line))
                                .aria_selected(picked)
                                .tab_index(0)
                                .border_1()
                                .border_color(gpui::transparent_black())
                                .focus_ring(cx)
                                .cursor_pointer()
                                .on_mouse_down(MouseButton::Left, |_, window, _| {
                                    window.prevent_default()
                                })
                                .on_click(move |event, window, cx| {
                                    on_line(place, event.modifiers().shift, window, cx)
                                })
                        }
                        _ => element.id(own).role(Role::Label).aria_label(spoken(line)),
                    }
                };
                let fold_target =
                    |old: Option<usize>, new: Option<usize>| -> Option<(DiffSide, usize, bool)> {
                        let folds = folds.as_ref()?;
                        let old = old
                            .filter(|line| folds.starts(DiffSide::Old, *line))
                            .map(|line| (DiffSide::Old, line));
                        let new = new
                            .filter(|line| folds.starts(DiffSide::New, *line))
                            .map(|line| (DiffSide::New, line));
                        let chosen = new
                            .filter(|target| folded_code.contains(target))
                            .or_else(|| old.filter(|target| folded_code.contains(target)));
                        let target = chosen.or(new).or(old)?;
                        Some((target.0, target.1, folded_code.contains(&target)))
                    };
                let fold_control =
                    |side: DiffSide, line: usize, folded: bool, cx: &App| -> AnyElement {
                        let label = match side {
                            DiffSide::Old => "old",
                            DiffSide::New => "new",
                        };
                        let disclosure = Disclosure::new(
                            (id.clone(), format!("code-fold-{label}-{line}")),
                            !folded,
                        )
                        .size(IconSize::Xs)
                        .color(colors.fg_subtle);
                        let slot = div()
                            .id((id.clone(), format!("code-fold-slot-{label}-{line}")))
                            .debug_selector(move || format!("diff-code-fold-{label}-{line}"))
                            .flex_none()
                            .w(fold_width)
                            .h_full()
                            .flex()
                            .justify_center()
                            .items_center()
                            .child(disclosure);
                        match on_code_fold.clone() {
                            Some(handler) => slot
                                .role(Role::Button)
                                .aria_label(fold_label.clone())
                                .aria_expanded(!folded)
                                .tab_index(0)
                                .border_1()
                                .border_color(transparent_black())
                                .focus_ring(cx)
                                .cursor_pointer()
                                .hover(|slot| slot.bg(colors.hover))
                                .on_mouse_down(MouseButton::Left, |_, window, cx| {
                                    window.prevent_default();
                                    cx.stop_propagation();
                                })
                                .on_click(move |_, window, cx| {
                                    cx.stop_propagation();
                                    handler(side, line, window, cx);
                                })
                                .into_any_element(),
                            None => slot
                                .role(Role::Label)
                                .aria_label(fold_label.clone())
                                .into_any_element(),
                        }
                    };
                let folded_marker = |side: DiffSide, line: usize, cx: &App| -> AnyElement {
                    let label = match side {
                        DiffSide::Old => "old",
                        DiffSide::New => "new",
                    };
                    let marker = fold_marker(cx.theme())
                        .line_height(relative(leading * 0.8))
                        .id((id.clone(), format!("code-fold-marker-{label}-{line}")))
                        .debug_selector(move || format!("diff-code-fold-marker-{label}-{line}"))
                        .flex_none();
                    match on_code_fold.clone() {
                        Some(handler) => marker
                            .role(Role::Button)
                            .aria_label(fold_label.clone())
                            .aria_expanded(false)
                            .tab_index(0)
                            .border_1()
                            .border_color(transparent_black())
                            .focus_ring(cx)
                            .cursor_pointer()
                            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                                window.prevent_default();
                                cx.stop_propagation();
                            })
                            .on_click(move |_, window, cx| {
                                cx.stop_propagation();
                                handler(side, line, window, cx);
                            })
                            .into_any_element(),
                        None => marker
                            .role(Role::Label)
                            .aria_label(fold_label.clone())
                            .into_any_element(),
                    }
                };
                let side = |line: Option<&(Place, DiffLine)>,
                            shown: Option<usize>,
                            at: &str,
                            ix: usize,
                            selection: &gpui::Entity<selection::TextSelection>,
                            noted: bool,
                            pane: DiffSide,
                            grow: f32,
                            fold: Option<(DiffSide, usize, bool)>,
                            cx: &App|
                 -> AnyElement {
                    let own = ElementId::from(SharedString::from(at.to_string()));
                    let nested = on_line.is_some()
                        && line.is_some_and(|(_, line)| line.kind != LineKind::Same);
                    let marker = fold
                        .filter(|(_, _, folded)| *folded)
                        .map(|(side, line, _)| folded_marker(side, line, cx));
                    let (blame, blame_width) = match pane {
                        DiffSide::Old => (old_blame.as_ref(), old_blame_width),
                        DiffSide::New => (new_blame.as_ref(), new_blame_width),
                    };
                    let blame_line = line
                        .and_then(|(_, line)| match pane {
                            DiffSide::Old => line.old,
                            DiffSide::New => line.new,
                        })
                        .map(|line| line - 1);
                    let gutter = match blame {
                        Some(blame) => gutter(at.to_string(), nested).child(GutterColumn::render(
                            blame,
                            blame_line,
                            blame_width,
                            advance,
                            rem_size,
                            window,
                            cx,
                        )),
                        None => gutter(at.to_string(), nested),
                    };
                    let element = div()
                        .flex_grow(grow)
                        .flex_shrink_1()
                        .flex_basis(relative(0.))
                        .min_w_0()
                        .self_stretch()
                        .flex()
                        .items_center()
                        .gap_2()
                        .when(!gutter_strip, |side| side.overflow_hidden())
                        .child(
                            gutter
                                .child(number(shown))
                                .when_some(fold, |gutter, (fold_side, line, folded)| {
                                    gutter.child(fold_control(fold_side, line, folded, cx))
                                })
                                .when(folds.is_some() && fold.is_none(), |gutter| {
                                    gutter.child(div().flex_none().w(fold_width))
                                }),
                        )
                        .children(line.map(|(_, line)| {
                            div()
                                .debug_selector({
                                    let at = at.to_string();
                                    move || format!("diff-text-{at}")
                                })
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .flex()
                                .items_center()
                                .gap_1()
                                .child(div().whitespace_nowrap().child(selection::fragment(
                                    at.to_string(),
                                    selection.clone(),
                                    ix,
                                    code(
                                        line,
                                        &colors,
                                        syntax,
                                        selection::range(selection, ix, cx),
                                        (&find, Some(pane)),
                                        cx,
                                    ),
                                )))
                                .children(marker)
                        }))
                        .children(
                            noted.then(|| paint::note(&id, at.to_string(), colors.fg_muted, cx)),
                        );
                    match line {
                        Some((place, line)) => {
                            pick(element, own, *place, line, false, cx).into_any_element()
                        }
                        None => element.id(own).into_any_element(),
                    }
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
                                    .map(|(side, line, _)| folded_marker(side, line, cx));
                                let blame = match (new_blame.as_ref(), line.new) {
                                    (Some(view), Some(line)) => Some((view, line - 1)),
                                    _ => old_blame
                                        .as_ref()
                                        .zip(line.old)
                                        .map(|(view, line)| (view, line - 1)),
                                };
                                let row = row
                                    .when(gutter_strip, |row| row.pl_0())
                                    .gap_2()
                                    .when_some(wash, |row, wash| row.bg(wash));
                                pick(row, ElementId::from(ix), *place, line, true, cx)
                                    .child(
                                        gutter(ix.to_string(), false)
                                            .when_some(blame, |gutter, (view, line)| {
                                                gutter.child(GutterColumn::render(
                                                    view,
                                                    Some(line),
                                                    unified_blame_width,
                                                    advance,
                                                    rem_size,
                                                    window,
                                                    cx,
                                                ))
                                            })
                                            .child(number(line.old))
                                            .child(number(line.new))
                                            .when(folds.is_some(), |gutter| {
                                                gutter.child(match fold {
                                                    Some((side, line, folded)) => {
                                                        fold_control(side, line, folded, cx)
                                                    }
                                                    None => div()
                                                        .flex_none()
                                                        .w(fold_width)
                                                        .into_any_element(),
                                                })
                                            }),
                                    )
                                    .child(
                                        div().flex_none().text_color(colors.fg_subtle).child(sign),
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
                                            .child(div().whitespace_nowrap().child(
                                                selection::fragment(
                                                    (id.clone(), format!("text-{ix}")),
                                                    left_rows.clone(),
                                                    ix,
                                                    code(
                                                        line,
                                                        &colors,
                                                        syntax,
                                                        selection::range(&left_rows, ix, cx),
                                                        (&find, None),
                                                        cx,
                                                    ),
                                                ),
                                            ))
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
                                            .child(side(
                                                left.as_ref(),
                                                old,
                                                &format!("left-{ix}"),
                                                ix,
                                                &left_rows,
                                                false,
                                                DiffSide::Old,
                                                split_ratio,
                                                left_fold,
                                                cx,
                                            ))
                                            .child(divider(ix))
                                            .child(side(
                                                right.as_ref(),
                                                new,
                                                &format!("right-{ix}"),
                                                ix,
                                                &right_rows,
                                                false,
                                                DiffSide::New,
                                                1.0 - split_ratio,
                                                right_fold,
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
                                        .child(side(
                                            None,
                                            None,
                                            &format!("left-{ix}"),
                                            ix,
                                            &left_rows,
                                            *old,
                                            DiffSide::Old,
                                            split_ratio,
                                            None,
                                            cx,
                                        ))
                                        .child(divider(ix))
                                        .child(side(
                                            None,
                                            None,
                                            &format!("right-{ix}"),
                                            ix,
                                            &right_rows,
                                            *new,
                                            DiffSide::New,
                                            1.0 - split_ratio,
                                            None,
                                            cx,
                                        ))
                                        .child(paint::divider_canvas(measure_bounds.clone())),
                                )
                                .into_any_element(),
                            Shown::Note { .. } => row
                                .id(ix)
                                .when(gutter_strip, |row| row.pl_0())
                                .gap_2()
                                .child(
                                    gutter(ix.to_string(), false)
                                        .when_some(
                                            new_blame.as_ref().or(old_blame.as_ref()),
                                            |gutter, view| {
                                                gutter.child(GutterColumn::render(
                                                    view,
                                                    None,
                                                    unified_blame_width,
                                                    advance,
                                                    rem_size,
                                                    window,
                                                    cx,
                                                ))
                                            },
                                        )
                                        .child(number(None))
                                        .child(number(None))
                                        .when(folds.is_some(), |gutter| {
                                            gutter.child(div().flex_none().w(fold_width))
                                        }),
                                )
                                .child(div().flex_none().text_color(colors.fg_subtle).child(" "))
                                .child(paint::note(&id, ix.to_string(), colors.fg_muted, cx))
                                .into_any_element(),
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
        .size_full();
        let line_left = divided
            .then(|| {
                let state = split_bounds.read(cx);
                let row = state.row;
                let area = state.area;
                (area.size.width > Pixels::ZERO && row.size.width > divider_width).then(|| {
                    row.left() - area.left() + (row.size.width - divider_width) * split_ratio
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
            .text_size(theme.text_size(TextSize::Sm))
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
                    .relative()
                    .debug_selector(|| "diff-split-area".to_owned())
                    .flex_1()
                    .min_h_0()
                    .font_family(family)
                    .text_size(font_size)
                    .when_some(font_weight, |view, weight| view.font_weight(weight))
                    .child(
                        selection::surface(
                            (self.id.clone(), "select-left"),
                            left,
                            selection::surface((self.id.clone(), "select-right"), right, list, cx)
                                .size_full(),
                            cx,
                        )
                        .size_full(),
                    )
                    .child(area_canvas)
                    .when_some(line_left, |view, left| {
                        view.child(split::splitter(
                            split::Splitter {
                                id: &self.id,
                                left,
                                split_ratio,
                                label: split_label,
                                hover: colors.hover.opacity(0.5),
                                line: colors.border,
                                hairline,
                                divider_width,
                                focus: draggable.then_some(focus),
                                drag_owner,
                                on_change: self.on_split_ratio_change,
                            },
                            cx,
                        ))
                    }),
            )
    }
}
