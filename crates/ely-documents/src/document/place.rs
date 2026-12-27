use gpui::{App, Context, Focusable as _, ListOffset, Pixels, ScrollEvent, Window};

use super::{MarkdownDocument, Placement, cells};
use crate::{MarkdownMode, modes::joint};

/// Line and column, from zero, of byte `at` in `text`.
fn point(text: &str, at: usize) -> (usize, usize) {
    let before = &text[..at];
    let line_start = before.rfind('\n').map_or(0, |newline| newline + 1);
    (
        before.matches('\n').count(),
        before[line_start..].chars().count(),
    )
}

impl MarkdownDocument {
    /// The caret's line and column from zero, every mode.
    pub fn caret(&self, cx: &App) -> (usize, usize) {
        let editor = self.editor.read(cx);
        let Some(open) = &self.open else {
            return point(editor.text(), editor.primary().head);
        };
        let input = open.input.read(cx);
        let joined = match open.append && !input.text().is_empty() {
            true => joint(editor.text()).len(),
            false => 0,
        };
        // A cell's caret reads its escaped write-back.
        let cursor = match open.cell {
            Some(_) => {
                let edges = cells::edges(editor.text(), open.range.clone());
                cells::kept_at(input.text(), input.cursor(), edges)
            }
            None => input.cursor(),
        };
        point(&self.text(cx), open.range.start + joined + cursor)
    }

    /// The selected Markdown: the source's, or the open block's.
    pub fn selected(&self, cx: &App) -> String {
        let Some(open) = &self.open else {
            // Rendered modes show no source selection.
            if !matches!(self.mode, MarkdownMode::Source | MarkdownMode::Split) {
                return String::new();
            }
            let editor = self.editor.read(cx);
            return editor.text()[editor.primary().range()].to_string();
        };
        let input = open.input.read(cx);
        input.text()[input.selection()].to_string()
    }

    /// The caret to `line` and `column`, clamped to text.
    pub fn set_caret(&mut self, line: usize, column: usize, cx: &mut Context<Self>) {
        self.commit(cx);
        let editor = self.editor.read(cx);
        let range = editor
            .buffer()
            .line_range(line.min(editor.buffer().lines() - 1));
        let text = &editor.text()[range.clone()];
        let within = text
            .char_indices()
            .nth(column)
            .map_or(text.len(), |(at, _)| at);
        let at = range.start + within;
        self.editor
            .update(cx, |editor, cx| editor.select(std::iter::once(at..at), cx));
        cx.notify();
    }

    /// The first line in view; block lines share its height.
    pub fn top_line(&self, cx: &App) -> usize {
        let editor = self.editor.read(cx);
        if let Some(top) = self.top {
            return top.line.min(editor.buffer().lines() - 1);
        }
        match self.mode {
            MarkdownMode::Source | MarkdownMode::Split => editor.top_line().unwrap_or(0),
            MarkdownMode::Visual | MarkdownMode::Preview => {
                let ListOffset {
                    item_ix,
                    offset_in_item,
                } = self.list.logical_scroll_top();
                let Some(block) = self.parsed.blocks.get(item_ix) else {
                    return editor.buffer().lines() - 1;
                };
                let first = editor.buffer().line_of(block.range.start);
                let lines = editor.buffer().line_of(block.range.end) + 1 - first;
                let into = self.list.bounds_for_item(item_ix).map_or(0.0, |bounds| {
                    offset_in_item.as_f32() / bounds.size.height.as_f32().max(1.0)
                });
                first + ((into * lines as f32).round() as usize).min(lines - 1)
            }
        }
    }

    /// Scrolls `line` to the top; the caret stays.
    pub fn set_top_line(&mut self, line: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.asks += 1;
        self.top = Some(Placement {
            line,
            ask: self.asks,
            placing: false,
        });
        self.place_top(window, cx);
    }

    /// A placement in flight goes stale; it is placed again.
    pub(super) fn replace_top(&mut self) {
        if let Some(top) = &mut self.top {
            self.asks += 1;
            (top.ask, top.placing) = (self.asks, false);
        }
    }

    /// Moves the view to the asked top once read.
    pub(super) fn place_top(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Placement {
            line,
            ask,
            placing: false,
        }) = self.top
        else {
            return;
        };
        let editor = self.editor.read(cx);
        let line = line.min(editor.buffer().lines() - 1);
        if matches!(self.mode, MarkdownMode::Source | MarkdownMode::Split) {
            editor.scroll_line_to_top(line);
            self.placing(ask);
            // The editor's offset holds it from the next frame.
            return cx.on_next_frame(window, move |document, _, cx| {
                document.placed(ask, None, cx)
            });
        }
        if !self.read_now(cx) {
            return;
        }
        let editor = self.editor.read(cx);
        let at = editor.buffer().line_range(line).start;
        let item_ix = self.block_at(at);
        let Some(block) = self.parsed.blocks.get(item_ix) else {
            self.top = None;
            return;
        };
        let first = editor.buffer().line_of(block.range.start);
        let lines = editor.buffer().line_of(block.range.end) + 1 - first;
        let into = line.saturating_sub(first) as f32 / lines as f32;
        self.list.scroll_to(ListOffset {
            item_ix,
            offset_in_item: Pixels::ZERO,
        });
        self.placing(ask);
        cx.notify();
        // A block's height is known once drawn.
        cx.on_next_frame(window, move |document, _, cx| {
            document.placed(ask, Some((item_ix, into)), cx)
        });
    }

    fn placing(&mut self, ask: u64) {
        if let Some(top) = self.top.as_mut().filter(|top| top.ask == ask) {
            top.placing = true;
        }
    }

    /// A frame after placing ask `ask`; stale asks do nothing.
    fn placed(&mut self, ask: u64, within: Option<(usize, f32)>, cx: &mut Context<Self>) {
        if self.top.is_none_or(|top| top.ask != ask) {
            return;
        }
        if let Some((item_ix, into)) = within
            && let Some(bounds) = self.list.bounds_for_item(item_ix)
        {
            self.list.scroll_to(ListOffset {
                item_ix,
                offset_in_item: bounds.size.height * into,
            });
        }
        self.top = None;
        // The view moved: center again.
        self.centered = None;
        self.editor.update(cx, |editor, cx| {
            editor.center_again();
            cx.notify();
        });
        cx.notify();
    }

    /// How far down the measured text the view stands, and the farthest it goes.
    ///
    /// Visual and Preview measure blocks as they near the view, so both numbers move as the
    /// view does, and neither is a place in the whole text. Split tells zeros.
    pub fn scrolled(&self, cx: &App) -> (Pixels, Pixels) {
        let (offset, most) = match self.mode {
            MarkdownMode::Split => return (Pixels::ZERO, Pixels::ZERO),
            MarkdownMode::Source => {
                let handle = self.editor.read(cx).scroll_handle();
                (handle.offset().y, handle.max_offset().y)
            }
            MarkdownMode::Visual | MarkdownMode::Preview => (
                self.list.scroll_px_offset_for_scrollbar().y,
                self.list.max_offset_for_scrollbar().y,
            ),
        };
        (-offset, most)
    }

    /// Scrolls the view `by` pixels down, or up below zero; the caret stays.
    ///
    /// One call goes no farther than the text measured so far, which reaches past the view
    /// while there is more. Split does not scroll.
    pub fn scroll_by(&mut self, by: Pixels, cx: &mut Context<Self>) {
        let (at, most) = self.scrolled(cx);
        // Measured anew, the end may lie above the view.
        let by = match by > Pixels::ZERO {
            true => by.min((most - at).max(Pixels::ZERO)),
            false => by.max(-at),
        };
        match self.mode {
            MarkdownMode::Split => return,
            MarkdownMode::Source => {
                let handle = self.editor.read(cx).scroll_handle();
                let now = handle.offset();
                handle.set_offset(gpui::point(now.x, now.y - by));
            }
            MarkdownMode::Visual | MarkdownMode::Preview => self.list.scroll_by(by),
        }
        cx.notify();
    }

    /// A wheel beside the text column scrolls it too.
    pub(super) fn wheel_aside(
        &mut self,
        event: &ScrollEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match self.mode {
            MarkdownMode::Split => {}
            MarkdownMode::Source => {
                let handle = self.editor.read(cx).scroll_handle();
                // Over the code, its own list scrolled.
                if handle.bounds().contains(&event.position) {
                    return;
                }
                let delta = event
                    .delta
                    .pixel_delta(self.editor.read(cx).metrics().wheel);
                // A sideways wheel moves lines, as over the code.
                let down = if delta.y == Pixels::ZERO {
                    delta.x
                } else {
                    delta.y
                };
                let (now, most) = (handle.offset(), handle.max_offset());
                handle.set_offset(gpui::point(
                    now.x,
                    (now.y + down).clamp(-most.y, Pixels::ZERO),
                ));
                cx.notify();
            }
            MarkdownMode::Visual | MarkdownMode::Preview => {
                if self.list.viewport_bounds().contains(&event.position) {
                    return;
                }
                self.list
                    .scroll_by(-event.delta.pixel_delta(crate::motion::WHEEL_LINE).y);
                cx.notify();
            }
        }
    }

    /// The block holding byte `at`, or the one before it.
    pub(super) fn block_at(&self, at: usize) -> usize {
        self.parsed
            .blocks
            .partition_point(|block| block.range.start <= at)
            .saturating_sub(1)
    }

    /// Reveals the pressed heading where the edits since carried it.
    pub(super) fn reveal_at(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let headings = &self.parsed.headings;
        let Some(index) = headings.iter().position(|heading| heading.at == at) else {
            return crate::warn!("markdown document: a heading read away");
        };
        self.commit(cx);
        let anchors = self.editor.read(cx).anchors();
        let Some(found) = *anchors.get(index).expect("an anchor per heading read") else {
            return crate::warn!("markdown document: the pressed heading changed as one wrote");
        };
        if !self.read_now(cx) {
            self.reparse(true, cx);
        }
        if !self.read_now(cx) {
            // A long text reads in the background; the press waits with the text.
            let text = self.editor.read(cx).text().to_string();
            self.revealing = Some((found, text));
            return cx.notify();
        }
        self.reveal_heading(found, window, cx);
    }

    /// The press waiting for its text, once read.
    pub(super) fn reveal_waiting(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.read_now(cx) {
            return;
        }
        let Some((found, expected)) = self.revealing.take() else {
            return;
        };
        if self.editor.read(cx).text() != expected {
            return crate::info!("markdown document: a waiting heading press lapsed with its text");
        }
        self.reveal_heading(found, window, cx);
    }

    /// Reveals the heading at byte `found`, if it still reads as one.
    fn reveal_heading(&mut self, found: usize, window: &mut Window, cx: &mut Context<Self>) {
        if !self
            .parsed
            .headings
            .iter()
            .any(|heading| heading.at == found)
        {
            return crate::warn!("markdown document: the pressed heading reads as no heading now");
        }
        let line = self.editor.read(cx).buffer().line_of(found);
        self.reveal(line, window, cx);
    }

    /// Line `line` at top and focused, caret at start.
    pub fn reveal(&mut self, line: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.set_caret(line, 0, cx);
        self.set_top_line(line, window, cx);
        let focus = self.focus_handle(cx);
        window.focus(&focus, cx);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn points_count_lines_and_characters() {
        assert_eq!(super::point("ab\nçd\n", 6), (1, 2));
        assert_eq!(super::point("", 0), (0, 0));
    }
}
