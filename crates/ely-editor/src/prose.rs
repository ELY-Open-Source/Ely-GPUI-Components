use std::{fmt, ops::Range, rc::Rc};

use gpui::{App, Context, FontStyle, HighlightStyle, StrikethroughStyle};

use super::{buffer::Buffer, cursor::Selection, state::CodeEditor, syntax};
use crate::{
    forms::{Highlight, History},
    {EditorEvent, anchors},
};

/// Undo keeps at most this many bytes of past text.
pub(crate) const HISTORY_BYTES: usize = 64 << 20;

/// Colors for one line of text.
type Paint = dyn Fn(&str, &App) -> Vec<(Range<usize>, Highlight)>;

/// The owner's colors for each line.
#[derive(Clone)]
pub(crate) struct LineHighlighter(pub Rc<Paint>);

impl fmt::Debug for LineHighlighter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LineHighlighter")
    }
}

impl CodeEditor {
    /// Colors each line with the owner's highlighter, not code's; it runs for the lines drawn or changed, and a line off screen whose weight or slant it changes is measured once it shows.
    pub fn highlighter(
        mut self,
        highlight: impl Fn(&str, &App) -> Vec<(Range<usize>, Highlight)> + 'static,
    ) -> Self {
        self.options.highlighter = Some(LineHighlighter(Rc::new(highlight)));
        self
    }

    /// New text with no history: undo starts here.
    pub fn reset(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        self.buffer = Buffer::new(text);
        self.selections = vec![Selection::caret(0)];
        self.history = History::default();
        self.folded.clear();
        (self.marked, self.composing) = (None, None);
        anchors::clear(&mut self.marks);
        self.extent = None;
        self.reveal_x = true;
        cx.emit(EditorEvent::Changed);
        self.restart_blink(cx);
    }

    /// Keeps undo within its byte budget, logging what went.
    pub(crate) fn cap_history(&mut self) {
        let dropped = self
            .history
            .trim(self.history_bytes, |step| step.text.len());
        if dropped > 0 {
            crate::info!("code editor: {} far undo steps dropped", dropped);
        }
    }

    /// A line's colors, as the owner or as code.
    #[doc(hidden)]
    pub fn line_colors(&self, text: &str, cx: &App) -> Vec<(Range<usize>, HighlightStyle)> {
        let Some(LineHighlighter(highlight)) = &self.options.highlighter else {
            return syntax::colors(text, cx);
        };
        let rule = crate::theme::ActiveTheme::theme(cx).underline_thickness();
        highlight(text, cx)
            .into_iter()
            .map(|(range, highlight)| {
                let style = HighlightStyle {
                    color: Some(highlight.color),
                    background_color: highlight.background,
                    font_weight: highlight.weight,
                    font_style: highlight.italic.then_some(FontStyle::Italic),
                    strikethrough: highlight.strike.then_some(StrikethroughStyle {
                        thickness: rule,
                        color: Some(highlight.color),
                    }),
                    ..HighlightStyle::default()
                };
                (range, style)
            })
            .collect()
    }
}
