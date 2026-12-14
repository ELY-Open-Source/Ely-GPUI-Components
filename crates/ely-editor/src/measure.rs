//! Where drawn columns fall, as gpui lays them out.

use std::sync::Arc;

use gpui::{FontWeight, Hsla, LineLayout, Pixels, SharedString, TextRun, Window, font};

use super::layout::Shown;

/// A laid-out line: wide characters keep their own width.
pub(crate) struct Measured {
    text: SharedString,
    layout: Arc<LineLayout>,
    advance: Pixels,
}

impl Measured {
    /// `shown` in the code font `family` at `size`.
    pub(crate) fn new(
        shown: &Shown,
        family: SharedString,
        size: Pixels,
        weight: FontWeight,
        advance: Pixels,
        window: &Window,
    ) -> Self {
        let mut base = font(family);
        base.weight = weight;
        let run = |len: usize, style: Option<&gpui::HighlightStyle>| {
            let mut font = base.clone();
            if let Some(style) = style {
                font.weight = style.font_weight.unwrap_or(font.weight);
                font.style = style.font_style.unwrap_or(font.style);
            }
            TextRun {
                len,
                font,
                color: Hsla::default(),
                background_color: None,
                underline: None,
                strikethrough: None,
            }
        };
        let (text, mut runs, mut at) = (shown.text.clone(), Vec::new(), 0);
        for (range, style) in shown.styles.iter().filter(|(range, _)| !range.is_empty()) {
            if range.start > at {
                runs.push(run(range.start - at, None));
            }
            runs.push(run(range.len(), Some(style)));
            at = range.end;
        }
        if at < text.len() {
            runs.push(run(text.len() - at, None));
        }
        let layout = window.text_system().layout_line(&text, size, &runs, None);
        Self {
            text,
            layout,
            advance,
        }
    }

    /// Where `column` starts; past the end in whole advances.
    pub(crate) fn x(&self, column: usize) -> Pixels {
        match self.text.char_indices().nth(column) {
            Some((at, _)) => self.layout.x_for_index(at),
            None => {
                let past = column - self.text.chars().count();
                self.layout.width + self.advance * past as f32
            }
        }
    }

    /// The column starting nearest `x`, line end included.
    pub(crate) fn column(&self, x: Pixels) -> usize {
        let starts = self.layout.runs.iter().flat_map(|run| {
            run.glyphs
                .iter()
                .map(|glyph| (glyph.index, glyph.position.x))
        });
        let off = |edge: Pixels| f32::from((edge - x).abs());
        let at = starts
            .chain([(self.text.len(), self.layout.width)])
            .min_by(|a, b| off(a.1).total_cmp(&off(b.1)))
            .map(|(at, _)| at.min(self.text.len()))
            .expect("the line end is always a stop");
        self.text[..at].chars().count()
    }
}

/// A place a row may start: a glyph's shown column and x, and whether whitespace ends there.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stop {
    pub column: usize,
    pub x: Pixels,
    pub after_space: bool,
}

impl Measured {
    /// The shown columns further rows start at, each row at most `width` wide.
    pub(crate) fn wraps(&self, width: Pixels) -> Vec<usize> {
        breaks(&self.stops(), width)
    }

    /// Each glyph's start as laid out, then the line's end.
    fn stops(&self) -> Vec<Stop> {
        let glyphs = self.layout.runs.iter().flat_map(|run| {
            run.glyphs
                .iter()
                .map(|glyph| (glyph.index, glyph.position.x))
        });
        let (mut chars, mut column, mut before) = (self.text.char_indices().peekable(), 0, ' ');
        let mut stops: Vec<Stop> = Vec::new();
        for (index, x) in glyphs.chain([(self.text.len(), self.layout.width)]) {
            while let Some((_, ch)) = chars.next_if(|(at, _)| *at < index) {
                (column, before) = (column + 1, ch);
            }
            if stops.last().is_none_or(|last| last.column < column) {
                let after_space = column > 0 && before.is_whitespace();
                stops.push(Stop {
                    column,
                    x,
                    after_space,
                });
            }
        }
        stops
    }
}

/// Where further rows start over `stops`: after the row's last whitespace, else at the last glyph that fits; whitespace may hang past `width`.
pub(crate) fn breaks(stops: &[Stop], width: Pixels) -> Vec<usize> {
    let (mut starts, mut start, mut space) = (Vec::new(), 0, None);
    for at in 1..stops.len() {
        while !stops[at].after_space && stops[at].x - stops[start].x > width && at > start + 1 {
            let end = space.filter(|space| *space > start).unwrap_or(at - 1);
            starts.push(stops[end].column);
            (start, space) = (end, None);
        }
        if stops[at].after_space {
            space = Some(at);
        }
    }
    starts
}
