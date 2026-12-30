use gpui::{
    AnyElement, App, Axis, ClickEvent, Context, Div, ExternalPaths, FontWeight, InteractiveElement,
    IntoElement, KeyBinding, MouseButton, MouseDownEvent, ParentElement, Render, Role,
    SharedString, StatefulInteractiveElement, Styled, StyledText, Window, actions, div, list,
    prelude::FluentBuilder as _, relative,
};

use super::{MarkdownDocument, edit::Landing, parse::Block};
use crate::{
    forms::{self, Down, SelectDown, SelectUp, Up},
    i18n,
    layout::{ScrollSource, Scrollbar},
    primitives::FocusRing as _,
    theme::{ActiveTheme, Radius, TextSize, Theme},
    {
        MarkdownMode, TargetBlock,
        render::{
            HEAVY, Hooks, LINE, OpenCell, Pointed, Washes, draw_nodes, heading_step, point_lines,
        },
    },
};

actions!(
    markdown_document,
    [Undo, Redo, Indent, Outdent, Paste, LeaveNext, LeavePrev]
);

const CONTEXT: &str = "MarkdownDocument";

/// Preview, where a task box's flip undoes.
const PREVIEW: &str = "MarkdownPreview";

/// How far a faded block recedes.
const FADED: f32 = 0.35;

/// The open block's text box: its closed font and panel.
pub(super) fn open_text(kind: Option<(TargetBlock, bool)>, scale: f32, theme: &Theme) -> Div {
    let colors = &theme.colors;
    let body = theme.text_size(TextSize::Base) * scale;
    let mono = theme.text_size(TextSize::Sm) * scale;
    let text = div()
        .debug_selector(|| "markdown-open-text".to_string())
        .text_size(body)
        .line_height(body * LINE)
        .text_color(colors.fg);
    match kind {
        Some((TargetBlock::Heading(level), true)) => text
            .pt_2()
            .text_size(body * heading_step(level))
            .line_height(relative(1.3))
            .font_weight(HEAVY)
            .when(level == 6, |text| text.text_color(colors.fg_muted)),
        // Code, math and front matter keep their panel.
        Some((kind @ (TargetBlock::Code | TargetBlock::Math | TargetBlock::FrontMatter), true)) => {
            text.p_3()
                .rounded(theme.radius(Radius::Md))
                .bg(colors.sunken)
                .when(kind != TargetBlock::Math, |text| {
                    text.font_family(theme.mono_family.clone()).text_size(mono)
                })
                .when(kind == TargetBlock::FrontMatter, |text| {
                    text.text_color(colors.fg_muted)
                })
        }
        // Written as is: mono and muted.
        Some((_, false)) => text
            .font_family(theme.mono_family.clone())
            .line_height(gpui::phi())
            .text_color(colors.fg_muted),
        _ => text,
    }
}

/// Modes with a reader's block to keep.
fn editing_mode(mode: MarkdownMode) -> bool {
    mode == MarkdownMode::Visual
}

/// Undo and redo; Tab shifts an open block's lines.
pub(crate) fn bind_keys(cx: &mut App) {
    let context = Some(CONTEXT);
    let preview = Some(PREVIEW);
    let block = Some("MarkdownDocument > ElyInput");
    let mut bindings = vec![
        KeyBinding::new(ely_core::secondary!("z"), Undo, context),
        KeyBinding::new(ely_core::secondary!("shift-z"), Redo, context),
        KeyBinding::new(ely_core::secondary!("z"), Undo, preview),
        KeyBinding::new(ely_core::secondary!("shift-z"), Redo, preview),
        KeyBinding::new(ely_core::secondary!("v"), Paste, context),
        KeyBinding::new("tab", Indent, block),
        KeyBinding::new("shift-tab", Outdent, block),
        // Out of the document, not to its next block.
        KeyBinding::new("f6", LeaveNext, context),
        KeyBinding::new("shift-f6", LeavePrev, context),
    ];
    if !cfg!(target_os = "macos") {
        bindings.push(KeyBinding::new("ctrl-y", Redo, context));
        bindings.push(KeyBinding::new("ctrl-y", Redo, preview));
    }
    cx.bind_keys(bindings);
}

impl MarkdownDocument {
    /// Focus to the nearest stop outside the document, either way.
    fn leave(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let start = window.focused(cx);
        loop {
            if forward {
                window.focus_next(cx);
            } else {
                window.focus_prev(cx);
            }
            // Out, or around to the start: nothing lies outside.
            if !self.focus.contains_focused(window, cx) || window.focused(cx) == start {
                return;
            }
        }
    }

    /// List item `ix`, with typewriter room at the ends.
    fn item(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (first, last) = (ix == 0, ix == self.parsed.blocks.len());
        let room = self.room;
        div()
            .when(first, |item| item.pt(room))
            .when(last, |item| item.pb(room))
            .child(self.block_item(ix, window, cx))
            .into_any_element()
    }

    /// A block, or the end.
    fn block_item(&mut self, ix: usize, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let editing = self.mode == MarkdownMode::Visual;
        let drawn = editing && ix < self.parsed.blocks.len();
        let on_point = drawn.then(|| self.on_point(ix, cx));
        let on_task = self.on_task(ix, cx);
        let theme = cx.theme();
        let colors = theme.colors.clone();
        let (radius, body, mono) = (
            theme.radius(Radius::Md),
            theme.text_size(TextSize::Base) * self.look.scale,
            theme.mono_family.clone(),
        );
        // Focus fades all but the reader's block.
        let faded = self.look.focus && editing_mode(self.mode) && ix != self.current_block(cx);
        let open = self.open.as_ref();
        let Some(block) = self.parsed.blocks.get(ix) else {
            return match (open, editing) {
                (Some(open), _) if open.append => self.field(open, None, cx),
                (_, true) => self
                    .pressable(div().id("more").min_h_8(), None, cx)
                    .into_any_element(),
                (_, false) => div().into_any_element(),
            };
        };
        if let Some(open) = open.filter(|open| open.cell.is_none() && !open.append) {
            let range = &open.range;
            if range.start == block.range.start {
                return self.field(open, Some(block), cx);
            }
            // Shown in the field above.
            if range.start < block.range.start && block.range.end <= range.end {
                return div().into_any_element();
            }
        }
        // A cell open in this block, typed in place.
        let cell = open.and_then(|open| {
            let inside = block.range.start <= open.range.start && open.range.end <= block.range.end;
            Some(OpenCell {
                at: open.cell.filter(|_| inside)?,
                field: std::cell::RefCell::new(Some(
                    div()
                        .debug_selector(|| "markdown-open-cell".to_string())
                        .on_mouse_down(MouseButton::Right, Self::point_in_open(cx))
                        .rounded(radius)
                        .bg(colors.sunken)
                        .child(open.input.clone())
                        .into_any_element(),
                )),
            })
        });
        let washes = self.washes_in(&block.range);
        let seen = std::cell::RefCell::new(vec![false; washes.len()]);
        // The open cell's field washes its own.
        if let Some(open) = open.filter(|_| cell.is_some()) {
            let at = block.range.start;
            for (seen, (hit, _)) in seen.borrow_mut().iter_mut().zip(&washes) {
                *seen = open.range.start <= at + hit.start && at + hit.end <= open.range.end;
            }
        }
        let found = Washes {
            source: &self.parsed.text[block.range.start..],
            hits: &washes,
            seen: &seen,
        };
        let shown = match &block.nodes {
            Some(nodes) => div()
                .flex()
                .flex_col()
                .gap_3()
                .text_size(body)
                .line_height(body * LINE)
                .text_color(colors.fg)
                .children(draw_nodes(
                    &("render", ix).into(),
                    nodes,
                    Hooks {
                        base: &self.base,
                        pictures: &self.pictures,
                        on_link: &self.on_link,
                        on_heading: &self.on_heading,
                        on_point: &on_point,
                        on_task: &on_task,
                        cell: cell.as_ref(),
                        found: Some(found),
                    },
                    self.look.scale,
                    cx,
                )),
            None => {
                let raw = &self.parsed.text[block.range.clone()];
                let over = found.raw();
                let washed = !over.is_empty();
                let drawn = StyledText::new(raw.to_string()).with_highlights(over);
                let layout = drawn.layout().clone();
                let shown = div()
                    .text_size(body)
                    .font_family(mono)
                    .text_color(colors.fg_muted)
                    .child(crate::render::washed_mark(drawn.into_any_element(), washed))
                    .into_any_element();
                div().child(point_lines(
                    shown,
                    layout,
                    raw,
                    0,
                    &on_point,
                    (false, false),
                ))
            }
        };
        // A match no drawn text shows washes its whole block.
        let missed = found.missed();
        let block = div()
            .id(("block", ix))
            .debug_selector(move || format!("markdown-block-{ix}"))
            .relative()
            .px_3()
            .py_1()
            .rounded(radius)
            .when(faded, |block| block.opacity(FADED))
            .when_some(missed, |block, wash| block.bg(wash))
            .child(match missed {
                Some(_) => div()
                    .debug_selector(|| "markdown-washed-block".to_string())
                    .child(shown)
                    .into_any_element(),
                None => shown.into_any_element(),
            })
            .children(self.found_bar(ix));
        match editing {
            true => self.pressable(block, Some(ix), cx).into_any_element(),
            false => block.into_any_element(),
        }
    }

    /// The open block in its closed frame, size and weight.
    fn field(
        &self,
        open: &super::Open,
        block: Option<&Block>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let point = Self::point_in_open(cx);
        // A field over several blocks takes no block's look.
        let kind = (block.filter(|block| block.range == open.range))
            .map(|block| (block.kind, block.nodes.is_some()));
        let text = open_text(kind, self.look.scale, cx.theme());
        div()
            .debug_selector(|| "markdown-open".to_string())
            .on_mouse_down(MouseButton::Right, point)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|document, _: &MouseDownEvent, _, cx| document.pressed_open(cx)),
            )
            .relative()
            .px_3()
            .py_1()
            .border_1()
            .border_color(gpui::transparent_black())
            .child(text.child(open.input.clone()))
            .children(block.and_then(|_| self.found_bar(self.block_at(open.range.start))))
            .into_any_element()
    }

    /// A right press in the open field points there.
    fn point_in_open(
        cx: &mut Context<Self>,
    ) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
        cx.listener(|document, event: &MouseDownEvent, window, cx| {
            window.prevent_default();
            cx.stop_propagation();
            document.point_open(Some(event.position), cx);
        })
    }

    /// `element` opens block `ix`; a right press points.
    fn pressable(
        &self,
        element: gpui::Stateful<gpui::Div>,
        ix: Option<usize>,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let hover = cx.theme().colors.hover.opacity(0.5);
        let name: SharedString = match ix.and_then(|ix| self.parsed.blocks.get(ix)) {
            Some(block) => self.parsed.text[block.range.clone()]
                .trim()
                .to_string()
                .into(),
            None => i18n::text(cx, "documents.append", &[]),
        };
        element
            .role(Role::Button)
            .aria_label(name)
            .tab_index(0)
            .border_1()
            .border_color(gpui::transparent_black())
            .focus_ring(cx)
            .cursor_text()
            .hover(move |element| element.bg(hover))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |document, event: &MouseDownEvent, window, cx| {
                    // Cmd or Ctrl leaves the press to a link.
                    if event.modifiers.secondary(cx) {
                        return;
                    }
                    window.prevent_default();
                    cx.stop_propagation();
                    document.open(ix, Landing::End, true, window, cx);
                    document.pressed_open(cx);
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |document, _: &MouseDownEvent, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                    document.point(ix, None, Pointed::block(), window, cx);
                }),
            )
            .on_click(
                cx.listener(move |document, event: &ClickEvent, window, cx| {
                    if event.is_keyboard() {
                        document.open(ix, Landing::End, true, window, cx);
                    }
                }),
            )
    }
}

impl Render for MarkdownDocument {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.take_orphan(window, cx);
        // A top line asked before its text was read.
        self.place_top(window, cx);
        self.center_waiting(window, cx);
        self.mark_open(cx);
        self.show_waiting(window, cx);
        self.reveal_waiting(window, cx);
        self.point_waiting(window, cx);
        self.open_waiting(window, cx);
        self.aim_waiting(window, cx);
        let colors = cx.theme().colors.clone();
        let root = div()
            .size_full()
            .bg(colors.surface)
            .font_weight(FontWeight::NORMAL)
            .on_drop(cx.listener(|_, dropped: &ExternalPaths, _, cx| {
                crate::info!("markdown document: {} files dropped", dropped.paths().len());
                cx.emit(super::Attachment::Files(dropped.paths().to_vec()));
            }));
        self.center_current(cx);
        // Typewriter: half a view past each end.
        self.make_room();
        self.hold_open(cx);
        let blocks = list(self.list.clone(), cx.processor(Self::item)).size_full();
        // The text column: its measure, font, centered.
        let track = cx.theme().scrollbar_track().to_pixels(window.rem_size());
        let column = |content: gpui::AnyElement, look: &super::DocumentLook| {
            div().size_full().pr(track).flex().justify_center().child(
                div()
                    .h_full()
                    .w_full()
                    .when_some(look.measure, |column, measure| column.max_w(measure))
                    .when_some(look.font.clone(), |column, font| column.font_family(font))
                    .child(content),
            )
        };
        let blocks = column(blocks.into_any_element(), &self.look);
        let source = column(self.editor.clone().into_any_element(), &self.look);
        // One bar at the right edge, whichever view scrolls.
        let scrolled = match self.mode {
            MarkdownMode::Source => {
                let scroll = self.editor.read(cx).scroll_handle();
                ScrollSource::Handle(scroll)
            }
            _ => ScrollSource::List(self.list.clone()),
        };
        let bar = Scrollbar::new(
            ("markdown-scrollbar", cx.entity_id().as_u64()),
            scrolled,
            Axis::Vertical,
        )
        .auto();
        let body = match self.mode {
            MarkdownMode::Source => root
                .capture_action(cx.listener(|document, _: &crate::editor::Paste, _, cx| {
                    if document.paste_picture(cx) {
                        cx.stop_propagation();
                    }
                }))
                .capture_action(cx.listener(|document, _: &crate::editor::Newline, _, cx| {
                    if document.source_newline(cx) {
                        cx.stop_propagation();
                    }
                }))
                .child(source)
                .into_any_element(),
            MarkdownMode::Split => root
                .flex()
                .child(div().flex_1().min_w_0().h_full().child(self.editor.clone()))
                .child(div().flex_1().min_w_0().h_full().child(blocks))
                .into_any_element(),
            MarkdownMode::Preview => root
                .id(("markdown-document", cx.entity_id().as_u64()))
                .role(Role::Document)
                .aria_label(i18n::text(cx, "documents.document", &[]))
                .key_context(PREVIEW)
                .track_focus(&self.focus)
                .on_action(cx.listener(|document, _: &Undo, window, cx| {
                    document.preview_history(false, window, cx);
                }))
                .on_action(cx.listener(|document, _: &Redo, window, cx| {
                    document.preview_history(true, window, cx);
                }))
                .px_2()
                .py_3()
                .child(blocks)
                .into_any_element(),
            MarkdownMode::Visual => root
                .id(("markdown-document", cx.entity_id().as_u64()))
                .role(Role::Document)
                .aria_label(i18n::text(cx, "documents.document", &[]))
                .key_context(CONTEXT)
                .track_focus(&self.focus)
                .on_action(cx.listener(|document, _: &Undo, window, cx| {
                    document.history(false, window, cx);
                }))
                .on_action(cx.listener(|document, _: &LeaveNext, window, cx| {
                    document.leave(true, window, cx)
                }))
                .on_action(cx.listener(|document, _: &LeavePrev, window, cx| {
                    document.leave(false, window, cx)
                }))
                .on_action(cx.listener(|document, _: &Redo, window, cx| {
                    document.history(true, window, cx);
                }))
                // One history: a block's own never runs.
                .capture_action(cx.listener(|document, _: &forms::Undo, window, cx| {
                    cx.stop_propagation();
                    document.history(false, window, cx);
                }))
                .capture_action(cx.listener(|document, _: &forms::Redo, window, cx| {
                    cx.stop_propagation();
                    document.history(true, window, cx);
                }))
                .capture_action(cx.listener(|document, _: &forms::Paste, _, cx| {
                    if document.paste_picture(cx) {
                        cx.stop_propagation();
                    }
                }))
                .on_action(cx.listener(|document, _: &Paste, _, cx| {
                    if document.paste_picture(cx) {
                        return;
                    }
                    match cx.read_from_clipboard().and_then(|item| item.text()) {
                        Some(text) => _ = document.insert(&text, cx),
                        None => crate::info!("markdown document: nothing to paste"),
                    }
                }))
                .capture_action(cx.listener(|document, _: &forms::Backspace, window, cx| {
                    if document.join_back(window, cx) {
                        cx.stop_propagation();
                    }
                }))
                .capture_action(cx.listener(|document, _: &forms::Enter, _, cx| {
                    if document.block_newline(cx) {
                        cx.stop_propagation();
                    }
                }))
                .on_action(cx.listener(|document, _: &Indent, window, cx| {
                    document.block_shift(true, window, cx);
                }))
                .on_action(cx.listener(|document, _: &Outdent, window, cx| {
                    document.block_shift(false, window, cx);
                }))
                .capture_action(cx.listener(|document, _: &Up, window, cx| {
                    if document.step(false, window, cx) {
                        cx.stop_propagation();
                    }
                }))
                .capture_action(cx.listener(|document, _: &Down, window, cx| {
                    if document.step(true, window, cx) {
                        cx.stop_propagation();
                    }
                }))
                .capture_action(cx.listener(|document, _: &SelectUp, window, cx| {
                    if document.extend(false, window, cx) {
                        cx.stop_propagation();
                    }
                }))
                .capture_action(cx.listener(|document, _: &SelectDown, window, cx| {
                    if document.extend(true, window, cx) {
                        cx.stop_propagation();
                    }
                }))
                .on_key_down(
                    cx.listener(|document, event: &gpui::KeyDownEvent, window, cx| {
                        if event.keystroke.key == "escape" && document.open.is_some() {
                            cx.stop_propagation();
                            document.commit(cx);
                            window.focus(&document.focus, cx);
                        }
                    }),
                )
                .px_2()
                .py_3()
                .child(blocks)
                .child(self.drag_listener(cx))
                .into_any_element(),
        };
        div()
            .relative()
            .size_full()
            .on_scroll(cx.listener(Self::wheel_aside))
            .child(body)
            .child(bar)
    }
}
