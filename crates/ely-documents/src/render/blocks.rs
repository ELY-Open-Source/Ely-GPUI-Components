use gpui::{
    AnyElement, App, Div, FontWeight, IntoElement, MouseButton, ParentElement, Role, SharedString,
    Styled, StyledText, Toggled, div, prelude::*, svg,
};

use super::{Draw, LINE, point::point_lines};
use crate::{
    primitives::{FocusRing as _, Icon, IconName},
    theme::{ActiveTheme, IconSize, Radius, TextSize},
    tree::{AlertKind, DocumentHeading, Node},
};

impl Draw<'_> {
    /// A list; bullets turn with depth, as browsers draw them.
    pub(super) fn list(
        &self,
        start: &Option<u64>,
        items: &[(Option<bool>, Vec<Node>)],
        cx: &App,
    ) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let text = cx.theme().text_size(self.body.get()) * self.scale;
        let depth = self.lists.get();
        self.lists.set(depth + 1);
        let bullet = match depth {
            0 => "•",
            1 => "◦",
            _ => "▪",
        };
        let list = div()
            .flex()
            .flex_col()
            .gap_1()
            .children(items.iter().enumerate().map(|(ix, (task, body))| {
                let marker: AnyElement = match (task, start) {
                    // As tall as the text, centred on its first line.
                    (Some(done), _) => self.task_box(
                        div().h(text * LINE).flex().items_center().child(
                            svg()
                                .debug_selector(move || format!("markdown-task-{ix}"))
                                .data(
                                    if *done {
                                        IconName::SquareCheck
                                    } else {
                                        IconName::Square
                                    }
                                    .svg(),
                                )
                                .size(text)
                                .flex_none()
                                .text_color(if *done {
                                    colors.focus
                                } else {
                                    colors.fg_subtle
                                }),
                        ),
                        *done,
                        body,
                        cx,
                    ),
                    (None, Some(first)) => div()
                        .text_color(colors.fg_muted)
                        .child(format!("{}.", first + ix as u64))
                        .into_any_element(),
                    (None, None) => div()
                        .debug_selector(move || format!("markdown-bullet-{depth}"))
                        .text_color(colors.fg_muted)
                        .child(bullet)
                        .into_any_element(),
                };
                if let Some(select) = self.select {
                    let mark = match (task, start) {
                        (Some(true), _) => "[x]".to_owned(),
                        (Some(false), _) => "[ ]".to_owned(),
                        (None, Some(first)) => format!("{}.", first + ix as u64),
                        (None, None) => bullet.to_owned(),
                    };
                    select.lead(format!("{}{mark} ", "  ".repeat(depth)));
                }
                let inner = self.nodes(body, cx);
                if let Some(select) = self.select {
                    select.lead(String::new());
                }
                div()
                    .flex()
                    .gap_2()
                    .child(
                        div()
                            .flex_none()
                            .min_w_5()
                            .flex()
                            .justify_end()
                            .child(marker),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .when(*task == Some(true), |body| {
                                body.text_color(colors.fg_subtle)
                            })
                            .children(inner),
                    )
            }))
            .into_any_element();
        self.lists.set(depth);
        list
    }

    /// A task's box; with the owner's hook, a press or Enter flips it.
    fn task_box(&self, mark: Div, done: bool, body: &[Node], cx: &App) -> AnyElement {
        let n = self.tasks.get();
        self.tasks.set(n + 1);
        let Some(flip) = self.hooks.on_task.clone() else {
            return mark.into_any_element();
        };
        let name = task_name(body, done);
        let theme = cx.theme();
        let hover = theme.colors.hover;
        mark.id(self.key("task"))
            .debug_selector(move || format!("markdown-task-box-{n}"))
            .role(Role::CheckBox)
            .aria_toggled(if done { Toggled::True } else { Toggled::False })
            .aria_label(name)
            .tab_index(0)
            .border_1()
            .border_color(gpui::transparent_black())
            .focus_ring(cx)
            .rounded(theme.radius(Radius::Sm))
            .cursor_pointer()
            .hover(move |mark| mark.bg(hover))
            // Kept from the block, which would open as source.
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            })
            .on_click(move |_, window, cx| flip(n, window, cx))
            .into_any_element()
    }

    /// A GitHub alert: a colored rule, icon, title and body.
    pub(super) fn alert(&self, kind: AlertKind, body: &[Node], cx: &App) -> AnyElement {
        let colors = &cx.theme().colors;
        let (tone, icon) = match kind {
            AlertKind::Note => (colors.info, IconName::Info),
            AlertKind::Tip => (colors.success, IconName::Lightbulb),
            // The palette's violet, read at 4.5:1.
            AlertKind::Important => (colors.syntax.keyword, IconName::MessageSquareWarning),
            AlertKind::Warning => (colors.warning, IconName::TriangleAlert),
            AlertKind::Caution => (colors.danger, IconName::OctagonAlert),
        };
        div()
            .flex()
            .flex_col()
            .gap_1()
            .py_1()
            .pl_4()
            .border_l_2()
            .border_color(tone)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(tone)
                    .child(Icon::new(icon).size(IconSize::Sm).color(tone))
                    .child(kind.title()),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .text_color(colors.fg)
                    .children(self.nodes(body, cx)),
            )
            .into_any_element()
    }

    /// `[toc]`: each heading by depth; a press reveals it.
    pub(super) fn toc(&self, headings: &[DocumentHeading], cx: &App) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let top = headings.iter().map(|heading| heading.depth).min();
        div()
            .flex()
            .flex_col()
            .gap_1()
            .children(headings.iter().enumerate().map(|(ix, heading)| {
                let entry = div()
                    .id(self.key("toc"))
                    .debug_selector(move || format!("markdown-toc-{ix}"))
                    .child(heading.title.clone());
                let entry = match heading.depth - top.expect("a heading is listed") {
                    0 => entry,
                    1 => entry.pl_4(),
                    2 => entry.pl_8(),
                    3 => entry.pl_12(),
                    4 => entry.pl_16(),
                    _ => entry.pl_20(),
                };
                let Some(reveal) = self.hooks.on_heading.clone() else {
                    return entry.text_color(colors.fg_muted).into_any_element();
                };
                let (at, pressed) = (heading.at, reveal.clone());
                entry
                    .role(Role::Link)
                    .aria_label(heading.title.clone())
                    .text_color(colors.link)
                    .tab_index(0)
                    .focus_ring(cx)
                    .cursor_pointer()
                    // On press: the layout may move before release.
                    .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                        if event.modifiers.secondary(cx) {
                            window.prevent_default();
                            cx.stop_propagation();
                            pressed(at, window, cx);
                        }
                    })
                    .on_click(move |event, window, cx| {
                        if !event.modifiers().secondary(cx) {
                            reveal(at, window, cx);
                        }
                    })
                    .into_any_element()
            }))
            .into_any_element()
    }

    /// Front matter as written, inside its box.
    pub(super) fn front_matter(&self, text: &str, from: usize, cx: &App) -> AnyElement {
        let theme = cx.theme();
        let found = (self.hooks.found).map_or_else(Vec::new, |found| found.code(text, from));
        let washed = !found.is_empty();
        let drawn = StyledText::new(text.to_string()).with_highlights(found);
        let layout = drawn.layout().clone();
        let block = div()
            .p_3()
            .rounded(theme.radius(Radius::Md))
            .bg(theme.colors.sunken)
            .font_family(theme.mono_family.clone())
            .text_size(theme.text_size(TextSize::Sm) * self.scale)
            .text_color(theme.colors.fg_muted)
            .child(super::washed_mark(drawn.into_any_element(), washed))
            .into_any_element();
        point_lines(
            block,
            layout,
            text,
            from,
            self.hooks.on_point,
            (false, false),
        )
    }
}

/// A task box's name: its item's first text or picture, else its mark.
pub(super) fn task_name(body: &[Node], done: bool) -> SharedString {
    let text = body.iter().find_map(|node| {
        let text = match node {
            Node::Paragraph(inline) | Node::Heading(_, inline) => inline.text.trim(),
            Node::Image { alt, .. } => alt.trim(),
            _ => return None,
        };
        (!text.is_empty()).then(|| text.to_owned())
    });
    text.unwrap_or_else(|| if done { "[x]" } else { "[ ]" }.to_owned())
        .into()
}
