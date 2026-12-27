use std::{ops::Range, path::Path, rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, ElementId, Entity, FontWeight, InteractiveText, IntoElement, MouseButton,
    ParentElement, RenderOnce, Role, SharedString, Styled, StyledText, TextLayout, Window, div,
    prelude::*, relative,
};

use super::{
    Latex,
    contents::anchor,
    diagram::Diagram,
    failed,
    picture::{Picture, Pictures},
    tree::{Inline, Node, Style, parse},
};
use crate::{
    editor::{code_colors, code_colors_with},
    navigation::{Anchor, Sections},
    primitives::FocusRing as _,
    theme::{ActiveTheme, Radius, TextSize},
};

mod blocks;
mod found;
mod math_text;
mod point;
mod select;
mod style;
mod table;

use found::Over;
pub(crate) use found::Washes;
pub(crate) use point::{OnPoint, Place, Pointed, point_lines};
pub use select::{CodeSelect, RightPress};
use select::{Gather, OnMenu, Selection};
use style::highlight;
pub(crate) use table::{CellAt, OpenCell};

/// Line height against the text size.
pub(crate) const LINE: f32 = 1.6;

pub(crate) type OnLink = Rc<dyn Fn(&str, &mut Window, &mut App)>;
/// Reveals the heading whose source starts at a byte.
pub(crate) type OnHeading = Rc<dyn Fn(usize, &mut Window, &mut App)>;
/// Flips the drawing's task box of this ordinal.
pub(crate) type OnTask = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type DrawCode = Rc<dyn Fn(ElementId, Option<SharedString>, SharedString) -> AnyElement>;
/// The same, where the drawn block joins the body's selection.
type DrawCodeSeated =
    Rc<dyn Fn(ElementId, Option<SharedString>, SharedString, &CodeSelect) -> AnyElement>;

/// Markdown drawn as a document; links go to the host.
///
/// ```
/// use ely_documents::MarkdownRenderer;
///
/// let page = MarkdownRenderer::new("page", "# Title\n\nSome **bold** words.").on_link(|_url, _, _| {});
/// ```
#[derive(IntoElement)]
pub struct MarkdownRenderer {
    id: ElementId,
    source: SharedString,
    on_link: Option<OnLink>,
    size: TextSize,
    sections: Option<Entity<Sections>>,
    code: Option<DrawCode>,
    code_seated: Option<DrawCodeSeated>,
    base: Option<Arc<Path>>,
    /// Drawn instead of the source when given.
    blocks: Option<Rc<[Node]>>,
    pictures: Option<Rc<Pictures>>,
    on_menu: Option<OnMenu>,
}

impl MarkdownRenderer {
    /// Markdown under `id`, drawn from `source`.
    pub fn new(id: impl Into<ElementId>, source: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            source: source.into(),
            on_link: None,
            size: TextSize::Base,
            sections: None,
            code: None,
            code_seated: None,
            base: None,
            blocks: None,
            pictures: None,
            on_menu: None,
        }
    }

    /// Blocks made elsewhere, such as a mail's HTML.
    pub fn blocks(id: impl Into<ElementId>, blocks: Rc<[Node]>) -> Self {
        let mut this = Self::new(id, "");
        this.blocks = Some(blocks);
        this
    }

    /// Pictures the owner holds, by address; read first.
    pub fn pictures(mut self, pictures: Rc<Pictures>) -> Self {
        self.pictures = Some(pictures);
        self
    }

    /// The folder relative picture addresses start from.
    pub fn base(mut self, folder: impl Into<Arc<Path>>) -> Self {
        self.base = Some(folder.into());
        self
    }

    /// The body's size; headings keep theirs.
    pub fn text_size(mut self, size: TextSize) -> Self {
        self.size = size;
        self
    }

    /// Marks headings for `sections`; `outline` lists them.
    pub fn sections(mut self, sections: &Entity<Sections>) -> Self {
        self.sections = Some(sections.clone());
        self
    }

    /// Code blocks drawn by the owner: id, language, code.
    pub fn code(
        mut self,
        draw: impl Fn(ElementId, Option<SharedString>, SharedString) -> AnyElement + 'static,
    ) -> Self {
        self.code = Some(Rc::new(draw));
        self
    }

    /// Code blocks drawn by the owner, joining the body's pointer
    /// selection: id, language, code, and the seat handed to the drawn
    /// block, whose `fill` lays the drawn text in as it is built and returns
    /// the selection's wash over it.
    pub fn selectable_code(
        mut self,
        draw: impl Fn(ElementId, Option<SharedString>, SharedString, &CodeSelect) -> AnyElement
        + 'static,
    ) -> Self {
        self.code_seated = Some(Rc::new(draw));
        self
    }

    /// Text the pointer selects; the secondary C copies it, A selects all.
    ///
    /// A right press hands what it found to `on_menu`.
    ///
    /// ```
    /// use ely_documents::MarkdownRenderer;
    ///
    /// let body = MarkdownRenderer::new("mail", "Order *42* ships today.")
    ///     .selectable(|press, _, _| drop(press.selected));
    /// ```
    pub fn selectable(
        mut self,
        on_menu: impl Fn(RightPress, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_menu = Some(Rc::new(on_menu));
        self
    }

    /// Takes link presses instead of the browser.
    pub fn on_link(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_link = Some(Rc::new(handler));
        self
    }
}

/// What an owner hands its drawing: pictures' folder and presses.
pub(crate) struct Hooks<'a> {
    pub base: &'a Option<Arc<Path>>,
    pub pictures: &'a Option<Rc<Pictures>>,
    pub on_link: &'a Option<OnLink>,
    pub on_heading: &'a Option<OnHeading>,
    pub on_point: &'a Option<OnPoint>,
    /// Task boxes a press flips; none leaves them inert.
    pub on_task: &'a Option<OnTask>,
    /// The cell typed in, drawn in its place.
    pub cell: Option<&'a OpenCell>,
    /// A find's matches to wash.
    pub found: Option<Washes<'a>>,
}

/// Headings and strong text share one weight.
pub(crate) const HEAVY: FontWeight = FontWeight::BOLD;

/// Typora's heading steps over the body.
pub(crate) fn heading_step(level: u8) -> f32 {
    match level {
        1 => 2.25,
        2 => 1.75,
        3 => 1.5,
        4 => 1.25,
        _ => 1.0,
    }
}

/// `inline` as text; hidden ranges lose highlight, `over` adds some.
fn drawn_text(
    inline: &Inline,
    (hidden, over): (&[Range<usize>], Over),
    links: Option<ElementId>,
    on_link: &Option<OnLink>,
    cx: &App,
) -> (AnyElement, TextLayout) {
    let theme = cx.theme();
    let colors = &theme.colors;
    let rule = theme.underline_thickness();
    let styles: Vec<_> = (inline.styles.iter())
        .filter(|(range, _)| !hidden.contains(range))
        .map(|(range, style)| (range.clone(), highlight(style, colors, rule)))
        .chain(over)
        .collect();
    let styled = StyledText::new(inline.text.clone()).with_highlights(crate::editor::stack(styles));
    let layout = styled.layout().clone();
    let drawn = match links {
        None => styled.into_any_element(),
        Some(id) => {
            let (ranges, urls): (Vec<_>, Vec<_>) = inline.links.iter().cloned().unzip();
            let on_link = on_link.clone();
            InteractiveText::new(id, styled)
                .on_click(ranges, move |ix, window, cx| {
                    open_link(&on_link, &urls[ix], window, cx)
                })
                .into_any_element()
        }
    };
    (drawn, layout)
}

/// `drawn`, findable in tests once a match washes it.
pub(crate) fn washed_mark(drawn: AnyElement, washed: bool) -> AnyElement {
    match washed {
        true => div()
            .debug_selector(|| "markdown-washed".to_string())
            .child(drawn)
            .into_any_element(),
        false => drawn,
    }
}

/// Draws nodes under one owner's ids and hooks.
struct Draw<'a> {
    id: &'a ElementId,
    hooks: Hooks<'a>,
    next: std::cell::Cell<usize>,
    sections: &'a Option<Entity<Sections>>,
    headings: std::cell::Cell<usize>,
    code: &'a Option<DrawCode>,
    code_seated: &'a Option<DrawCodeSeated>,
    /// The size where drawing stands; headings step up.
    body: std::cell::Cell<TextSize>,
    /// Text size against the theme's.
    scale: f32,
    /// Lists open around the node drawn.
    lists: std::cell::Cell<usize>,
    /// Task boxes drawn so far.
    tasks: std::cell::Cell<usize>,
    /// The selection drawing reads and feeds.
    select: Option<&'a Gather>,
    /// Drawing a table's cells.
    table: std::cell::Cell<bool>,
    /// Tables drawn so far.
    tables: std::cell::Cell<usize>,
}

impl Draw<'_> {
    fn key(&self, what: &str) -> ElementId {
        let at = self.next.get();
        self.next.set(at + 1);
        (self.id.clone(), format!("{what}-{at}")).into()
    }

    fn inline(&self, inline: &Inline, cx: &App) -> AnyElement {
        let links = (!inline.links.is_empty()).then(|| self.key("links"));
        let found = (self.hooks.found).map_or_else(Vec::new, |found| found.inline(inline));
        let washed = !found.is_empty();
        if !inline.styles.iter().any(|(_, style)| *style == Style::Math) {
            let over = (self.select)
                .map_or_else(Vec::new, |select| select.over(&inline.text, cx))
                .into_iter()
                .chain(found)
                .collect();
            let (drawn, layout) = drawn_text(inline, (&[], over), links, self.hooks.on_link, cx);
            let drawn = washed_mark(drawn, washed);
            if let Some(select) = self.select {
                select.push(&inline.text, layout.clone(), &inline.links);
            }
            let at = move |position| {
                let (Ok(under) | Err(under)) = layout.index_for_position(position);
                (point::nearest(&layout, position), under)
            };
            return self.point_text(drawn, at, inline);
        }
        let on_link = self.hooks.on_link.clone();
        let (drawn, at) =
            math_text::MathText::new(self.key("math"), inline.clone(), (links, on_link), found);
        let drawn = washed_mark(drawn.into_any_element(), washed);
        self.point_text(drawn, at, inline)
    }

    fn nodes(&self, nodes: &[Node], cx: &App) -> Vec<AnyElement> {
        nodes.iter().map(|node| self.node(node, cx)).collect()
    }

    fn node(&self, node: &Node, cx: &App) -> AnyElement {
        let table = self.table.get();
        self.table.set(table || matches!(node, Node::Table { .. }));
        let drawn = self.drawn(node, cx);
        self.table.set(table);
        drawn
    }

    fn drawn(&self, node: &Node, cx: &App) -> AnyElement {
        let theme = cx.theme();
        let colors = theme.colors.clone();
        match node {
            Node::Paragraph(inline) => div()
                .text_color(colors.fg)
                .child(self.inline(inline, cx))
                .into_any_element(),
            Node::Heading(level, inline) => {
                // Every level bold.
                let size = theme.text_size(self.body.get()) * heading_step(*level) * self.scale;
                let ordinal = self.headings.get();
                self.headings.set(ordinal + 1);
                let heading = div()
                    .debug_selector(move || format!("markdown-heading-{ordinal}"))
                    .pt_2()
                    .text_size(size)
                    .line_height(relative(1.3))
                    .font_weight(HEAVY)
                    .text_color(if *level == 6 {
                        colors.fg_muted
                    } else {
                        colors.fg
                    })
                    .child(self.inline(inline, cx));
                match self.sections {
                    Some(sections) => Anchor::new(sections, anchor(ordinal))
                        .child(heading)
                        .into_any_element(),
                    None => heading.into_any_element(),
                }
            }
            Node::Quote(inner) => div()
                .flex()
                .flex_col()
                .gap_2()
                .pl_4()
                .border_l_2()
                .border_color(colors.border_strong)
                .text_color(colors.fg_muted)
                .children(self.nodes(inner, cx))
                .into_any_element(),
            Node::Code {
                language,
                text,
                from,
            } => {
                if language.as_deref() == Some("mermaid") {
                    let diagram = Diagram::new(self.key("diagram"), text.clone());
                    return self.point_code(diagram.into_any_element(), None, text, *from);
                }
                if let Some(draw) = self.code_seated {
                    // The block drawn elsewhere fills its seat once its text is built.
                    let seat = self
                        .select
                        .map_or_else(CodeSelect::detached, |select| select.seat(text, cx));
                    return draw(
                        self.key("code"),
                        language.clone().map(Into::into),
                        text.clone().into(),
                        &seat,
                    );
                }
                if let Some(draw) = self.code {
                    return draw(
                        self.key("code"),
                        language.clone().map(Into::into),
                        text.clone().into(),
                    );
                }
                // A named fence reads as its language; prose stays plain.
                let styles = match language.as_deref() {
                    Some(name) => crate::forms::syntax_fenced(name)
                        .map_or_else(Vec::new, |syntax| code_colors_with(text, syntax, cx)),
                    None => code_colors(text, cx),
                };
                let over = self
                    .select
                    .map_or_else(Vec::new, |select| select.over(text, cx));
                let found =
                    (self.hooks.found).map_or_else(Vec::new, |found| found.code(text, *from));
                let washed = !found.is_empty();
                let styles =
                    crate::editor::stack(styles.into_iter().chain(over).chain(found).collect());
                let code = StyledText::new(text.clone()).with_highlights(styles);
                let layout = code.layout().clone();
                if let Some(select) = self.select {
                    select.push(text, layout.clone(), &[]);
                }
                let block = div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .p_3()
                    .rounded(theme.radius(Radius::Md))
                    .bg(colors.sunken)
                    .font_family(theme.mono_family.clone())
                    .text_size(theme.text_size(TextSize::Sm) * self.scale)
                    .text_color(colors.syntax.variable)
                    .children(language.clone().map(|name| {
                        div()
                            .text_size(theme.text_size(TextSize::Xs) * self.scale)
                            .text_color(colors.fg_subtle)
                            .child(name)
                    }))
                    .child(washed_mark(code.into_any_element(), washed))
                    .into_any_element();
                self.point_code(block, Some(layout), text, *from)
            }
            Node::List { start, items } => self.list(start, items, cx),
            Node::Table { aligns, head, rows } => self.table(aligns, head, rows, cx),
            Node::Rule => div()
                .debug_selector(|| "markdown-rule".into())
                .my_2()
                .border_t_2()
                .border_color(colors.border_strong)
                .into_any_element(),
            Node::Math(tex) => div()
                .flex()
                .justify_center()
                .py_2()
                .child(match Latex::parse(self.key("math"), tex) {
                    Ok(math) => math.display().into_any_element(),
                    Err(error) => failed(&error, tex, cx),
                })
                .into_any_element(),
            Node::Image { alt, url, link, at } => {
                let mut picture = div().id(self.key("image")).child(Picture {
                    id: self.key("picture"),
                    alt: alt.clone(),
                    url: url.clone(),
                    base: self.hooks.base.clone(),
                    held: self
                        .hooks
                        .pictures
                        .as_ref()
                        .and_then(|held| held.get(url).cloned()),
                });
                if let Some(select) = self.select {
                    let (state, on_menu) = (select.state.clone(), select.on_menu.clone());
                    let found = (url.clone(), link.clone());
                    picture =
                        picture.on_mouse_down(MouseButton::Right, move |event, window, cx| {
                            cx.stop_propagation();
                            select::picture_press(
                                &state,
                                &on_menu,
                                found.clone(),
                                event.position,
                                window,
                                cx,
                            );
                        });
                }
                let drawn = match link.clone() {
                    None => picture.into_any_element(),
                    Some(address) => {
                        let on_link = self.hooks.on_link.clone();
                        picture
                            .role(Role::Link)
                            .aria_label(alt.clone())
                            .tab_index(0)
                            .focus_ring(cx)
                            .cursor_pointer()
                            .on_click(move |_, window, cx| {
                                open_link(&on_link, &address, window, cx)
                            })
                            .into_any_element()
                    }
                };
                self.point_image(drawn, *at, url, link)
            }
            Node::Footnote { label, body } => {
                let size = theme.text_size(TextSize::Sm) * self.scale;
                let outer = self.body.replace(TextSize::Sm);
                let drawn = self.nodes(body, cx);
                self.body.set(outer);
                div()
                    .flex()
                    .gap_2()
                    .text_size(size)
                    .line_height(size * LINE)
                    .text_color(colors.fg_muted)
                    .child(div().flex_none().child(format!("[{label}]")))
                    .child(div().flex_1().flex().flex_col().children(drawn))
                    .into_any_element()
            }
            Node::Alert { kind, body } => self.alert(*kind, body, cx),
            Node::Toc(headings) => self.toc(headings, cx),
            Node::FrontMatter { text, from } => self.front_matter(text, *from, cx),
        }
    }
}

/// Opens `url` through the owner, else the system.
fn open_link(on_link: &Option<OnLink>, url: &str, window: &mut Window, cx: &mut App) {
    // The address is the document's: never logged.
    crate::info!("markdown: a link opens");
    match on_link {
        Some(on_link) => on_link(url, window, cx),
        None => cx.open_url(url),
    }
}

/// Parsed `nodes` drawn under `id`, with the owner's hooks.
pub(crate) fn draw_nodes(
    id: &ElementId,
    nodes: &[Node],
    hooks: Hooks,
    scale: f32,
    cx: &App,
) -> Vec<AnyElement> {
    let draw = Draw {
        id,
        hooks,
        next: std::cell::Cell::new(0),
        sections: &None,
        headings: std::cell::Cell::new(0),
        code: &None,
        code_seated: &None,
        body: std::cell::Cell::new(TextSize::Base),
        scale,
        lists: std::cell::Cell::new(0),
        tasks: std::cell::Cell::new(0),
        select: None,
        table: std::cell::Cell::new(false),
        tables: std::cell::Cell::new(0),
    };
    draw.nodes(nodes, cx)
}

impl RenderOnce for MarkdownRenderer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let gather = self.on_menu.clone().map(|on_menu| {
            let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| Selection::new(cx));
            Gather::new(state, on_menu, cx)
        });
        let theme = cx.theme();
        let parsed;
        let nodes: &[Node] = match &self.blocks {
            Some(blocks) => blocks,
            None => {
                parsed = parse(&self.source);
                &parsed
            }
        };
        let draw = Draw {
            id: &self.id,
            hooks: Hooks {
                base: &self.base,
                pictures: &self.pictures,
                on_link: &self.on_link,
                on_heading: &None,
                on_point: &None,
                on_task: &None,
                cell: None,
                found: None,
            },
            next: std::cell::Cell::new(0),
            sections: &self.sections,
            headings: std::cell::Cell::new(0),
            code: &self.code,
            code_seated: &self.code_seated,
            body: std::cell::Cell::new(self.size),
            scale: 1.0,
            lists: std::cell::Cell::new(0),
            tasks: std::cell::Cell::new(0),
            select: gather.as_ref(),
            table: std::cell::Cell::new(false),
            tables: std::cell::Cell::new(0),
        };
        let body = div()
            .flex()
            .flex_col()
            .gap_3()
            .text_size(theme.text_size(self.size))
            .line_height(theme.text_size(self.size) * LINE)
            .children(draw.nodes(nodes, cx));
        match (gather, self.on_menu) {
            (Some(gather), Some(on_menu)) => {
                let state = gather.finish(cx);
                select::selectable(body, state, on_menu, cx)
            }
            _ => body,
        }
    }
}

#[cfg(test)]
mod tests;
