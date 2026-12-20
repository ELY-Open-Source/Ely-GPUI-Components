use std::rc::Rc;

use ely_editor::GutterColumn;
use gpui::{
    AnyElement, App, ElementId, Entity, Hsla, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Pixels, Role, SharedString, StatefulInteractiveElement, Styled, Window, canvas,
    div, prelude::*, relative,
};

use super::{DiffHighlighter, DiffSide, FindSpan, OnCodeFold, OnLine, fold::FoldControls};
use crate::{
    blame::BlameView,
    diff::{DiffLine, LineKind},
    forms::Syntax,
    i18n,
    primitives::FocusRing,
    rows::{Place, code, spoken},
    split::{self, SplitBounds},
    theme::{ActiveTheme, Palette},
    typography::{Ellipsis, selection},
};

/// The width a blame cell's shell adds around its content and divider.
pub(super) fn blame_reserved(advance: Pixels, hairline: Pixels) -> Pixels {
    advance * 2.0 + hairline
}

/// The width a padded blame shell adds to its measured content, including its divider.
pub(super) fn blame_total(width: Pixels, advance: Pixels, hairline: Pixels) -> Pixels {
    if width > Pixels::ZERO {
        width + blame_reserved(advance, hairline)
    } else {
        Pixels::ZERO
    }
}

/// The content width a padded blame shell leaves between its insets and divider.
pub(super) fn blame_content(total: Pixels, advance: Pixels, hairline: Pixels) -> Pixels {
    let reserved = blame_reserved(advance, hairline);
    if total > reserved {
        total - reserved
    } else {
        Pixels::ZERO
    }
}

/// One blame cell to draw beside a row and the measured total width it takes.
pub(super) struct BlameCell<'a> {
    pub(super) view: &'a BlameView,
    pub(super) line: Option<usize>,
    pub(super) at: &'a str,
    pub(super) width: Pixels,
    pub(super) advance: Pixels,
    pub(super) rem_size: Pixels,
    pub(super) window: &'a Window,
    pub(super) cx: &'a App,
}

/// A blame cell in a padded shell whose right border divides it from the line numbers.
pub(super) fn blame_cell(cell: BlameCell<'_>) -> AnyElement {
    let hairline = cell.cx.theme().hairline();
    let rendered = GutterColumn::render(
        cell.view,
        cell.line,
        blame_content(cell.width, cell.advance, hairline),
        cell.advance,
        cell.rem_size,
        cell.window,
        cell.cx,
    );
    if cell.width <= Pixels::ZERO {
        return rendered;
    }
    let at = cell.at.to_string();
    div()
        .flex_none()
        .w(cell.width)
        .h_full()
        .flex()
        .items_center()
        .pl(cell.advance)
        .pr(cell.advance)
        .border_r(hairline)
        .border_color(cell.cx.theme().colors.border)
        .overflow_hidden()
        .debug_selector(move || format!("diff-blame-divider-{at}"))
        .child(rendered)
        .into_any_element()
}

/// A number/fold content group in the adaptive gutter, padded symmetrically on both edges.
pub(super) fn adaptive_content(padding: Pixels) -> gpui::Div {
    div()
        .flex_none()
        .h_full()
        .flex()
        .items_center()
        .when(padding > Pixels::ZERO, |content| {
            content.pl(padding).pr(padding)
        })
}

/// A fixed-width spacer between unified old and new line numbers.
pub(super) fn spacer(width: Pixels) -> gpui::Div {
    div().flex_none().w(width)
}

/// Wraps a row in the selection wash and click role a host asked for.
pub(super) struct Pick<'a> {
    pub(super) element: gpui::Div,
    pub(super) own: ElementId,
    pub(super) place: Place,
    pub(super) line: &'a DiffLine,
    pub(super) washed: bool,
    pub(super) selected: &'a [Place],
    pub(super) on_line: Option<&'a OnLine>,
    pub(super) id: &'a ElementId,
    pub(super) colors: &'a Palette,
}

pub(super) fn pick_line(pick: Pick<'_>, cx: &App) -> gpui::Stateful<gpui::Div> {
    let selected = pick.selected.contains(&pick.place);
    let element = pick.element.when(selected && pick.washed, |element| {
        element.bg(pick.colors.selection)
    });
    match (pick.on_line, pick.line.kind) {
        (Some(on_line), LineKind::Added | LineKind::Removed) => {
            let on_line = on_line.clone();
            element
                .id((
                    pick.id.clone(),
                    format!("line-{}-{}", pick.place.0, pick.place.1),
                ))
                .role(Role::ListItem)
                .aria_label(spoken(pick.line))
                .aria_selected(selected)
                .tab_index(0)
                .border_1()
                .border_color(gpui::transparent_black())
                .focus_ring(cx)
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                .on_click(move |event, window, cx| {
                    on_line(pick.place, event.modifiers().shift, window, cx)
                })
        }
        _ => element
            .id(pick.own)
            .role(Role::Label)
            .aria_label(spoken(pick.line)),
    }
}

/// A line-number cell in a gutter, named by its row and side.
pub(super) fn number(value: Option<usize>, at: String, width: Pixels, color: Hsla) -> gpui::Div {
    div()
        .flex_none()
        .debug_selector(move || format!("diff-number-{at}"))
        .w(width)
        .text_right()
        .text_color(color)
        .children(value.map(|value| value.to_string()))
}

pub(super) fn gutter(
    at: String,
    nested: bool,
    gutter_strip: bool,
    adaptive: bool,
    hairline: Pixels,
    sunken: Hsla,
) -> gpui::Div {
    let gutter = div().flex_none().self_stretch();
    let reach = if nested { hairline * 2.0 } else { hairline };
    let gutter = if gutter_strip {
        gutter
            .mt(-reach)
            .mb(-reach)
            .when(nested, |gutter| gutter.ml(-hairline))
    } else {
        gutter
    };
    gutter
        .flex()
        .items_center()
        .when(!adaptive, |gutter| gutter.gap_2())
        .when(gutter_strip && !adaptive, |gutter| gutter.pl_2())
        .when(gutter_strip, |gutter| gutter.bg(sunken))
        .debug_selector(move || format!("diff-gutter-{at}"))
}

pub(super) fn note(id: &ElementId, at: String, color: Hsla, cx: &App) -> AnyElement {
    let said = i18n::text(cx, "git.diff.no_newline", &[]);
    div()
        .flex_1()
        .min_w_0()
        .id((id.clone(), format!("note-{at}")))
        .debug_selector(move || format!("diff-note-{at}"))
        .role(Role::Label)
        .aria_label(said.clone())
        .text_color(color)
        .child(Ellipsis::new(said))
        .into_any_element()
}

pub(super) fn pair_background(
    ix: usize,
    split_ratio: f32,
    divider_width: Pixels,
    hairline: Pixels,
    left_wash: Option<Hsla>,
    right_wash: Option<Hsla>,
) -> AnyElement {
    let left_selector = format!("diff-wash-left-{ix}");
    let right_selector = format!("diff-wash-right-{ix}");
    div()
        .absolute()
        .inset_0()
        .top(-hairline)
        .bottom(-hairline)
        .flex()
        .child(
            div()
                .debug_selector(move || left_selector)
                .flex_grow(split_ratio)
                .flex_shrink_1()
                .flex_basis(relative(0.))
                .when_some(left_wash, |side, wash| side.bg(wash)),
        )
        .child(div().flex_none().w(divider_width))
        .child(
            div()
                .debug_selector(move || right_selector)
                .flex_grow(1.0 - split_ratio)
                .flex_shrink_1()
                .flex_basis(relative(0.))
                .when_some(right_wash, |side, wash| side.bg(wash)),
        )
        .into_any_element()
}

pub(super) fn divider_canvas(split_bounds: Entity<SplitBounds>) -> AnyElement {
    canvas(
        move |bounds, window, cx| {
            if split::moves_divider(split_bounds.read(cx).row, bounds) {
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
}
/// Everything one split pane's row draws with.
pub(super) struct Side<'a> {
    pub(super) id: &'a ElementId,
    pub(super) window: &'a Window,
    pub(super) colors: &'a Palette,
    pub(super) hairline: Pixels,
    pub(super) gutter_strip: bool,
    pub(super) adaptive: bool,
    pub(super) content_padding: Pixels,
    pub(super) fold_slot: bool,
    pub(super) number_width: Pixels,
    pub(super) fold_width: Pixels,
    pub(super) advance: Pixels,
    pub(super) rem_size: Pixels,
    pub(super) offsets: [Pixels; 3],
    pub(super) split: bool,
    pub(super) track: Pixels,
    pub(super) left_track: Pixels,
    pub(super) syntax: Option<&'static Syntax>,
    pub(super) highlighter: Option<&'a DiffHighlighter>,
    pub(super) find: &'a Rc<Vec<FindSpan>>,
    pub(super) old_blame: &'a Option<BlameView>,
    pub(super) new_blame: &'a Option<BlameView>,
    pub(super) old_blame_width: Pixels,
    pub(super) new_blame_width: Pixels,
    pub(super) selected: &'a [Place],
    pub(super) on_line: Option<&'a OnLine>,
    pub(super) on_code_fold: Option<&'a OnCodeFold>,
    pub(super) fold_label: &'a SharedString,
    pub(super) leading: f32,
}

/// One split side's row: its line, shown number, element id, row index, selection, note, pane, flex share and fold.
pub(super) struct SideRow<'a> {
    pub(super) line: Option<&'a (Place, DiffLine)>,
    pub(super) shown: Option<usize>,
    pub(super) at: &'a str,
    pub(super) ix: usize,
    pub(super) selection: &'a Entity<selection::TextSelection>,
    pub(super) noted: bool,
    pub(super) pane: DiffSide,
    pub(super) grow: f32,
    pub(super) fold: Option<(DiffSide, usize, bool)>,
}

impl Side<'_> {
    pub(super) fn render(&self, row: SideRow<'_>, cx: &App) -> AnyElement {
        let SideRow {
            line,
            shown,
            at,
            ix,
            selection,
            noted,
            pane,
            grow,
            fold,
        } = row;
        let fold_view = FoldControls {
            id: self.id,
            handler: self.on_code_fold.cloned(),
            label: self.fold_label,
            width: self.fold_width,
            colors: self.colors,
            leading: self.leading,
        };
        let own = ElementId::from(SharedString::from(at.to_string()));
        let nested =
            self.on_line.is_some() && line.is_some_and(|(_, line)| line.kind != LineKind::Same);
        let marker = fold
            .filter(|(_, _, folded)| *folded)
            .map(|(side, line, _)| fold_view.marker(side, line, cx));
        let offset_x = self.offsets[match pane {
            DiffSide::Old => 1,
            DiffSide::New => 2,
        }];
        let code_at = at.to_string();
        let pane_pad = if self.split && pane == DiffSide::Old {
            self.left_track
        } else if self.track > Pixels::ZERO {
            self.track
        } else {
            Pixels::ZERO
        };
        let (blame, width, own_line) = match pane {
            DiffSide::Old => (
                self.old_blame,
                self.old_blame_width,
                line.and_then(|l| l.1.old),
            ),
            DiffSide::New => (
                self.new_blame,
                self.new_blame_width,
                line.and_then(|l| l.1.new),
            ),
        };
        let blame = blame
            .as_ref()
            .map(|view| (view, own_line.map(|line| line - 1)));
        let blame = blame.map(|(view, line)| {
            blame_cell(BlameCell {
                view,
                line,
                at,
                width,
                advance: self.advance,
                rem_size: self.rem_size,
                window: self.window,
                cx,
            })
        });
        let number = |value, at| number(value, at, self.number_width, self.colors.fg_subtle);
        let gutter = gutter(
            at.to_string(),
            nested,
            self.gutter_strip,
            self.adaptive,
            self.hairline,
            self.colors.sunken,
        )
        .children(blame);
        let gutter = if self.adaptive {
            gutter.child(
                adaptive_content(self.content_padding)
                    .child(number(shown, at.to_string()))
                    .when_some(fold, |gutter, (fold_side, line, folded)| {
                        gutter.child(fold_view.control(fold_side, line, folded, cx))
                    })
                    .when(self.fold_slot && fold.is_none(), |gutter| {
                        gutter.child(div().flex_none().w(self.fold_width))
                    }),
            )
        } else {
            gutter
                .child(number(shown, at.to_string()))
                .when_some(fold, |gutter, (fold_side, line, folded)| {
                    gutter.child(fold_view.control(fold_side, line, folded, cx))
                })
                .when(self.fold_slot && fold.is_none(), |gutter| {
                    gutter.child(div().flex_none().w(self.fold_width))
                })
        };
        let element = div()
            .flex_grow(grow)
            .flex_shrink_1()
            .flex_basis(relative(0.))
            .min_w_0()
            .self_stretch()
            .flex()
            .items_center()
            .when(!self.gutter_strip, |side| side.gap_2())
            .when(!self.gutter_strip, |side| side.overflow_hidden())
            .child(gutter)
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
                    .when(pane_pad > Pixels::ZERO, |text| text.pr(pane_pad))
                    .child(
                        div()
                            .debug_selector(move || format!("diff-code-{code_at}"))
                            .whitespace_nowrap()
                            .relative()
                            .left(offset_x)
                            .child(selection::fragment(
                                at.to_string(),
                                selection.clone(),
                                ix,
                                code(
                                    line,
                                    self.colors,
                                    self.syntax,
                                    self.highlighter,
                                    selection::range(selection, ix, cx),
                                    (self.find, Some(pane)),
                                    cx,
                                ),
                            )),
                    )
                    .children(marker)
            }))
            .children(noted.then(|| note(self.id, at.to_string(), self.colors.fg_muted, cx)));
        match line {
            Some((place, line)) => pick_line(
                Pick {
                    element,
                    own,
                    place: *place,
                    line,
                    washed: false,
                    selected: self.selected,
                    on_line: self.on_line,
                    id: self.id,
                    colors: self.colors,
                },
                cx,
            )
            .into_any_element(),
            None => element.id(own).into_any_element(),
        }
    }
}
