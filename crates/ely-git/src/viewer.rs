use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement, IntoElement, MouseButton,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::*, relative, transparent_black, uniform_list,
};

use super::{
    badges::DiffStat,
    diff::{DiffLine, LineKind, Stretch, diff, side_numbers},
    rows::{Place, Shown, ShownOptions, code, shown, spoken, washes},
};
use crate::{
    buttons::{Button, ButtonVariant, SegmentedControl},
    forms::{Syntax, syntax_of},
    i18n,
    primitives::FocusRing,
    theme::{ActiveTheme, ControlSize, TextSize},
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

/// Unchanged lines kept around each change.
const CONTEXT: usize = 3;

type OnIndex = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type OnLayout = Rc<dyn Fn(DiffLayout, &mut Window, &mut App)>;
type OnLine = Rc<dyn Fn(Place, bool, &mut Window, &mut App)>;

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
    open: Vec<usize>,
    on_open: Option<OnIndex>,
    on_close: Option<OnIndex>,
    on_layout: Option<OnLayout>,
    headless: bool,
    selected: Rc<Vec<Place>>,
    on_line: Option<OnLine>,
    hunk_action: Option<(SharedString, OnIndex)>,
    no_newline_note: bool,
    fold_controls: bool,
    hunk_headers: bool,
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
            open: Vec::new(),
            on_open: None,
            on_close: None,
            on_layout: None,
            headless: false,
            selected: Rc::default(),
            on_line: None,
            hunk_action: None,
            no_newline_note: true,
            fold_controls: true,
            hunk_headers: true,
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
        let rows = Rc::new(shown(
            &self.stretches,
            ShownOptions {
                layout: self.layout,
                open: &self.open,
                closable: self.on_close.is_some(),
                notes: self.no_newline_note,
                folds: self.fold_controls,
                headers: self.hunk_headers,
            },
        ));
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
        let theme = cx.theme();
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
        let (id, on_open, on_close) =
            (self.id.clone(), self.on_open.clone(), self.on_close.clone());
        let syntax = self.syntax;
        let (button, button_height) = (
            self.hunk_action.is_some(),
            theme.control_height(ControlSize::Sm),
        );
        let (selected, on_line, hunk_action) = (
            self.selected.clone(),
            self.on_line.clone(),
            self.hunk_action.clone(),
        );
        let split = self.layout == DiffLayout::Split;
        let list = uniform_list(
            (self.id.clone(), "rows"),
            rows.len(),
            move |range, _, cx| {
                let colors = cx.theme().colors.clone();
                let number = |value: Option<usize>| {
                    div()
                        .flex_none()
                        .w(cx.theme().text_size(TextSize::Xs) * (digits as f32 * 0.62 + 0.8))
                        .text_right()
                        .text_color(colors.fg_subtle)
                        .children(value.map(|value| value.to_string()))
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
                            cx: &App|
                 -> AnyElement {
                    let (wash, _) = line.map_or(
                        ((!noted).then_some(colors.hover.opacity(0.5)), colors.hover),
                        |(_, line)| washes(line.kind, &colors),
                    );
                    let own = ElementId::from(SharedString::from(at.to_string()));
                    let element = div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .flex()
                        .items_center()
                        .gap_2()
                        .overflow_hidden()
                        .when_some(wash, |side, wash| side.bg(wash))
                        .child(number(shown))
                        .children(line.map(|(_, line)| {
                            div()
                                .debug_selector({
                                    let at = at.to_string();
                                    move || format!("diff-text-{at}")
                                })
                                .whitespace_nowrap()
                                .child(selection::fragment(
                                    at.to_string(),
                                    selection.clone(),
                                    ix,
                                    code(
                                        line,
                                        &colors,
                                        syntax,
                                        selection::range(selection, ix, cx),
                                        cx,
                                    ),
                                ))
                        }))
                        .children(noted.then(|| note(at.to_string())));
                    match line {
                        Some((place, line)) => {
                            pick(element, own, *place, line, cx).into_any_element()
                        }
                        None => element.id(own).into_any_element(),
                    }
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
                            .line_height(relative(LEADING))
                            // Rows share one height; the hunk button sets it.
                            .when(button, |row| row.h(button_height).items_center());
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
                                let row = row.gap_2().when_some(wash, |row, wash| row.bg(wash));
                                pick(row, ElementId::from(ix), *place, line, cx)
                                    .child(number(line.old))
                                    .child(number(line.new))
                                    .child(
                                        div().flex_none().text_color(colors.fg_subtle).child(sign),
                                    )
                                    .child(div().flex_1().min_w_0().overflow_hidden().child(
                                        selection::fragment(
                                            (id.clone(), format!("text-{ix}")),
                                            left_rows.clone(),
                                            ix,
                                            code(
                                                line,
                                                &colors,
                                                syntax,
                                                selection::range(&left_rows, ix, cx),
                                                cx,
                                            ),
                                        ),
                                    ))
                                    .into_any_element()
                            }
                            Shown::Pair(left, right) => {
                                let (old, new) = side_numbers(
                                    left.as_ref().map(|(_, line)| line),
                                    right.as_ref().map(|(_, line)| line),
                                );
                                row.id(ix)
                                    .gap_1()
                                    .child(side(
                                        left.as_ref(),
                                        old,
                                        &format!("left-{ix}"),
                                        ix,
                                        &left_rows,
                                        false,
                                        cx,
                                    ))
                                    .child(side(
                                        right.as_ref(),
                                        new,
                                        &format!("right-{ix}"),
                                        ix,
                                        &right_rows,
                                        false,
                                        cx,
                                    ))
                                    .into_any_element()
                            }
                            Shown::Note { old, new } if split => row
                                .id(ix)
                                .gap_1()
                                .child(side(
                                    None,
                                    None,
                                    &format!("left-{ix}"),
                                    ix,
                                    &left_rows,
                                    *old,
                                    cx,
                                ))
                                .child(side(
                                    None,
                                    None,
                                    &format!("right-{ix}"),
                                    ix,
                                    &right_rows,
                                    *new,
                                    cx,
                                ))
                                .into_any_element(),
                            Shown::Note { .. } => row
                                .id(ix)
                                .gap_2()
                                .child(number(None))
                                .child(number(None))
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
        div()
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
                    .flex_1()
                    .min_h_0()
                    .font_family(theme.mono_family.clone())
                    .text_size(theme.text_size(TextSize::Xs))
                    .child(
                        selection::surface(
                            (self.id.clone(), "select-left"),
                            left,
                            selection::surface((self.id.clone(), "select-right"), right, list, cx)
                                .size_full(),
                            cx,
                        )
                        .size_full(),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn stretches_made_elsewhere_count_their_lines() {
        let stretches = std::rc::Rc::new(super::diff("a\nb\nc\n", "a\nx\ny\nc\n", 1));
        let viewer = super::DiffViewer::from_stretches("counted", "a.txt", stretches);
        assert_eq!(viewer.stat, (2, 1));
    }
}
