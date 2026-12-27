//! Task boxes a press flips in the drawn views.

use std::{rc::Rc, sync::Arc};

use gpui::{Context, Window};

use super::{MarkdownDocument, MarkdownMode, edit::moved, parse::Parsed};
use crate::render::OnTask;

/// Preview's flips to undo and to redo, good while the change count is `at`.
#[derive(Default)]
pub(super) struct Flips {
    undo: usize,
    redo: usize,
    at: u64,
}

impl MarkdownDocument {
    /// Undoes or redoes a task flip in Preview, while no other change came after it.
    pub(super) fn preview_history(
        &mut self,
        redo: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let editor = self.editor.read(cx);
        let held = !editor.is_read_only()
            && match redo {
                true => editor.can_redo(),
                false => editor.can_undo(),
            };
        let flips = &mut self.flips;
        let (from, to) = match redo {
            true => (&mut flips.redo, &mut flips.undo),
            false => (&mut flips.undo, &mut flips.redo),
        };
        if *from == 0 {
            return;
        }
        if flips.at != self.edits {
            self.flips = Flips::default();
            return crate::info!("markdown document: preview undoes only its own task flips");
        }
        // A step the editor dropped or refuses moves no count.
        if !held {
            return crate::info!("markdown document: the editor holds no step for this flip");
        }
        *from -= 1;
        *to += 1;
        // The step's own change comes next.
        flips.at = self.edits + 1;
        self.history(redo, window, cx);
    }

    /// Flips block `ix`'s task boxes; none while read only.
    pub(super) fn on_task(&self, ix: usize, cx: &Context<Self>) -> Option<OnTask> {
        let block = self.parsed.blocks.get(ix)?;
        if block.tasks.is_empty() || self.editor.read(cx).is_read_only() {
            return None;
        }
        let (document, parsed) = (cx.entity().downgrade(), self.parsed.clone());
        Some(Rc::new(move |n, _, cx| {
            let flipped = document.update(cx, |document, cx| document.flip(&parsed, ix, n, cx));
            if flipped.is_err() {
                crate::warn!("markdown document: a task box outlived its document");
            }
        }))
    }

    /// Task `n` of block `ix`, as `parsed` drew it, flipped in one step.
    fn flip(&mut self, parsed: &Arc<Parsed>, ix: usize, n: usize, cx: &mut Context<Self>) {
        if !Arc::ptr_eq(parsed, &self.parsed) || !self.read_now(cx) {
            return crate::warn!("markdown document: a task box pressed on an older read");
        }
        if self.editor.read(cx).is_read_only() {
            return crate::info!("markdown document: a task box pressed while read only");
        }
        let Some(&at) = parsed.blocks.get(ix).and_then(|block| block.tasks.get(n)) else {
            return crate::error!("markdown document: block {} draws no task {}", ix, n);
        };
        let text = self.editor.read(cx).text();
        let mark = match text.get(at..at + 1) {
            // Blank as the parser reads a box: space, tab, vertical tab, form feed.
            Some(" " | "\t" | "\u{b}" | "\u{c}") => "x",
            Some("x" | "X") => " ",
            _ => {
                return crate::error!(
                    "markdown document: task {} of block {} holds no mark",
                    n,
                    ix
                );
            }
        };
        // Open typing is its own step, so undo takes the flip first.
        let written = self.write_open(cx);
        let Some(shown) = moved(at, &written) else {
            return crate::warn!(
                "markdown document: task {} of block {} was typed over",
                n,
                ix
            );
        };
        crate::info!("markdown document: task {} of block {} flipped", n, ix);
        self.replaced(vec![(shown..shown + 1, mark.to_string())], cx);
        if self.mode == MarkdownMode::Preview {
            let undo = if self.flips.at == self.edits {
                self.flips.undo
            } else {
                0
            };
            // The flip's own change comes next.
            self.flips = Flips {
                undo: undo + 1,
                redo: 0,
                at: self.edits + 1,
            };
        } else {
            self.flips = Flips::default();
        }
    }
}
