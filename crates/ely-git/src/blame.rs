use std::{cell::RefCell, ops::Range, rc::Rc};

use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce,
    Role, SharedString, StatefulInteractiveElement, Styled, StyledText, Window, div, prelude::*,
    relative, uniform_list,
};
use jiff::Timestamp;

use crate::{
    editor::{GutterColumn, code_colors, stack},
    primitives::FocusRing,
    theme::{ActiveTheme, TextSize},
    typography::{LEADING, selection},
};

mod metrics;
use metrics::{BlameCellMetrics, BlameCells, BlameMetrics, blame_label, valid_offset};

/// Who last changed lines; age 0 newest, 1 oldest.
#[derive(Clone, Debug, PartialEq)]
pub struct Blame {
    /// The commit's id.
    pub commit: SharedString,
    /// Who made it.
    pub author: SharedString,
    /// When, as it reads.
    pub when: SharedString,
    /// The commit's subject.
    pub subject: SharedString,
    /// How old the change is, 0 newest to 1 oldest.
    pub age: f32,
    /// The author's picture; initials when absent.
    pub avatar: Option<SharedString>,
    /// When the commit was made.
    pub timestamp: Option<Timestamp>,
    /// The author's offset from UTC in minutes.
    pub offset_minutes: i32,
}

/// A column in a blame view.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlameColumn {
    /// The author's name and/or avatar.
    Author,
    /// The commit's date.
    Date,
    /// The commit's subject.
    Subject,
}

impl BlameColumn {
    fn index(self) -> usize {
        match self {
            Self::Author => 0,
            Self::Date => 1,
            Self::Subject => 2,
        }
    }
}

/// How the date column reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlameTime {
    /// The commit's date as `YYYY-MM-DD`.
    Absolute,
    /// How long ago the commit was.
    Relative,
}

/// What the author column shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlameAuthor {
    /// The author's name.
    Name,
    /// The author's picture, or initials when there is no picture.
    Avatar,
    /// The avatar and the name.
    AvatarAndName,
}

/// Whether columns line up across lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlameAlignment {
    /// Every column takes its widest entry across referenced blames.
    Columns,
    /// Every row packs its columns at their own widths.
    Natural,
}

/// How a column handles content wider than its room.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlameWidth {
    /// Shows every character, letting the column grow.
    Full,
    /// Caps the column at this many character cells, cutting with an ellipsis.
    Max(usize),
}

/// How a blame view lays out its columns.
///
/// ```
/// use ely_git::{BlameAuthor, BlameColumn, BlameLayout, BlameTime, BlameWidth};
///
/// let layout = BlameLayout::new()
///     .columns([BlameColumn::Subject, BlameColumn::Author])
///     .time(BlameTime::Relative)
///     .author(BlameAuthor::AvatarAndName)
///     .subject_width(BlameWidth::Max(24));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlameLayout {
    /// Columns in drawing order; an empty list hides the blame columns.
    pub columns: Vec<BlameColumn>,
    /// How dates read.
    pub time: BlameTime,
    /// What the author column shows.
    pub author: BlameAuthor,
    /// Whether columns line up across lines.
    pub alignment: BlameAlignment,
    /// How the subject column handles long subjects.
    pub subject_width: BlameWidth,
    /// How the author column handles long names; an avatar keeps its size.
    pub author_width: BlameWidth,
}

impl Default for BlameLayout {
    fn default() -> Self {
        Self {
            columns: vec![BlameColumn::Author, BlameColumn::Date, BlameColumn::Subject],
            time: BlameTime::Relative,
            author: BlameAuthor::AvatarAndName,
            alignment: BlameAlignment::Natural,
            subject_width: BlameWidth::Max(24),
            author_width: BlameWidth::Max(24),
        }
    }
}

impl BlameLayout {
    /// The default layout: author, date and subject in an avatar with name, relative time, natural rows, and names and subjects capped at 24 cells.
    pub fn new() -> Self {
        Self::default()
    }

    /// Columns in drawing order; an empty list hides the blame columns.
    pub fn columns(mut self, columns: impl IntoIterator<Item = BlameColumn>) -> Self {
        self.columns = columns.into_iter().collect();
        self
    }

    /// How dates read.
    pub fn time(mut self, time: BlameTime) -> Self {
        self.time = time;
        self
    }

    /// What the author column shows.
    pub fn author(mut self, author: BlameAuthor) -> Self {
        self.author = author;
        self
    }

    /// Whether columns line up across lines.
    pub fn alignment(mut self, alignment: BlameAlignment) -> Self {
        self.alignment = alignment;
        self
    }

    /// How the subject column handles long subjects.
    pub fn subject_width(mut self, width: BlameWidth) -> Self {
        self.subject_width = width;
        self
    }

    /// How the author column handles long names; an avatar keeps its size.
    pub fn author_width(mut self, width: BlameWidth) -> Self {
        self.author_width = width;
        self
    }
}

/// Consecutive lines from one change, with that change's index.
pub(crate) fn runs(owners: &[Option<usize>]) -> Vec<(Option<usize>, Range<usize>)> {
    let mut out: Vec<(Option<usize>, Range<usize>)> = Vec::new();
    for (line, owner) in owners.iter().enumerate() {
        match out.last_mut() {
            Some((last, lines)) if last == owner => lines.end = line + 1,
            _ => out.push((*owner, line..line + 1)),
        }
    }
    out
}

/// Who last changed a line, quietly after its code.
///
/// ```
/// use ely_git::{Blame, GitBlameAnnotation};
///
/// let note = GitBlameAnnotation::new(Blame {
///     commit: "a1b2c3d".into(),
///     author: "Ana".into(),
///     when: "3 days ago".into(),
///     subject: "Fix the parser".into(),
///     age: 0.2,
///     avatar: None,
///     timestamp: None,
///     offset_minutes: 0,
/// });
/// ```
#[derive(IntoElement)]
pub struct GitBlameAnnotation {
    blame: Blame,
}

impl GitBlameAnnotation {
    /// A note of `blame`.
    pub fn new(blame: Blame) -> Self {
        Self { blame }
    }
}

impl RenderOnce for GitBlameAnnotation {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors.clone();
        div()
            .flex_none()
            .pl_6()
            .whitespace_nowrap()
            .text_color(colors.fg_subtle)
            .child(format!(
                "{}, {} · {}",
                self.blame.author, self.blame.when, self.blame.subject
            ))
    }
}

type OnCommit = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

struct CachedMetrics {
    advance: Pixels,
    rem_size: Pixels,
    font_family: SharedString,
    metrics: BlameMetrics,
}

/// Code beside each run's last author; a press picks it.
///
/// Drawn on its own, the blame columns take at most half the view, whatever the layout's widths, and names and subjects cut with an ellipsis.
///
/// ```
/// use ely_git::{Blame, BlameView};
///
/// let blame = Blame {
///     commit: "a1b2c3d".into(),
///     author: "Ana".into(),
///     when: "3 days ago".into(),
///     subject: "Fix the parser".into(),
///     age: 0.2,
///     avatar: None,
///     timestamp: None,
///     offset_minutes: 0,
/// };
/// let view = BlameView::new("blame", "let a = 1;\nlet b = 2;", [0, 0], [blame])
///     .current(1)
///     .on_commit(|_commit, _, _| {});
/// ```
#[derive(Clone, IntoElement)]
pub struct BlameView {
    id: ElementId,
    code: SharedString,
    owners: Rc<Vec<Option<usize>>>,
    blames: Rc<Vec<Blame>>,
    layout: BlameLayout,
    font_family: Option<SharedString>,
    current: Option<usize>,
    on_commit: Option<OnCommit>,
    cached: Rc<RefCell<Option<CachedMetrics>>>,
}

impl BlameView {
    /// `owners`: each line's entry in `blames`.
    pub fn new(
        id: impl Into<ElementId>,
        code: impl Into<SharedString>,
        owners: impl IntoIterator<Item = usize>,
        blames: impl IntoIterator<Item = Blame>,
    ) -> Self {
        let owners = owners.into_iter().map(Some).collect();
        Self::build(id, code, owners, blames)
    }

    /// `owners`: each line's entry in `blames`, or none for a line with no attribution.
    ///
    /// ```
    /// use ely_git::{Blame, BlameView};
    ///
    /// let blame = Blame {
    ///     commit: "a1b2c3d".into(),
    ///     author: "Ana".into(),
    ///     when: "3 days ago".into(),
    ///     subject: "Fix the parser".into(),
    ///     age: 0.2,
    ///     avatar: None,
    ///     timestamp: None,
    ///     offset_minutes: 0,
    /// };
    /// let view = BlameView::sparse("blame", "let a = 1;\nlet b = 2;", [Some(0), None], [blame]);
    /// ```
    pub fn sparse(
        id: impl Into<ElementId>,
        code: impl Into<SharedString>,
        owners: impl IntoIterator<Item = Option<usize>>,
        blames: impl IntoIterator<Item = Blame>,
    ) -> Self {
        Self::build(id, code, owners.into_iter().collect(), blames)
    }

    fn build(
        id: impl Into<ElementId>,
        code: impl Into<SharedString>,
        owners: Vec<Option<usize>>,
        blames: impl IntoIterator<Item = Blame>,
    ) -> Self {
        let code: SharedString = code.into();
        let blames: Vec<Blame> = blames.into_iter().collect();
        for (index, blame) in blames.iter().enumerate() {
            if !valid_offset(blame.offset_minutes) {
                crate::error!(
                    "blame view: blame {} offset is outside the UTC range; drawn as UTC",
                    index
                );
            }
        }
        let lines = code.lines().count();
        if owners.len() != lines || owners.iter().flatten().any(|owner| *owner >= blames.len()) {
            crate::error!(
                "blame view: {} owners for {} lines and {} blames; lines without one draw bare",
                owners.len(),
                lines,
                blames.len()
            );
        }
        let owners: Vec<Option<usize>> = (0..lines)
            .map(|line| {
                owners
                    .get(line)
                    .copied()
                    .flatten()
                    .filter(|owner| *owner < blames.len())
            })
            .collect();
        Self {
            id: id.into(),
            code,
            owners: Rc::new(owners),
            blames: Rc::new(blames),
            layout: BlameLayout::default(),
            font_family: None,
            current: None,
            on_commit: None,
            cached: Rc::new(RefCell::new(None)),
        }
    }

    /// How the blame columns lay out.
    pub fn layout(mut self, layout: BlameLayout) -> Self {
        self.layout = layout;
        self.cached.borrow_mut().take();
        self
    }

    /// The font for this blame view's columns, without changing the theme.
    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font_family = Some(family.into());
        self.cached.borrow_mut().take();
        self
    }

    /// The line with the cursor, from zero.
    pub fn current(mut self, line: usize) -> Self {
        self.current = Some(line);
        self
    }

    /// Runs with the commit of the run pressed.
    pub fn on_commit(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_commit = Some(Rc::new(handler));
        self
    }

    fn family(&self, cx: &App) -> SharedString {
        self.font_family
            .clone()
            .unwrap_or_else(|| cx.theme().font_family.clone())
    }

    fn metrics_for(
        &self,
        advance: Pixels,
        rem_size: Pixels,
        family: &SharedString,
        window: &Window,
        cx: &App,
    ) -> BlameMetrics {
        if let Some(cached) = self.cached.borrow().as_ref()
            && cached.advance == advance
            && cached.rem_size == rem_size
            && cached.font_family.as_ref() == family.as_ref()
        {
            return cached.metrics;
        }
        self.measure(advance, rem_size, family, window, cx)
    }

    fn measure(
        &self,
        advance: Pixels,
        rem_size: Pixels,
        family: &SharedString,
        window: &Window,
        cx: &App,
    ) -> BlameMetrics {
        let cell = BlameCellMetrics::new(advance, rem_size, family, cx);
        let metrics = BlameMetrics::measure(
            &self.layout,
            self.owners.as_slice(),
            self.blames.as_slice(),
            &cell,
            window,
            cx,
        );
        *self.cached.borrow_mut() = Some(CachedMetrics {
            advance,
            rem_size,
            font_family: family.clone(),
            metrics,
        });
        metrics
    }

    fn refresh_time(&self, window: &mut Window, cx: &mut App) {
        if self.layout.time == BlameTime::Relative
            && self.layout.columns.contains(&BlameColumn::Date)
            && self.owners.iter().flatten().any(|owner| {
                self.blames
                    .get(*owner)
                    .is_some_and(|blame| blame.timestamp.is_some())
            })
        {
            crate::typography::fresh((self.id.clone(), "time"), window, cx);
        }
    }
}

impl GutterColumn for BlameView {
    fn width(&self, advance: Pixels, rem_size: Pixels, window: &Window, cx: &App) -> Pixels {
        let family = self.family(cx);
        let metrics = self.measure(advance, rem_size, &family, window, cx);
        if metrics.total <= Pixels::ZERO {
            return Pixels::ZERO;
        }
        let border = match self.on_commit.is_some() {
            true => cx.theme().hairline() * 2.0,
            false => Pixels::ZERO,
        };
        metrics.total + border
    }

    fn render(
        &self,
        line: Option<usize>,
        width: Pixels,
        advance: Pixels,
        rem_size: Pixels,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let theme = cx.theme();
        let font_family = self.family(cx);
        let text_size = theme.text_size(TextSize::Xs);
        let colors = theme.colors.clone();
        let cell = BlameCellMetrics::new(advance, rem_size, &font_family, cx);
        let metrics = self.metrics_for(advance, rem_size, &font_family, window, cx);
        let action = self.on_commit.is_some();
        let base = div()
            .flex_none()
            .w(width)
            .h_full()
            .flex()
            .items_center()
            .overflow_hidden()
            .whitespace_nowrap()
            .font_family(font_family.clone())
            .text_size(text_size)
            .line_height(relative(LEADING))
            .when(action, |base| {
                base.border_1().border_color(gpui::transparent_black())
            });
        let Some(line) = line else {
            return base.into_any_element();
        };
        let base = base.debug_selector(move || format!("blame-view-{line}"));
        let owner = self.owners.get(line).copied().flatten();
        let head = line == 0 || self.owners.get(line - 1).copied().flatten() != owner;
        let blame = owner.and_then(|owner| self.blames.get(owner));
        let cells = match (head, blame) {
            (true, Some(blame)) => {
                BlameCells::new(&self.id, line, &self.layout, &metrics, &cell, window, cx)
                    .render(blame)
            }
            _ => Vec::new(),
        };
        let pressed = match (head, blame, &self.on_commit) {
            (true, Some(blame), Some(pick)) if !self.layout.columns.is_empty() => Some((
                pick.clone(),
                blame.commit.clone(),
                blame_label(blame, self.layout.time, &cell, cx),
            )),
            _ => None,
        }
        // A head with nothing to name it by stays plain text.
        .filter(|(_, _, said)| !said.is_empty());
        let root = base.children(cells);
        match pressed {
            Some((pick, commit, said)) => root
                .id((self.id.clone(), format!("gutter-{line}")))
                .role(Role::Button)
                .aria_label(said)
                .tab_index(0)
                .focus_ring(cx)
                .cursor_pointer()
                .hover(|style| style.bg(colors.hover))
                .on_click(move |_, window, cx| pick(&commit, window, cx))
                .into_any_element(),
            None => root.into_any_element(),
        }
    }

    fn refresh(&self, window: &mut Window, cx: &mut App) {
        self.refresh_time(window, cx);
    }
}

impl RenderOnce for BlameView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.refresh_time(window, cx);
        let rem_size = window.rem_size();
        let blame_font_family = self.family(cx);
        let (mono_family, text_size, text_color, hairline) = {
            let theme = cx.theme();
            (
                theme.mono_family.clone(),
                theme.text_size(TextSize::Xs),
                theme.colors.fg,
                theme.hairline(),
            )
        };
        let text_size_px = text_size.to_pixels(rem_size);
        let advance = text_size_px * 0.62;
        let frame = div()
            .size_full()
            .font_family(mono_family)
            .text_size(text_size)
            .text_color(text_color);
        let Self {
            id,
            code,
            owners,
            blames,
            layout,
            font_family: _,
            current,
            on_commit,
            cached: _,
        } = self;
        let cell = BlameCellMetrics::new(advance, rem_size, &blame_font_family, cx);
        let metrics = BlameMetrics::measure(
            &layout,
            owners.as_slice(),
            blames.as_slice(),
            &cell,
            window,
            cx,
        );
        let gutter_width = metrics.total + gpui::rems(1.0).to_pixels(rem_size) + hairline * 2.0;
        let show_gutter = metrics.total > Pixels::ZERO;
        let lines: Rc<Vec<SharedString>> =
            Rc::new(code.lines().map(|line| line.to_string().into()).collect());
        let digits = lines.len().to_string().len();
        let selected = selection::state(
            (id.clone(), "text"),
            Rc::new(lines.iter().cloned().map(Some).collect()),
            false,
            window,
            cx,
        );
        let scroll = window
            .use_keyed_state((id.clone(), "scroll"), cx, |_, _| {
                gpui::UniformListScrollHandle::new()
            })
            .read(cx)
            .clone();
        selection::scroll(&selected, scroll.clone(), cx);
        let picked = selected.clone();
        // Each line's owner, and whether it starts a run.
        let heads: Rc<Vec<(Option<usize>, bool)>> = Rc::new(
            runs(&owners)
                .into_iter()
                .flat_map(|(owner, span)| span.clone().map(move |line| (owner, line == span.start)))
                .collect(),
        );
        let selection_id = (id.clone(), "selection");
        let list = uniform_list(
            (id.clone(), "lines"),
            lines.len(),
            move |range, window, cx| {
                let window: &Window = window;
                let colors = cx.theme().colors.clone();
                let font_family = blame_font_family.clone();
                let text_size = cx.theme().text_size(TextSize::Xs);
                range
                    .map(|line| {
                        let (owner, head) = heads[line];
                        let blame = owner.map(|owner| blames[owner].clone());
                        let fade = blame
                            .as_ref()
                            .map(|blame| 1.0 - blame.age.clamp(0.0, 1.0) * 0.8);
                        let gutter = div()
                            .id((id.clone(), format!("gutter-{line}")))
                            .debug_selector(move || format!("blame-view-{line}"))
                            .flex_none()
                            .w(gutter_width)
                            .max_w(relative(0.5))
                            .overflow_hidden()
                            .h_full()
                            .flex()
                            .items_center()
                            .px_2()
                            .border_l_2()
                            .border_color(
                                fade.map_or(colors.border, |fade| colors.accent.opacity(fade)),
                            )
                            .font_family(font_family.clone())
                            .text_size(text_size)
                            .line_height(relative(LEADING));
                        let gutter = match blame.clone().filter(|_| head) {
                            Some(blame) => {
                                let said = blame_label(&blame, layout.time, &cell, &*cx);
                                let pick = on_commit.clone().filter(|_| !said.is_empty());
                                let commit = blame.commit.clone();
                                let cells = BlameCells::new(
                                    &id, line, &layout, &metrics, &cell, window, &*cx,
                                )
                                .render(&blame);
                                gutter
                                    .when_some(pick, |gutter, pick| {
                                        gutter
                                            .role(Role::Button)
                                            .aria_label(said)
                                            .tab_index(0)
                                            .border_1()
                                            .border_color(gpui::transparent_black())
                                            .focus_ring(cx)
                                            .cursor_pointer()
                                            .hover(|gutter| gutter.bg(colors.hover))
                                            .on_click(move |_, window, cx| {
                                                pick(&commit, window, cx)
                                            })
                                    })
                                    .children(cells)
                            }
                            None => gutter,
                        };
                        let text = lines[line].clone();
                        let styles = code_colors(&text, cx);
                        div()
                            .id((id.clone(), format!("line-{line}")))
                            .role(Role::Label)
                            .aria_label(SharedString::from(format!("{} {text}", line + 1)))
                            .w_full()
                            .flex()
                            .items_center()
                            .gap_3()
                            .border_t_1()
                            .border_color(if head && line > 0 {
                                colors.border
                            } else {
                                gpui::transparent_black()
                            })
                            .whitespace_nowrap()
                            .line_height(relative(LEADING))
                            .when(current == Some(line), |row| row.bg(colors.hover))
                            .when(show_gutter, move |row| row.child(gutter))
                            .child(
                                div()
                                    .flex_none()
                                    .w(text_size * (digits as f32 * 0.62))
                                    .text_right()
                                    .text_color(colors.fg_subtle)
                                    .child((line + 1).to_string()),
                            )
                            .child(selection::fragment(
                                ("blame-text", line),
                                picked.clone(),
                                line,
                                {
                                    let range = selection::range(&picked, line, cx);
                                    let mut styles = styles;
                                    if !range.is_empty() {
                                        styles.push((
                                            range,
                                            gpui::HighlightStyle {
                                                background_color: Some(colors.selection),
                                                ..Default::default()
                                            },
                                        ));
                                    }
                                    StyledText::new(text).with_highlights(stack(styles))
                                },
                            ))
                            .when_some(blame.filter(|_| current == Some(line)), |row, blame| {
                                row.child(GitBlameAnnotation::new(blame))
                            })
                    })
                    .collect()
            },
        )
        .track_scroll(&scroll)
        .size_full();
        frame.child(selection::surface(selection_id, selected, list, cx).size_full())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_from_one_change_run_together() {
        let owned = [Some(0), Some(0), Some(1), None, None, Some(0)];
        assert_eq!(
            runs(&owned),
            [
                (Some(0), 0..2),
                (Some(1), 2..3),
                (None, 3..5),
                (Some(0), 5..6)
            ]
        );
        assert!(runs(&[]).is_empty());
    }
}
