use std::rc::Rc;

use gpui::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::*, uniform_list,
};

use super::graph::GraphRow;
use crate::{
    CommitGraph,
    data_display::{Avatar, Tag, Tone},
    primitives::FocusRing,
    theme::{ActiveTheme, AvatarSize, ControlSize, Radius, TextSize},
    typography::SelectableText,
};

/// A commit as lists show it; first parent first.
#[derive(Clone, Debug, PartialEq)]
pub struct Commit {
    /// Its id.
    pub id: SharedString,
    /// Its parents' ids, the first parent first.
    pub parents: Vec<SharedString>,
    /// Its subject.
    pub subject: SharedString,
    /// Who made it.
    pub author: SharedString,
    /// When, as it reads.
    pub when: SharedString,
    /// The branches and tags pointing at it.
    pub refs: Vec<SharedString>,
}

type OnPick = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// One commit in a row: author, subject, refs, id, when.
///
/// ```
/// use ely_git::{Commit, CommitItem};
///
/// let commit = Commit {
///     id: "a1b2c3d".into(),
///     parents: vec!["9f8e7d6".into()],
///     subject: "Fix the parser".into(),
///     author: "Ana".into(),
///     when: "3 days ago".into(),
///     refs: vec!["main".into()],
/// };
/// let row = CommitItem::new("row", commit).on_pick(|_id, _, _| {});
/// ```
#[derive(IntoElement)]
pub struct CommitItem {
    id: ElementId,
    commit: Commit,
    selected: bool,
    on_pick: Option<OnPick>,
}

impl CommitItem {
    /// A row under `id` for `commit`.
    pub fn new(id: impl Into<ElementId>, commit: Commit) -> Self {
        Self {
            id: id.into(),
            commit,
            selected: false,
            on_pick: None,
        }
    }

    /// Marks the row as picked.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Runs with the commit's id when the row is pressed.
    pub fn on_pick(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_pick = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for CommitItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors.clone();
        let commit = self.commit;
        let short: String = commit.id.chars().take(7).collect();
        let (pick, picked) = (self.on_pick, commit.id.clone());
        // Refs are tags drawn only; the name carries them.
        let spoken: SharedString = match commit.refs.is_empty() {
            true => commit.subject.clone(),
            false => format!("{} ({})", commit.subject, commit.refs.join(", ")).into(),
        };
        div()
            .id(self.id.clone())
            .role(Role::ListItem)
            .aria_label(spoken)
            .aria_selected(self.selected)
            .tab_index(0)
            .border_1()
            .border_color(gpui::transparent_black())
            .focus_ring(cx)
            .flex_1()
            .min_w_0()
            .h(theme.control_height(ControlSize::Lg))
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .rounded(theme.radius(Radius::Sm))
            .text_size(theme.text_size(TextSize::Sm))
            .when(self.selected, |row| row.bg(colors.active))
            .when(!self.selected, |row| row.hover(|row| row.bg(colors.hover)))
            .when_some(pick, |row, pick| {
                row.cursor_pointer()
                    .on_click(move |_, window, cx| pick(&picked, window, cx))
            })
            .child(
                Avatar::new((self.id.clone(), "author"), commit.author.clone())
                    .size(AvatarSize::Xs),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_24()
                    .debug_selector({
                        let id = commit.id.clone();
                        move || format!("commit-title-{id}")
                    })
                    .text_color(colors.fg)
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(SelectableText::new("commit-subject", commit.subject).ellipsis()),
            )
            .child(
                div()
                    .flex()
                    .gap_1()
                    .flex_shrink(1.0)
                    .min_w_0()
                    .overflow_hidden()
                    .children(commit.refs.iter().enumerate().map(|(ix, name)| {
                        let tone = if name.starts_with('v') {
                            Tone::Warning
                        } else if name.contains('/') {
                            Tone::Neutral
                        } else {
                            Tone::Info
                        };
                        Tag::new((self.id.clone(), format!("ref-{ix}")), name.clone()).tone(tone)
                    })),
            )
            // Narrow, the details give way before the subject.
            .child(
                div()
                    .flex_shrink(1.0)
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .flex()
                    .gap_2()
                    .child(
                        div()
                            .text_color(colors.fg_muted)
                            .child(SelectableText::new("commit-author", commit.author)),
                    )
                    .child(
                        div()
                            .font_family(theme.mono_family.clone())
                            .text_color(colors.fg_subtle)
                            .child(SelectableText::new("commit-hash", short)),
                    )
                    .child(
                        div()
                            .text_color(colors.fg_subtle)
                            .child(SelectableText::new("commit-when", commit.when)),
                    ),
            )
    }
}

type OnEnd = Rc<dyn Fn(&mut App)>;

/// Commits newest first; draws rows in view, fills its box.
///
/// ```
/// use ely_git::{Commit, CommitList, lanes};
/// use std::rc::Rc;
///
/// let commit = Commit {
///     id: "a1b2c3d".into(),
///     parents: Vec::new(),
///     subject: "First commit".into(),
///     author: "Ana".into(),
///     when: "3 days ago".into(),
///     refs: Vec::new(),
/// };
/// let graph = lanes([("a1b2c3d", &[][..])]);
/// let log = CommitList::new("log", Rc::new(vec![commit])).graph(Rc::new(graph));
/// ```
#[derive(IntoElement)]
pub struct CommitList {
    id: ElementId,
    commits: Rc<Vec<Commit>>,
    graph: Option<Rc<Vec<GraphRow>>>,
    selected: Option<SharedString>,
    on_pick: Option<OnPick>,
    on_end: Option<OnEnd>,
}

impl CommitList {
    /// A list under `id` of `commits`, newest first.
    pub fn new(id: impl Into<ElementId>, commits: Rc<Vec<Commit>>) -> Self {
        Self {
            id: id.into(),
            commits,
            graph: None,
            selected: None,
            on_pick: None,
            on_end: None,
        }
    }

    /// The commit shown as picked, by id.
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.selected = Some(id.into());
        self
    }

    /// Runs with the id of the commit pressed.
    pub fn on_pick(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_pick = Some(Rc::new(handler));
        self
    }

    /// Lanes beside the rows, from `lanes`.
    pub fn graph(mut self, rows: Rc<Vec<GraphRow>>) -> Self {
        self.graph = Some(rows);
        self
    }

    /// Called when rows near the end draw.
    pub fn on_end(mut self, handler: impl Fn(&mut App) + 'static) -> Self {
        self.on_end = Some(Rc::new(handler));
        self
    }
}

/// Rows from the end that ask for more.
const NEAR_END: usize = 20;

impl RenderOnce for CommitList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        if let Some(graph) = &self.graph
            && graph.len() != self.commits.len()
        {
            crate::error!(
                "commit list: {} graph rows for {} commits; rows past them draw bare",
                graph.len(),
                self.commits.len()
            );
        }
        let span = self
            .graph
            .iter()
            .flat_map(|rows| rows.iter())
            .map(|row| row.width)
            .max()
            .unwrap_or(0);
        let Self {
            id,
            commits,
            graph,
            selected,
            on_pick,
            on_end,
        } = self;
        let count = commits.len();
        uniform_list((id.clone(), "rows"), count, move |range, _, cx| {
            if let Some(on_end) = on_end.clone().filter(|_| range.end + NEAR_END >= count) {
                cx.defer(move |cx| on_end(cx));
            }
            range
                .map(|ix| {
                    let commit = commits[ix].clone();
                    let picked = selected.as_ref() == Some(&commit.id);
                    let item =
                        CommitItem::new((id.clone(), commit.id.clone()), commit).selected(picked);
                    let item = match &on_pick {
                        Some(pick) => {
                            let pick = pick.clone();
                            item.on_pick(move |id, window, cx| pick(id, window, cx))
                        }
                        None => item,
                    };
                    let lanes = graph.as_ref().and_then(|rows| rows.get(ix)).cloned();
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .children(lanes.map(|row| CommitGraph::new(row, span).capped()))
                        .child(item)
                })
                .collect()
        })
        .size_full()
    }
}

impl ely_core::primitives::Selectable for CommitItem {
    fn selected(self, selected: bool) -> Self {
        CommitItem::selected(self, selected)
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}
