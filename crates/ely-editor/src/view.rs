use std::{collections::HashMap, mem, ops::Range};

use unicode_width::UnicodeWidthStr;

use gpui::{
    AnyElement, App, Bounds, Context, ElementInputHandler, FontWeight, InteractiveElement,
    IntoElement, ListHorizontalSizingBehavior, MouseButton, MouseDownEvent, MouseMoveEvent,
    ParentElement, Pixels, Render, Role, ScrollHandle, ScrollStrategy, SharedString,
    StatefulInteractiveElement, Styled, StyledText, Window, canvas, div, fill, point, px, size,
    uniform_list,
};

use super::{
    decor::ReadOnlyBanner,
    keys::{CONTEXT, listen},
    layout::{Row, Shown, around, hidden, rows},
    measure::Measured,
    state::{CodeEditor, EditorEvent},
    syntax::{self, Bracket, brackets, folds},
};
use crate::{
    i18n,
    theme::{ActiveTheme, TextSize},
};

/// What one render worked out, for the rows the list builds after it.
#[derive(Default)]
pub(crate) struct Frame {
    pub rows: Vec<Row>,
    pub folds: Vec<(usize, usize)>,
    pub brackets: Vec<Bracket>,
    pub advance: Pixels,
    pub line: Pixels,
    /// The custom gutter column's content width.
    pub column: Pixels,
    /// The window's rem size when the column was measured.
    pub rem_size: Pixels,
    pub matched: Option<(usize, usize)>,
    pub occurrences: Vec<Range<usize>>,
    /// The buffer stamp these offsets were found in.
    pub stamp: u64,
    /// The minimap's box, from its last paint.
    pub minimap: Bounds<Pixels>,
    /// Whether rows wrap at the view's width rather than scrolling horizontally.
    pub wrap: bool,
    /// Each wrapped line's shown text and matched pair, and where its further rows start, at `wrap_key`.
    pub wrapped: HashMap<usize, (Laid, Vec<usize>)>,
    /// The wrap width and font `wrapped` was laid out at.
    pub wrap_key: (Pixels, Pixels, SharedString, FontWeight),
}

/// What a line's layout rests on beyond the font: its shown text and the bold matched pair.
pub(crate) type Laid = (SharedString, Option<(usize, usize)>);

/// Lines of code a row's height holds, as leading.
const LEADING: f32 = 1.6;
/// Blocks the sticky header shows at most.
const STICKY: usize = 3;
/// Columns the minimap spans, in code characters.
const MINIMAP: f32 = 12.0;

/// The column spans of a row's colored tokens, in visual columns.
pub(crate) fn minimap_spans(shown: &Shown) -> Vec<(usize, usize, gpui::Hsla)> {
    shown
        .styles
        .iter()
        .filter_map(|(range, style)| {
            let start = UnicodeWidthStr::width(&shown.text[..range.start]);
            let len = UnicodeWidthStr::width(&shown.text[range.clone()]);
            style.color.map(|color| (start, len, color))
        })
        .collect()
}

impl CodeEditor {
    /// The text the primary selection or its word gives, for highlighting where else it appears.
    fn needle(&self) -> Option<String> {
        let primary = self.primary();
        let range = if primary.is_empty() {
            let word = self.buffer.word_at(primary.head);
            let text = &self.buffer.text()[word.clone()];
            text.chars()
                .all(|ch| ch.is_alphanumeric() || ch == '_')
                .then_some(word)?
        } else {
            primary.range()
        };
        (!range.is_empty()).then(|| self.buffer.text()[range].to_string())
    }

    /// Scrolls so `line` heads the view.
    pub fn scroll_line_to_top(&self, line: usize) {
        self.scroll
            .scroll_to_item_strict(line + self.pad, ScrollStrategy::Top);
    }

    /// The shared horizontal and vertical scroll offset and bounds, for bars beside the code.
    pub fn scroll_handle(&self) -> ScrollHandle {
        self.scroll.0.borrow().base_handle.clone()
    }

    /// The first line the list shows, after scrolling.
    #[doc(hidden)]
    pub fn top_line(&self) -> Option<usize> {
        let scrolled = -self.scroll.0.borrow().base_handle.offset().y;
        let first = (scrolled / self.frame.line).floor().max(0.0) as usize;
        self.frame.rows[first.min(self.frame.rows.len().saturating_sub(1))..]
            .iter()
            .find_map(|row| match row {
                Row::Line(line) => Some(*line),
                _ => None,
            })
    }

    fn sticky(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let colors = cx.theme().colors.clone();
        let top = self.top_line()?;
        let headers = around(&self.frame.folds, top, STICKY);
        if headers.is_empty() {
            return None;
        }
        self.check_headers(&headers, window, cx);
        let rows = headers.into_iter().map(|line| {
            let shown = self.pinned_shown(line, cx);
            let jump = cx.entity();
            div()
                .id(("sticky", line))
                .h(self.frame.line)
                .flex()
                .items_center()
                .cursor_pointer()
                .hover(|style| style.bg(colors.hover))
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    window.prevent_default();
                    jump.update(cx, |editor, cx| {
                        if line >= editor.buffer.lines() {
                            return;
                        }
                        let at = editor.buffer.line_range(line).start + editor.buffer.indent(line);
                        let cursor = at..at;
                        editor.select([cursor], cx);
                        editor.reveal(false, cx);
                    });
                })
                .child(
                    div()
                        .flex_none()
                        .w(self.frame.advance * self.gutter_columns() as f32 + self.column_total()),
                )
                .child(match self.frame.wrap {
                    true => div()
                        .pl(self.gutter_inset())
                        .line_height(self.frame.line)
                        .whitespace_nowrap()
                        .text_color(colors.syntax.variable)
                        .child(StyledText::new(shown.text).with_highlights(shown.styles)),
                    false => div().flex_1().min_w_0().overflow_hidden().child(
                        div()
                            .relative()
                            .left(self.gutter_inset() + self.scroll_handle().offset().x)
                            .w(self.content_width())
                            .line_height(self.frame.line)
                            .whitespace_nowrap()
                            .text_color(colors.syntax.variable)
                            .child(StyledText::new(shown.text).with_highlights(shown.styles)),
                    ),
                })
        });
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .bg(colors.surface)
                .border_b_1()
                .border_color(colors.border)
                .children(rows)
                .into_any_element(),
        )
    }

    fn minimap_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let colors = cx.theme().colors.clone();
        let (advance, line) = (self.frame.advance, self.frame.line);
        let tokens: Vec<Vec<(usize, usize, gpui::Hsla)>> = self
            .frame
            .rows
            .iter()
            .map(|row| match row {
                Row::Line(at) => {
                    let text = self.buffer.line(*at);
                    let shown = Shown::new(text, Vec::new(), self.line_colors(text, cx))
                        .with_tabs(self.options.tab);
                    minimap_spans(&shown)
                }
                _ => Vec::new(),
            })
            .collect();
        let scroll = self.scroll.clone();
        let entity = cx.entity();
        let (drag, press) = (cx.entity(), cx.entity());
        let shade = colors.hover;
        div()
            .id("minimap")
            .relative()
            .flex_none()
            .w(advance * MINIMAP)
            .h_full()
            .border_l_1()
            .border_color(colors.border)
            .cursor_pointer()
            .child(
                canvas(
                    move |bounds, _, cx| {
                        entity.update(cx, |editor, _| editor.frame.minimap = bounds);
                    },
                    move |bounds, _, window, _| {
                        let rows = tokens.len().max(1) as f32;
                        let tall = (line * 0.15).min(bounds.size.height / rows);
                        let wide = advance * 0.12;
                        let state = scroll.0.borrow();
                        let viewport = state.base_handle.bounds().size.height;
                        let scrolled = -state.base_handle.offset().y;
                        let top = bounds.origin.y + scrolled / line * tall;
                        let extent = size(bounds.size.width, viewport / line * tall);
                        window.paint_quad(fill(
                            Bounds::new(point(bounds.origin.x, top), extent),
                            shade,
                        ));
                        for (ix, spans) in tokens.iter().enumerate() {
                            for (start, len, color) in spans {
                                let origin = point(
                                    bounds.origin.x + wide * (*start + 2) as f32,
                                    bounds.origin.y + tall * ix as f32,
                                );
                                let extent = size(wide * *len as f32, tall * 0.7);
                                window.paint_quad(fill(
                                    Bounds::new(origin, extent),
                                    color.opacity(0.7),
                                ));
                            }
                        }
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, cx| {
                press.update(cx, |editor, cx| editor.jump(event.position.y, cx));
            })
            .on_mouse_move(move |event: &MouseMoveEvent, _, cx| {
                if event.dragging() {
                    drag.update(cx, |editor, cx| editor.jump(event.position.y, cx));
                }
            })
            .into_any_element()
    }

    /// Scrolls so the row under a minimap point sits in the middle of the view.
    fn jump(&mut self, y: Pixels, cx: &mut Context<Self>) {
        let bounds = self.frame.minimap;
        let rows = self.frame.rows.len().max(1) as f32;
        let tall = (self.frame.line * 0.15).min(bounds.size.height / rows);
        let row = ((y - bounds.origin.y) / tall).max(0.0);
        let state = self.scroll.0.borrow();
        let viewport = state.base_handle.bounds().size.height;
        let top = (self.frame.line * row - viewport / 2.0).max(Pixels::ZERO);
        state
            .base_handle
            .set_offset(point(state.base_handle.offset().x, -top));
        drop(state);
        cx.notify();
    }

    /// Text size against the theme's, for a writing view.
    pub fn set_scale(&mut self, scale: f32, cx: &mut Context<Self>) {
        self.options.scale = scale;
        self.extent = None;
        self.centered = None;
        cx.notify();
    }

    /// Changes this editor's code typography and refits its rows on the next paint.
    pub fn set_typography(
        &mut self,
        family: SharedString,
        size: f32,
        weight: FontWeight,
        line_height: f32,
        cx: &mut Context<Self>,
    ) {
        let size = super::state::positive(size, "font size");
        let line_height = super::state::positive(line_height, "line height");
        if self.options.font_family.as_ref() == Some(&family)
            && self.options.font_size == size
            && self.options.font_weight == Some(weight)
            && self.options.line_height == line_height
        {
            return;
        }
        self.options.font_family = Some(family);
        self.options.font_size = size;
        self.options.font_weight = Some(weight);
        self.options.line_height = line_height;
        self.extent = None;
        self.frame.wrapped.clear();
        self.centered = None;
        cx.notify();
    }

    /// Fades every line but the caret's.
    pub fn set_focus_line(&mut self, on: bool, cx: &mut Context<Self>) {
        self.options.focus_line = on;
        cx.notify();
    }

    /// Centers the caret's line again on the next paint, after the view moved.
    pub fn center_again(&mut self) {
        self.centered = None;
    }

    /// Wraps long lines at the view's width when on; off, they run past its edge.
    pub fn set_soft_wrap(&mut self, on: bool, cx: &mut Context<Self>) {
        self.options.wrap = on;
        cx.notify();
    }

    /// From the editor's left edge to the code column: the gutter, any leading gutter column and the inset.
    pub fn code_inset(&self, window: &Window, cx: &App) -> Pixels {
        let theme = cx.theme();
        let pixels = self.options.font_size.map(px).unwrap_or_else(|| {
            (theme.text_size(TextSize::Sm) * self.options.scale).to_pixels(window.rem_size())
        });
        let mono = self.code_font(cx);
        let resolved = window.text_system().resolve_font(&mono);
        let advance = match window.text_system().advance(resolved, pixels, 'm') {
            Ok(advance) => advance.width,
            Err(_) => {
                crate::error!("code editor: no advance for the code font; columns guessed");
                pixels * 0.6
            }
        };
        let rem_size = window.rem_size();
        let column = match self.column.as_ref() {
            Some(column) => {
                let width = column.width(advance, rem_size, window, cx);
                if width > Pixels::ZERO && f32::from(width).is_finite() {
                    width
                } else {
                    if !f32::from(width).is_finite() {
                        crate::error!("code editor: gutter column width is not finite; hidden");
                    }
                    Pixels::ZERO
                }
            }
            None => Pixels::ZERO,
        };
        let column_total = if column <= Pixels::ZERO {
            Pixels::ZERO
        } else {
            column + advance * 2.0 + Pixels::from(1.0_f32)
        };
        let gutter = advance * self.gutter_columns() as f32;
        let inset = if self.options.gutter_strip {
            Pixels::ZERO
        } else {
            advance
        };
        gutter + column_total + inset
    }

    /// The custom gutter column's width with its inset and divider.
    pub(crate) fn column_total(&self) -> Pixels {
        if self.frame.column <= Pixels::ZERO {
            Pixels::ZERO
        } else {
            self.frame.column + self.frame.advance * 2.0 + Pixels::from(1.0_f32)
        }
    }

    /// Where wrapped text stops: the rows' width less the gutter, the text's inset and a caret's room.
    pub(crate) fn wrap_width(&self, advance: Pixels) -> Pixels {
        let inset = if self.options.gutter_strip {
            Pixels::ZERO
        } else {
            advance
        };
        self.width - advance * self.gutter_columns() as f32 - self.column_total() - inset - advance
    }

    /// Keeps the caret's line mid-view.
    pub fn set_typewriter(&mut self, on: bool, cx: &mut Context<Self>) {
        self.options.typewriter = on;
        self.centered = None;
        cx.notify();
    }
}

impl Render for CodeEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors.clone();
        let mono_family = self
            .options
            .font_family
            .clone()
            .unwrap_or_else(|| theme.mono_family.clone());
        let font_weight = self.options.font_weight.unwrap_or(FontWeight::NORMAL);
        let leading = self.options.line_height.unwrap_or(LEADING);
        let pixels = self.options.font_size.map(px).unwrap_or_else(|| {
            (theme.text_size(TextSize::Sm) * self.options.scale).to_pixels(window.rem_size())
        });
        let mono = self.code_font(cx);
        let resolved = window.text_system().resolve_font(&mono);
        let advance = match window.text_system().advance(resolved, pixels, 'm') {
            Ok(advance) => advance.width,
            Err(_) => {
                crate::error!("code editor: no advance for the code font; columns guessed");
                pixels * 0.6
            }
        };
        // A row keeps a pixel, so a tiny size or leading never divides by nothing.
        let line = (pixels * leading).round().max(theme.hairline());
        let rem_size = window.rem_size();
        let column = match self.column.as_ref() {
            Some(column) => {
                let width = column.width(advance, rem_size, window, cx);
                if width > Pixels::ZERO && f32::from(width).is_finite() {
                    column.refresh(window, cx);
                    width
                } else {
                    if !f32::from(width).is_finite() {
                        crate::error!("code editor: gutter column width is not finite; hidden");
                    }
                    Pixels::ZERO
                }
            }
            None => Pixels::ZERO,
        };
        self.frame.column = column;
        self.frame.rem_size = rem_size;
        self.frame.advance = advance;
        let found = folds(&self.buffer);
        let hide = hidden(self.buffer.lines(), &found, &self.folded);
        let found_brackets = brackets(&self.buffer);
        let matched = syntax::matched(&found_brackets, self.primary().head);
        let occurrences = match self.needle() {
            Some(needle) if self.focus.is_focused(window) => {
                syntax::occurrences(&self.buffer, &needle, 0..self.buffer.lines())
            }
            _ => Vec::new(),
        };
        let minimap = self.frame.minimap;
        // Half a view of room rows: the ends center too.
        self.pad = match self.options.typewriter && line > Pixels::ZERO {
            true => (self.metrics.height / 2.0 / line).ceil() as usize,
            false => 0,
        };
        let width = self.wrap_width(advance);
        let wrap = self.options.wrap && width > Pixels::ZERO;
        let wrap_key = (width, pixels, mono_family.clone(), font_weight);
        let mut earlier = mem::take(&mut self.frame.wrapped);
        if self.frame.wrap_key != wrap_key {
            earlier.clear();
        }
        // The frame comes first: a line's styles read its brackets and matched pair.
        self.frame = Frame {
            rows: Vec::new(),
            folds: found,
            brackets: found_brackets,
            advance,
            line,
            column,
            rem_size,
            matched,
            occurrences,
            stamp: self.buffer.stamp(),
            minimap,
            wrap,
            wrapped: HashMap::new(),
            wrap_key,
        };
        let mut wrapped = HashMap::new();
        let mut shown = vec![Row::Room; self.pad];
        shown.extend(rows(&self.buffer, &hide, &self.marks, |line| {
            if !wrap {
                return Vec::new();
            }
            let range = self.row_range(line);
            let pair =
                matched.filter(|(open, close)| range.contains(open) || range.contains(close));
            let laid = (
                Shown::new(self.row_text(line), self.notes(line, cx), Vec::new())
                    .with_tabs(self.options.tab)
                    .text,
                pair,
            );
            let starts = match earlier.remove(&line) {
                Some((was, starts)) if was == laid => starts,
                _ => {
                    let shown = Shown::new(
                        self.row_text(line),
                        self.notes(line, cx),
                        self.styles(line, cx),
                    )
                    .with_tabs(self.options.tab);
                    Measured::new(
                        &shown,
                        mono_family.clone(),
                        pixels,
                        font_weight,
                        advance,
                        window,
                    )
                    .wraps(width)
                }
            };
            wrapped.insert(line, (laid, starts.clone()));
            starts
        }));
        shown.extend(std::iter::repeat_n(Row::Room, self.pad));
        self.frame.rows = shown;
        self.frame.wrapped = wrapped;
        self.metrics.advance = advance;
        self.metrics.line = line;
        self.metrics.size = pixels;
        self.measure_extent(window, cx);
        // Typewriter: the caret's row centers as it moves.
        let centered = (self.primary_row(cx), self.metrics.height, line);
        if self.options.typewriter && self.centered != Some(centered) {
            self.scroll
                .scroll_to_item_strict(centered.0, ScrollStrategy::Center);
            self.centered = Some(centered);
        }
        let sticky = if self.options.sticky {
            self.sticky(window, cx)
        } else {
            None
        };
        let count = self.frame.rows.len();
        let list = uniform_list(
            "editor-rows",
            count,
            cx.processor(|editor, range: Range<usize>, window, cx| {
                range.map(|ix| editor.row(ix, window, cx)).collect()
            }),
        )
        .track_scroll(&self.scroll)
        .size_full();
        // Only rows wider than the view scroll sideways; else a sideways wheel scrolls down, as before.
        let view = self.scroll_handle().bounds().size.width;
        let sideways = !wrap && self.sideways_range(view, window) > Pixels::ZERO;
        let list = match sideways {
            false => list,
            true => list
                .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
                .pb(line.max(self.metrics.advance * 3.0)),
        };
        let (top, focus, input) = (cx.entity(), self.focus.clone(), cx.entity());
        let unlock = cx.entity();
        let banner = (self.options.read_only && self.options.read_only_notice).then(|| {
            ReadOnlyBanner::new(
                ("read-only", cx.entity_id().as_u64()),
                "This file is read-only.",
            )
            .action("Make editable", move |_, cx| {
                unlock.update(cx, |editor, cx| {
                    editor.set_read_only(false, cx);
                    cx.emit(EditorEvent::Unlock);
                })
            })
        });
        let gutter_strip_width = self
            .options
            .gutter_strip
            .then(|| advance * self.gutter_columns() as f32 + self.column_total())
            .filter(|width| *width > Pixels::ZERO);
        let body = div().relative().flex_1().min_w_0().h_full().min_h_0();
        let body = if let Some(width) = gutter_strip_width {
            body.child(
                div()
                    .debug_selector(|| "editor-gutter-strip".into())
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left_0()
                    .w(width)
                    .bg(colors.sunken),
            )
        } else {
            body
        };
        let body = body
            .child(
                canvas(
                    move |bounds, window, cx| {
                        // The list's text style, so its wheel line.
                        let wheel = window.line_height();
                        let changed = top.update(cx, |editor, cx| {
                            let width = editor.width != bounds.size.width;
                            if width {
                                editor.width = bounds.size.width;
                                cx.notify();
                            }
                            editor.metrics.wheel = wheel;
                            editor.metrics.top = bounds.origin.y;
                            let height = editor.metrics.height != bounds.size.height;
                            editor.metrics.height = bounds.size.height;
                            let scrolled = editor.prepare_scroll(bounds, window, cx);
                            width || height || scrolled
                        });
                        if changed {
                            window.request_animation_frame();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .child(list)
            .children(sticky);
        let root = div()
            .id(("code-editor", cx.entity_id().as_u64()))
            .role(Role::MultilineTextInput)
            .aria_label(i18n::text(cx, "editor.code", &[]))
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(colors.surface)
            .font_family(mono_family)
            .text_size(pixels)
            .font_weight(font_weight)
            .text_color(colors.fg)
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|editor, _, _, _| editor.dragging = false),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|editor, _, _, _| editor.dragging = false),
            )
            .children(banner)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(body)
                    .children(self.options.minimap.then(|| self.minimap_view(cx))),
            )
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, cx| {
                        window.handle_input(
                            &focus,
                            ElementInputHandler::new(bounds, input.clone()),
                            cx,
                        );
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            );
        listen(root, cx)
    }
}
