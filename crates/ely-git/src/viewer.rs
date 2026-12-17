use std::ops::Range;
use std::rc::Rc;

use ely_editor::fold_marker;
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
    buttons::{Button, ButtonVariant, SegmentedControl},
    code_fold::{CodeFolds, Hidden, visible_rows},
    forms::{Syntax, syntax_of},
    i18n,
    primitives::{Disclosure, FocusRing, tab_stop},
    split::{self, SPLIT_MAX, SPLIT_MIN, SplitBounds, SplitDrag, ratio_at},
    theme::{ActiveTheme, ControlSize, IconSize, TextSize},
    typography::{Ellipsis, LEADING, selection},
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
    find: Rc<Vec<FindSpan>>,
    font_family: Option<SharedString>,
    font_size: Option<f32>,
    font_weight: Option<FontWeight>,
    line_height: Option<f32>,
}

impl DiffViewer {
    /// Views the change in `path` from `old` to `new`.
    pub fn new(
        id: impl Into<ElementId>,
        path: impl Into<SharedString>,
        old: &str,
        new: &str,
    ) -> Self {
        let path: SharedString = path.into();
        Self {
            id: id.into(),
            syntax: syntax_of(&path),
            path,
            stretches: Rc::new(diff(old, new, CONTEXT)),
            stat: super::diff::stat(old, new),
            layout: DiffLayout::Unified,
            split_ratio: 0.5,
            open: Vec::new(),
            on_open: None,
            on_close: None,
            on_layout: None,
            on_split_ratio_change: None,
            headless: false,
            selected: Rc::default(),
            on_line: None,
            hunk_action: None,
            no_newline_note: true,
            fold_controls: true,
            code_folds: false,
            folded_code: Vec::new(),
            on_code_fold: None,
            hunk_headers: true,
            gutter_strip: false,
            find: Rc::default(),
            font_family: None,
            font_size: None,
            font_weight: None,
            line_height: None,
        }
    }

    /// Stretches made elsewhere, such as from Git's own diff.
    pub fn from_stretches(
        id: impl Into<ElementId>,
        path: impl Into<SharedString>,
        stretches: Rc<Vec<Stretch>>,
    ) -> Self {
        let stat = stretches
            .iter()
            .filter_map(|stretch| match stretch {
                Stretch::Hunk { lines, .. } => Some(lines),
                Stretch::Folded(_) => None,
            })
            .flatten()
            .fold((0, 0), |(added, removed), line| match line.kind {
                LineKind::Added => (added + 1, removed),
                LineKind::Removed => (added, removed + 1),
                LineKind::Same => (added, removed),
            });
        Self {
            stretches,
            stat,
            ..Self::new(id, path, "", "")
        }
    }

    /// Changed lines shown as picked.
    pub fn selected(mut self, places: impl IntoIterator<Item = Place>) -> Self {
        self.selected = Rc::new(places.into_iter().collect());
        self
    }

    /// Makes changed lines pressable; true when Shift was held.
    pub fn on_line(
        mut self,
        handler: impl Fn(Place, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_line = Some(Rc::new(handler));
        self
    }

    /// A button on each hunk header, given its place.
    pub fn hunk_action(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.hunk_action = Some((label.into(), Rc::new(handler)));
        self
    }

    /// Leaves header, path, counts and layout to the owner.
    pub fn headless(mut self) -> Self {
        self.headless = true;
        self
    }

    /// How its lines lay out.
    pub fn layout(mut self, layout: DiffLayout) -> Self {
        self.layout = layout;
        self
    }

    /// The font for this viewer's text, without changing the theme.
    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font_family = Some(family.into());
        self
    }

    /// Text size in pixels; otherwise the theme's extra-small text size.
    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = positive(size, "font size");
        self
    }

    /// The base text weight, retaining semantic syntax highlights.
    pub fn font_weight(mut self, weight: FontWeight) -> Self {
        self.font_weight = Some(weight);
        self
    }

    /// Row height as a multiple of the text size; otherwise the theme's leading.
    pub fn line_height(mut self, multiplier: f32) -> Self {
        self.line_height = positive(multiplier, "line height");
        self
    }

    /// Whether to show the "no newline" note after a line without a trailing line end; on by default.
    pub fn no_newline_note(mut self, show: bool) -> Self {
        self.no_newline_note = show;
        self
    }

    /// Whether folded stretches keep their fold rows and controls; off expands every stretch; on by default.
    pub fn fold_controls(mut self, show: bool) -> Self {
        self.fold_controls = show;
        self
    }

    /// Whether hunk headers (`@@ … @@`) and any `hunk_action` button on them draw; on by default.
    pub fn hunk_headers(mut self, show: bool) -> Self {
        self.hunk_headers = show;
        self
    }

    /// Whether indentation code blocks show gutter fold controls and hide folded lines; off by default.
    pub fn code_folds(mut self, show: bool) -> Self {
        self.code_folds = show;
        self
    }

    /// Code block headers shown folded, by side and 1-based line.
    pub fn folded_code(mut self, folds: impl IntoIterator<Item = (DiffSide, usize)>) -> Self {
        self.folded_code = folds.into_iter().collect();
        self
    }

    /// Runs with the side and 1-based header line when a code-block fold control is pressed.
    pub fn on_code_fold(
        mut self,
        handler: impl Fn(DiffSide, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_code_fold = Some(Rc::new(handler));
        self
    }

    /// Whether line-number gutter cells draw on the theme's sunken strip; off by default.
    pub fn gutter_strip(mut self, show: bool) -> Self {
        self.gutter_strip = show;
        self
    }

    /// Search hits to wash on matching drawn lines (folded hits wait until opened; `current` layers over other hits; invalid ranges are logged and skipped).
    pub fn find_spans(mut self, spans: Vec<FindSpan>) -> Self {
        self.find = Rc::new(spans);
        self
    }

    /// Folded stretches shown in full, by their place.
    pub fn open(mut self, stretches: impl IntoIterator<Item = usize>) -> Self {
        self.open = stretches.into_iter().collect();
        self
    }

    /// Runs with the place of a folded stretch pressed open.
    pub fn on_open(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_open = Some(Rc::new(handler));
        self
    }

    /// Runs with the place of an opened stretch pressed closed; its control stays above the lines it shows.
    pub fn on_close(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// Runs with the layout picked.
    pub fn on_layout(
        mut self,
        handler: impl Fn(DiffLayout, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_layout = Some(Rc::new(handler));
        self
    }

    /// The old pane's share of the split width, clamped to 0.2..0.8; non-finite values log and keep 0.5.
    pub fn split_ratio(mut self, ratio: f32) -> Self {
        self.split_ratio = split::ratio(ratio);
        self
    }

    /// Runs with the new old-pane share when the split divider is dragged; clamped to 0.2..0.8.
    pub fn on_split_ratio_change(
        mut self,
        handler: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_split_ratio_change = Some(Rc::new(handler));
        self
    }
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
        let split = self.layout == DiffLayout::Split;
        let first_divider = rows
            .iter()
            .position(|row| matches!(row, Shown::Pair(..) | Shown::Note { .. }));
        let focus = tab_stop(
            (self.id.clone(), "split-focus").into(),
            draggable && split && first_divider.is_some(),
            window,
            cx,
        );
        let key_handler = self.on_split_ratio_change.clone();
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
        let theme_size = theme.text_size(TextSize::Xs).to_pixels(window.rem_size());
        let font_size = self.font_size.map(px).unwrap_or(theme_size);
        let font_weight = self.font_weight;
        let leading = self.line_height.unwrap_or(LEADING);
        let custom_typography = self.font_family.is_some()
            || self.font_size.is_some()
            || self.font_weight.is_some()
            || self.line_height.is_some();
        let number_width = if custom_typography {
            let mut code_font = font(family.clone());
            code_font.weight = font_weight.unwrap_or_default();
            let resolved = window.text_system().resolve_font(&code_font);
            let advance = window
                .text_system()
                .advance(resolved, font_size, '0')
                .map(|size| size.width)
                .unwrap_or_else(|error| {
                    log::error!("diff viewer: no code font advance: {error:#}; gutter guessed");
                    font_size * 0.62
                });
            advance * digits as f32 + font_size * 0.8
        } else {
            theme_size * (digits as f32 * 0.62 + 0.8)
        };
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
            move |range, _, cx| {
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
                let gutter = |at: String| {
                    let gutter = div().flex_none().self_stretch();
                    let gutter = if gutter_strip {
                        gutter.mt(-hairline).mb(-hairline)
                    } else {
                        gutter
                    };
                    gutter
                        .flex()
                        .items_center()
                        .gap_2()
                        .when(gutter_strip, |gutter| gutter.pl_2().bg(colors.sunken))
                        .debug_selector(move || format!("diff-gutter-{at}"))
                };
                // Changed lines toggle when the owner picks lines.
                let pick = |element: gpui::Div,
                            own: ElementId,
                            place: Place,
                            line: &DiffLine,
                            cx: &App|
                 -> gpui::Stateful<gpui::Div> {
                    let picked = selected.contains(&place);
                    let element = element.when(picked, |element| element.bg(colors.selection));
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
                // A line that ended without a line end, said after it.
                let note = |at: String| {
                    let said = i18n::text(cx, "git.diff.no_newline", &[]);
                    div()
                        .flex_1()
                        .min_w_0()
                        .id((id.clone(), format!("note-{at}")))
                        .debug_selector(move || format!("diff-note-{at}"))
                        .role(Role::Label)
                        .aria_label(said.clone())
                        .text_color(colors.fg_muted)
                        .child(Ellipsis::new(said))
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
                    let (wash, _) = line.map_or(
                        ((!noted).then_some(colors.hover.opacity(0.5)), colors.hover),
                        |(_, line)| washes(line.kind, &colors),
                    );
                    let own = ElementId::from(SharedString::from(at.to_string()));
                    let marker = fold
                        .filter(|(_, _, folded)| *folded)
                        .map(|(side, line, _)| folded_marker(side, line, cx));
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
                        .when_some(wash, |side, wash| side.bg(wash))
                        .child(
                            gutter(at.to_string())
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
                        .children(noted.then(|| note(at.to_string())));
                    match line {
                        Some((place, line)) => {
                            pick(element, own, *place, line, cx).into_any_element()
                        }
                        None => element.id(own).into_any_element(),
                    }
                };
                let divider = |ix: usize| -> AnyElement {
                    split::divider_handle(
                        split::DividerSpec {
                            id: &id,
                            ix,
                            split_ratio,
                            label: &split_label,
                            hover: colors.hover.opacity(0.5),
                            divider_width,
                            draggable,
                            focusable: draggable && Some(ix) == first_divider,
                            focus: &focus,
                            drag_owner,
                            key_handler: key_handler.clone(),
                        },
                        cx,
                    )
                };
                let divide = || -> AnyElement {
                    let split_bounds = measure_bounds.clone();
                    canvas(
                        move |bounds, window, cx| {
                            if split_bounds.read(cx).row != bounds {
                                split_bounds.update(cx, |split, cx| {
                                    split.row = bounds;
                                    cx.notify();
                                });
                                window.request_animation_frame();
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .inset_0()
                    .into_any_element()
                };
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
                                let row = row
                                    .when(gutter_strip, |row| row.pl_0())
                                    .gap_2()
                                    .when_some(wash, |row, wash| row.bg(wash));
                                pick(row, ElementId::from(ix), *place, line, cx)
                                    .child(
                                        gutter(ix.to_string())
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
                                let left_fold = if right_fold.is_none() {
                                    left.as_ref()
                                        .and_then(|(_, line)| fold_target(line.old, None))
                                } else {
                                    None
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
                                            .child(divide()),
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
                                        .child(divide()),
                                )
                                .into_any_element(),
                            Shown::Note { .. } => row
                                .id(ix)
                                .when(gutter_strip, |row| row.pl_0())
                                .gap_2()
                                .child(
                                    gutter(ix.to_string())
                                        .child(number(None))
                                        .child(number(None))
                                        .when(folds.is_some(), |gutter| {
                                            gutter.child(div().flex_none().w(fold_width))
                                        }),
                                )
                                .child(div().flex_none().text_color(colors.fg_subtle).child(" "))
                                .child(note(ix.to_string()))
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
        let line_left = split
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
                if !split || event.drag(cx).owner != drag_owner {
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
                        view.child(
                            div()
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .left(left)
                                .w(divider_width)
                                .flex()
                                .justify_center()
                                .child(
                                    div()
                                        .w(hairline)
                                        .h_full()
                                        .bg(colors.border)
                                        .debug_selector(|| "diff-divider-line".to_owned()),
                                ),
                        )
                    }),
            )
    }
}

/// A size or multiplier a host gave, if it is above zero and its square finite; otherwise an error names it.
fn positive(value: f32, what: &'static str) -> Option<f32> {
    // A finite square keeps any size times any leading finite.
    if value > 0.0 && (value * value).is_finite() {
        return Some(value);
    }
    log::error!("diff viewer: {what} {value} is not above zero or is too large; the default stays");
    None
}

#[cfg(test)]
mod tests {
    #[test]
    fn split_ratio_is_clamped_and_non_finite_keeps_the_middle() {
        let viewer =
            |ratio| super::DiffViewer::new("ratio", "a.txt", "a\n", "b\n").split_ratio(ratio);
        assert_eq!(viewer(0.0).split_ratio, 0.2);
        assert_eq!(viewer(0.7).split_ratio, 0.7);
        assert_eq!(viewer(1.0).split_ratio, 0.8);
        assert_eq!(viewer(f32::NAN).split_ratio, 0.5);
        assert_eq!(viewer(f32::INFINITY).split_ratio, 0.5);
    }

    #[test]
    fn stretches_made_elsewhere_count_their_lines() {
        let stretches = std::rc::Rc::new(super::diff("a\nb\nc\n", "a\nx\ny\nc\n", 1));
        let viewer = super::DiffViewer::from_stretches("counted", "a.txt", stretches);
        assert_eq!(viewer.stat, (2, 1));
    }

    #[test]
    fn gutter_strip_is_opt_in() {
        let viewer = super::DiffViewer::new("gutter", "a.txt", "", "");
        assert!(!viewer.gutter_strip);
        assert!(viewer.gutter_strip(true).gutter_strip);
    }
}
