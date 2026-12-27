use std::ops::Range;

use gpui::{AppContext as _, Context, Entity, Focusable as _, Subscription, Window};

use super::{
    DocumentEvent, EditRefusal, MarkdownDocument, Open, TargetBlock,
    cells::{self, Aim, Move},
};
use crate::{
    forms::{InputEvent, TextInput},
    primitives::lent,
    {
        MarkdownMode,
        markdown::markdown_highlights,
        modes::{at_edge, joint},
    },
};

/// Where an opened block's caret lands.
#[derive(Clone, Copy, Debug)]
pub(super) enum Landing {
    Start,
    End,
    /// A source byte of the drawn read.
    At(usize),
    /// A table cell, by byte or place.
    Cell(Aim),
}

impl Landing {
    /// The same landing after `edit`, if it survives.
    fn moved(self, edit: &Option<(Range<usize>, usize)>) -> Option<Self> {
        Some(match self {
            Self::At(at) => Self::At(moved(at, edit)?),
            Self::Cell(Aim::Byte(at)) => Self::Cell(Aim::Byte(moved(at, edit)?)),
            other => other,
        })
    }
}

/// Where byte `at` lies after `edit`, if it survives.
pub(super) fn moved(at: usize, edit: &Option<(Range<usize>, usize)>) -> Option<usize> {
    match edit {
        None => Some(at),
        Some((replaced, _)) if at <= replaced.start => Some(at),
        Some((replaced, written)) if at >= replaced.end => Some(at - replaced.len() + written),
        Some(_) => None,
    }
}

impl MarkdownDocument {
    /// An empty, read visual document takes typing at once.
    pub(super) fn focused(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.pointing) {
            return;
        }
        let empty = self.editor.read(cx).text().trim().is_empty() && self.read_now(cx);
        if self.mode == MarkdownMode::Visual && self.open.is_none() && empty {
            self.open(None, Landing::End, true, window, cx);
        }
    }

    /// Undo or redo in the document's one history.
    pub(super) fn history(&mut self, redo: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.commit(cx);
        self.editor.update(cx, |editor, cx| match redo {
            true => editor.redo(cx),
            false => editor.undo(cx),
        });
        window.focus(&self.focus, cx);
        // Once the change is read, an empty end opens.
        cx.defer_in(window, |document, window, cx| document.focused(window, cx));
    }

    /// Opens block `ix` as shown, or one past the end.
    pub(super) fn open(
        &mut self,
        ix: Option<usize>,
        landing: Landing,
        focus: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.waiting = None;
        let pressed = match ix.map(|ix| self.parsed.blocks.get(ix)) {
            Some(None) => return crate::warn!("markdown document: a press on a block read away"),
            pressed => pressed.flatten().map(|block| block.range.start),
        };
        let written = self.commit(cx);
        if written.is_some() {
            self.reparse(true, cx);
        }
        if !self.read_now(cx) && written.is_some() {
            // A long write-back reads first; it opens after.
            let start = match pressed {
                None => Some(None),
                Some(start) => moved(start, &written).map(Some),
            };
            let (Some(start), Some(landing)) = (start, landing.moved(&written)) else {
                return crate::warn!("markdown document: the pressed block was written over");
            };
            crate::info!("markdown document: a block opens once its text is read");
            self.waiting = Some((start, landing, focus, self.version()));
            return;
        }
        if !self.read_now(cx) {
            return crate::warn!("markdown document: pressed while the text is read again");
        }
        let text = self.editor.read(cx).text();
        let (range, append, cell) = match pressed {
            None => (text.len()..text.len(), true, None),
            Some(start) => {
                let found = moved(start, &written).and_then(|start| {
                    self.parsed
                        .blocks
                        .iter()
                        .find(|block| block.range.start == start)
                });
                let Some(block) = found else {
                    return crate::warn!(
                        "markdown document: the pressed block changed as one wrote"
                    );
                };
                let table = block.kind == TargetBlock::Table;
                let aim = match landing {
                    Landing::Cell(Aim::Byte(at)) => match moved(at, &written) {
                        Some(at) => Some(Aim::Byte(at)),
                        None => {
                            return crate::warn!(
                                "markdown document: the pressed cell was written over"
                            );
                        }
                    },
                    Landing::Cell(aim) => Some(aim),
                    Landing::Start if table => Some(Aim::First),
                    Landing::End if table => Some(Aim::Last),
                    _ => None,
                };
                match aim {
                    None => (block.range.clone(), false, None),
                    Some(aim) => match cells::find(text, block.range.clone(), aim) {
                        Some(cell) => (cell.range, false, Some((cell.at, cell.caret))),
                        None => {
                            return crate::warn!(
                                "markdown document: no cell {:?} in the block",
                                aim
                            );
                        }
                    },
                }
            }
        };
        let caret = match landing {
            _ if cell.is_some() => cell.map(|(_, caret)| caret),
            Landing::Start => Some(0),
            Landing::End | Landing::Cell(_) => None,
            Landing::At(at) => match moved(at, &written) {
                Some(at) if range.contains(&at) || at == range.end => Some(at - range.start),
                _ => {
                    crate::warn!("markdown document: the pressed byte left its block");
                    None
                }
            },
        };
        let source = text[range.clone()].to_string();
        let (input, subscriptions) = self.new_field(source, cell.is_some(), window, cx);
        if let Some(caret) = caret {
            input.update(cx, |input, cx| input.select(caret..caret, cx));
        }
        if focus {
            window.focus(&input.focus_handle(cx), cx);
        }
        match cell {
            Some((at, _)) => crate::info!("markdown document: cell {:?} at {:?} opens", at, range),
            None => crate::info!("markdown document: block {:?} opens", range),
        }
        self.open = Some(Open {
            range,
            input,
            append,
            cell: cell.map(|(at, _)| at),
            lent: None,
            _subscriptions: subscriptions,
        });
        cx.notify();
    }

    /// An open block's field holding `source`, and its watch.
    pub(super) fn new_field(
        &self,
        source: String,
        cell: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Entity<TextInput>, Vec<Subscription>) {
        let found = self.found_open.clone();
        let input = cx.new(|cx| {
            // A find's matches over the syntax's colors.
            let input = TextInput::new(window, cx).highlighter(move |text, cx| {
                let mut spans = markdown_highlights(text, cx);
                // Typing since the last frame can leave one past the text.
                let fits = |range: &Range<usize>| {
                    range.end <= text.len()
                        && text.is_char_boundary(range.start)
                        && text.is_char_boundary(range.end)
                };
                spans.extend(
                    found
                        .borrow()
                        .iter()
                        .filter(|(range, _)| fits(range))
                        .cloned(),
                );
                spans
            });
            match cell {
                true => input,
                false => input.multi_line(1, usize::MAX),
            }
        });
        input.update(cx, |input, cx| input.set_text(source, cx));
        let subscriptions = vec![cx.subscribe_in(
            &input,
            window,
            |document, _, event: &InputEvent, window, cx| {
                match event {
                    InputEvent::Blur if lent(window, cx) => document.lend(window, cx),
                    InputEvent::Blur => {
                        document.commit(cx);
                    }
                    InputEvent::Changed => {
                        document.typed += 1;
                        cx.emit(DocumentEvent::Changed)
                    }
                    // Enter in a cell writes it back.
                    InputEvent::Submit
                        if document
                            .open
                            .as_ref()
                            .is_some_and(|open| open.cell.is_some()) =>
                    {
                        document.commit(cx);
                        window.focus(&document.focus, cx);
                    }
                    _ => {}
                }
            },
        )];
        (input, subscriptions)
    }

    /// A block asked open before its text was read, now opened.
    pub(super) fn open_waiting(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.waiting.is_none() || !self.read_now(cx) {
            return;
        }
        let (start, landing, focus, expected) = self.waiting.take().expect("checked above");
        if self.edits != expected {
            return crate::info!("markdown document: a waiting block lapsed with its text");
        }
        let ix = match start {
            None => None,
            Some(start) => match (self.parsed.blocks.iter()).position(|b| b.range.start == start) {
                Some(ix) => Some(ix),
                None => return crate::warn!("markdown document: the waiting block was read away"),
            },
        };
        let held = (self.kept).filter(|kept| (kept.1, kept.2) == (self.version(), self.typed));
        self.open(ix, landing, focus, window, cx);
        // The press that asked for it is still held.
        if held.is_some() {
            self.kept = Some((self.current_block(cx), self.version(), self.typed));
        }
    }

    /// Takes the focus a dropped block still holds.
    pub(super) fn take_orphan(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(orphan) = self.orphan.take() else {
            return;
        };
        if self.open.is_none() && orphan.is_focused(window) {
            crate::info!("markdown document: a dropped block's focus passes to the document");
            window.focus(&self.focus_handle(cx), cx);
        }
    }

    /// Keeps the block open while an overlay holds focus.
    fn lend(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(open), Some(holder)) = (self.open.as_mut(), window.focused(cx)) else {
            return;
        };
        crate::info!("markdown document: an overlay borrows the open block's focus");
        let watch = cx.on_focus_out(&holder, window, |document, _, window, cx| {
            let back = (document.open.as_ref())
                .is_some_and(|open| open.input.focus_handle(cx).is_focused(window));
            match (back, lent(window, cx)) {
                (true, _) => {
                    if let Some(open) = document.open.as_mut() {
                        open.lent = None;
                    }
                }
                (false, true) => document.lend(window, cx),
                (false, false) => {
                    document.commit(cx);
                }
            }
        });
        open.lent = Some(watch);
    }

    /// Makes `edits` as the document's own change; false when the editor keeps its text.
    pub(super) fn write(
        &mut self,
        edits: Vec<(Range<usize>, String)>,
        cx: &mut Context<Self>,
    ) -> bool {
        let landed = self.editor.update(cx, |editor, cx| {
            let before = editor.text().to_string();
            editor.edit(edits, cx);
            editor.text() != before
        });
        // The editor tells of a changed text alone.
        self.writes += usize::from(landed);
        landed
    }

    /// Writes the open block as one step; the edit made.
    pub(super) fn commit(&mut self, cx: &mut Context<Self>) -> Option<(Range<usize>, usize)> {
        // A drag or aim ends with its field.
        (self.drag, self.aim) = (None, None);
        let open = self.open.take()?;
        self.orphan = Some(open.input.focus_handle(cx));
        cx.notify();
        let typed = open.input.read(cx).text().to_string();
        let caret = open.input.read(cx).cursor();
        let text = self.editor.read(cx).text();
        let edges = cells::edges(text, open.range.clone());
        let (lead, written) = match open.append {
            true if typed.is_empty() => return None,
            true => (joint(text).len(), format!("{}{typed}", joint(text))),
            false if open.cell.is_some() => (0, cells::kept(&typed, edges)),
            false => (0, typed.clone()),
        };
        let caret = match open.cell {
            Some(_) => cells::kept_at(&typed, caret, edges),
            None => caret,
        };
        let at = open.range.start + lead + caret;
        let edit = (text[open.range.clone()] != written).then(|| {
            crate::info!("markdown document: block {:?} written back", open.range);
            (open.range.clone(), written.len())
        });
        if edit.is_some() && !self.write(vec![(open.range, written)], cx) {
            crate::error!("markdown document: the editor refused a write-back");
            return None;
        }
        // The one caret follows the block's.
        self.editor
            .update(cx, |editor, cx| editor.select(std::iter::once(at..at), cx));
        edit
    }

    /// Writes the open block's typing as one step, the block left open; the edit made.
    pub(super) fn write_open(&mut self, cx: &mut Context<Self>) -> Option<(Range<usize>, usize)> {
        let open = self.open.as_ref()?;
        let text = self.editor.read(cx).text();
        let written = Self::typed(open, text, cx);
        let range = open.range.clone();
        if text[range.clone()] == written {
            return None;
        }
        let lead = match open.append {
            true => joint(text).len(),
            false => 0,
        };
        if !self.write(vec![(range.clone(), written.clone())], cx) {
            crate::error!("markdown document: the editor refused a write-back");
            return None;
        }
        crate::info!("markdown document: block {:?} written, still open", range);
        if let Some(open) = self.open.as_mut() {
            // An added block is now in the text.
            (open.range, open.append) = (range.start + lead..range.start + written.len(), false);
        }
        Some((range, written.len()))
    }

    /// Backspace at an open paragraph's start joins it to the one above.
    pub(super) fn join_back(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(open) = &self.open else {
            return false;
        };
        let input = open.input.read(cx);
        if open.append
            || open.cell.is_some()
            || !input.selection().is_empty()
            || input.cursor() != 0
        {
            return false;
        }
        let here = self.block_at(open.range.start);
        let Some(above) = here.checked_sub(1) else {
            return false;
        };
        let paragraph = |ix: usize| self.parsed.blocks[ix].kind == TargetBlock::Paragraph;
        if !paragraph(here) || !paragraph(above) {
            return false;
        }
        let end = self.parsed.blocks[above].range.end;
        // The whole file as it stands, typing included.
        let text = self.editor.read(cx).text();
        let whole = format!(
            "{}{}{}",
            &text[..open.range.start],
            input.text(),
            &text[open.range.end..]
        );
        let gap = end..open.range.start;
        if whole.len() <= super::AT_ONCE {
            let verdict = super::block::joins(&whole, gap);
            self.join(above, end, verdict, window, cx);
            return true;
        }
        if whole.len() > super::LARGEST_READ || self.editing {
            let why = match self.editing {
                true => EditRefusal::Busy,
                false => EditRefusal::TooLong,
            };
            crate::info!("markdown document: a join refused: {:?}", why);
            cx.emit(DocumentEvent::EditRefused(why));
            return true;
        }
        crate::info!(
            "markdown document: a join reads {} bytes apart",
            whole.len()
        );
        self.editing = true;
        let taken = self.snapshot(cx);
        cx.spawn_in(window, async move |document, cx| {
            let verdict = cx
                .background_spawn(async move { super::block::joins(&whole, gap) })
                .await;
            // The read ends with the document, window or not.
            if document
                .update(cx, |document, _| document.editing = false)
                .is_err()
            {
                return crate::info!("markdown document: dropped before its join landed");
            }
            let landed = document.update_in(cx, |document, window, cx| {
                let focused = (document.open.as_ref())
                    .is_some_and(|open| open.input.focus_handle(cx).is_focused(window));
                let verdict = if document.mode == MarkdownMode::Preview {
                    Err(EditRefusal::Preview)
                } else if !focused || document.snapshot(cx) != taken {
                    Err(EditRefusal::Changed)
                } else {
                    verdict
                };
                document.join(above, end, verdict, window, cx);
            });
            if landed.is_err() {
                crate::warn!("markdown document: the window closed before a join landed");
            }
        })
        .detach();
        true
    }

    /// Joins the open block onto `above`, or says why not.
    fn join(
        &mut self,
        above: usize,
        end: usize,
        verdict: Result<(), EditRefusal>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Err(why) = verdict {
            crate::info!("markdown document: a join refused: {:?}", why);
            cx.emit(DocumentEvent::EditRefused(why));
            return;
        }
        crate::info!("markdown document: block {} joins the one above", above + 1);
        // The write-back takes the gap with the block.
        if let Some(open) = self.open.as_mut() {
            open.range.start = end;
        }
        self.open(Some(above), Landing::At(end), true, window, cx);
    }

    /// Up past the open block's top, or down past it.
    pub(super) fn step(&mut self, down: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(open) = &self.open else {
            return false;
        };
        if open.append || !at_edge(open.input.read(cx), down) {
            return false;
        }
        let here = self.block_at(open.range.start);
        if let Some(at) = open.cell {
            let block = self.parsed.blocks[here].range.clone();
            let by = if down { Move::Down } else { Move::Up };
            let text = self.editor.read(cx).text();
            if let Some(to) = cells::beside(text, block, at, by) {
                self.open(Some(here), Landing::Cell(Aim::At(to)), true, window, cx);
                return true;
            }
        }
        let next = match down {
            true => Some(self.covered(open).1 + 1).filter(|next| *next < self.parsed.blocks.len()),
            false => here.checked_sub(1),
        };
        let Some(next) = next else {
            return false;
        };
        let landing = if down { Landing::Start } else { Landing::End };
        self.open(Some(next), landing, true, window, cx);
        true
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_place_moves_with_an_edit_before_it() {
        let edit = Some((2..6, 9));
        assert_eq!(super::moved(10, &edit), Some(15));
        assert_eq!(super::moved(1, &edit), Some(1), "before stays");
        assert_eq!(super::moved(2, &edit), Some(2), "its start stays");
        assert_eq!(super::moved(3, &edit), None, "inside is gone");
        assert_eq!(super::moved(7, &None), Some(7));
    }
}
