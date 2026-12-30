//! A writing view: how text shows, not what it says.

use gpui::{Context, Focusable as _, Rems, SharedString};

use super::MarkdownDocument;
use crate::MarkdownMode;
use crate::editor::LineNumbers;

/// How the document shows its text (MARK-09).
#[derive(Clone, Debug, PartialEq)]
pub struct DocumentLook {
    /// All but the current block or line fade.
    pub focus: bool,
    /// The current block or line stays mid-view.
    ///
    /// A left press in visual mode holds the block in place until release; a plain click centers on release, while a drag selection stays put until the block, text, or typing changes or the next press.
    ///
    /// Limits: typing while the left button is still held centers immediately; if the window misses the release (for example after losing focus), a click's centering waits until typing or another block.
    pub typewriter: bool,
    /// The widest the text column grows.
    pub measure: Option<Rems>,
    /// The prose font; none keeps the theme's.
    pub font: Option<SharedString>,
    /// Text size against the theme's.
    pub scale: f32,
    /// Source mode numbers its lines.
    pub line_numbers: bool,
}

impl Default for DocumentLook {
    fn default() -> Self {
        Self {
            focus: false,
            typewriter: false,
            measure: None,
            font: None,
            scale: 1.0,
            line_numbers: false,
        }
    }
}

impl MarkdownDocument {
    /// How the document shows its text.
    pub fn look(&self) -> &DocumentLook {
        &self.look
    }

    /// Sets how the document shows its text.
    pub fn set_look(&mut self, look: DocumentLook, cx: &mut Context<Self>) {
        crate::info!(
            "markdown document: look at scale {}, focus {}, typewriter {}, line numbers {}, own measure {}, own font {}",
            look.scale,
            look.focus,
            look.typewriter,
            look.line_numbers,
            look.measure.is_some(),
            look.font.is_some()
        );
        self.editor.update(cx, |editor, cx| {
            editor.set_scale(look.scale, cx);
            editor.set_focus_line(look.focus, cx);
            editor.set_typewriter(look.typewriter, cx);
            let numbers = match look.line_numbers {
                true => LineNumbers::Absolute,
                false => LineNumbers::Hidden,
            };
            editor.set_line_numbers(numbers, cx);
        });
        self.look = look;
        (self.centered, self.kept) = (None, None);
        cx.notify();
    }

    /// The reader's block: the open one, or the caret's.
    pub(super) fn current_block(&self, cx: &gpui::App) -> usize {
        match &self.open {
            Some(open) if open.append => self.parsed.blocks.len(),
            Some(open) => self.block_at(open.range.start),
            None => self.block_at(self.editor.read(cx).primary().head),
        }
    }

    /// Has the list draw the open block out of view too, so its field keeps the focus and the keys.
    pub(super) fn hold_open(&mut self, cx: &gpui::App) {
        let Some(open) = &self.open else {
            return;
        };
        let (ix, field) = (self.current_block(cx), open.input.entity_id());
        if self.held == Some((ix, field)) {
            return;
        }
        let top = self.list.logical_scroll_top();
        // One item alone may hold the field: the list draws the first it finds.
        let left = self.held.filter(|(at, of)| *of == field && *at != ix);
        if let Some((at, _)) = left {
            self.list.splice_focusable(at..at + 1, [None]);
        }
        self.list
            .splice_focusable(ix..ix + 1, [Some(open.input.focus_handle(cx))]);
        // The list goes to the top of an item it takes anew.
        if top.item_ix == ix || left.is_some_and(|(at, _)| at == top.item_ix) {
            self.list.scroll_to(top);
        }
        self.held = Some((ix, field));
    }

    /// Half a view of room at each end, for typewriter.
    pub(super) fn make_room(&mut self) {
        let room = match self.look.typewriter && self.mode == MarkdownMode::Visual {
            true => self.list.viewport_bounds().size.height / 2.0,
            false => gpui::Pixels::ZERO,
        };
        if room != self.room {
            self.room = room;
            let last = self.parsed.blocks.len();
            self.list.remeasure_items(0..1);
            self.list.remeasure_items(last..last + 1);
        }
    }

    /// The current block mid-view once it or its text moves.
    pub(super) fn center_current(&mut self, cx: &gpui::App) {
        if !self.look.typewriter || self.mode != MarkdownMode::Visual {
            return;
        }
        let ix = self.current_block(cx);
        let Some(mut block) = self.list.bounds_for_item(ix) else {
            return;
        };
        // The ends' room is no block.
        if ix == 0 {
            block.origin.y += self.room;
            block.size.height -= self.room;
        }
        if ix == self.parsed.blocks.len() {
            block.size.height -= self.room;
        }
        let view = self.list.viewport_bounds();
        // New layout, resize or end room moves it.
        let heights = [block.size.height, view.size.height, self.room]
            .map(|height| f32::from(height).round() as u64);
        let moved = (ix, self.edits, self.typed, heights);
        if let Some(kept) = self.kept {
            if kept == (ix, self.version(), self.typed) {
                return;
            }
            self.kept = None;
        }
        if self.centered == Some(moved) {
            return;
        }
        self.list.scroll_by(block.center().y - view.center().y);
        self.centered = Some(moved);
    }
}
