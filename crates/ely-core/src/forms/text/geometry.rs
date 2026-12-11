use std::ops::Range;

use gpui::{Bounds, Pixels, Point, WrappedLineLayout};
use unicode_segmentation::UnicodeSegmentation as _;

use super::{TextInput, element::selection_rects};

impl TextInput {
    /// The field's box in the window, from the last layout.
    pub fn bounds(&self) -> Option<Bounds<Pixels>> {
        self.layout.as_ref().map(|layout| layout.bounds)
    }

    /// The caret's box in window coordinates, once laid out.
    pub fn caret_bounds(&self) -> Option<Bounds<Pixels>> {
        self.bounds_for(self.cursor())
    }

    /// An offset's box in the window, from the last layout; later offsets clamp to its end.
    pub fn bounds_for(&self, offset: usize) -> Option<Bounds<Pixels>> {
        let layout = self.layout.as_ref()?;
        let laid = layout
            .lines
            .last()
            .map_or(0, |(start, line)| start + line.len());
        let at = self.position_for(self.display_offset(offset).min(laid))?;
        Some(Bounds::new(
            layout.bounds.origin + at - self.scroll,
            gpui::size(Pixels::ZERO, layout.line_height),
        ))
    }

    /// A range's boxes in the window, a line each, from the last layout; later offsets clamp to its end.
    pub fn bounds_for_range(&self, range: Range<usize>) -> Vec<Bounds<Pixels>> {
        let Some(layout) = self.layout.as_ref() else {
            return Vec::new();
        };
        if layout.placeholder {
            return Vec::new();
        }
        let laid = layout
            .lines
            .last()
            .map_or(0, |(start, line)| start + line.len());
        let (start, end) = (
            self.display_offset(range.start).min(laid),
            self.display_offset(range.end).min(laid),
        );
        selection_rects(
            &layout.lines,
            start,
            end,
            layout.line_height,
            layout.bounds.size.width,
        )
        .into_iter()
        .map(|rect| Bounds::new(rect.origin + layout.bounds.origin - self.scroll, rect.size))
        .collect()
    }

    /// Top-left of a display offset, relative to the text's origin.
    pub(crate) fn position_for(&self, display: usize) -> Option<Point<Pixels>> {
        let layout = self.layout.as_ref()?;
        if layout.placeholder {
            return Some(Point::default());
        }
        let mut top = Pixels::ZERO;
        for (start, line) in layout.lines.iter() {
            if display <= start + line.len() {
                let at = line.position_for_index(display - start, layout.line_height)?;
                return Some(gpui::point(at.x, at.y + top));
            }
            top += line.size(layout.line_height).height;
        }
        None
    }

    /// The content offset nearest a window position.
    #[doc(hidden)]
    pub fn offset_for_point(&self, point: Point<Pixels>) -> usize {
        let Some(layout) = self.layout.as_ref() else {
            return 0;
        };
        if layout.placeholder {
            return 0;
        }
        let local = point - layout.bounds.origin + self.scroll;
        if local.y < Pixels::ZERO {
            return 0;
        }
        let mut top = Pixels::ZERO;
        for (start, line) in layout.lines.iter() {
            let height = line.size(layout.line_height).height;
            if local.y < top + height {
                let inside = gpui::point(local.x.max(Pixels::ZERO), local.y - top);
                let index = nearest_boundary(line, &line.text, inside, layout.line_height);
                return self.content_offset(start + index.min(line.len()));
            }
            top += height;
        }
        self.text.len()
    }
}

/// Nearer edge of the shaped cluster under `inside` on `line` (laid from `text`), or the row edge raised to a cluster boundary when off a row (never inside a grapheme); avoids gpui's `closest_index_for_position` jumping to line end past the last glyph.
#[doc(hidden)]
pub fn nearest_boundary(
    line: &WrappedLineLayout,
    text: &str,
    inside: Point<Pixels>,
    line_height: Pixels,
) -> usize {
    let (at, under) = match line.index_for_position(inside, line_height) {
        Ok(at) => (at, true),
        Err(edge) => (edge, false),
    };
    let glyphs = &line.unwrapped_layout;
    let starts: Vec<usize> = (glyphs.runs.iter())
        .flat_map(|run| run.glyphs.iter().map(|glyph| glyph.index))
        .collect();
    let edges: Vec<usize> = (text.grapheme_indices(true).map(|(ix, _)| ix))
        .chain([text.len()])
        .collect();
    let split = edges.partition_point(|&edge| edge <= at);
    let start = edges[split - 1];
    let end = (edges[split..].iter().copied())
        .find(|&edge| edge == text.len() || starts.contains(&edge))
        .unwrap_or(text.len());
    // Off a row: keep a grapheme boundary, else advance past the cluster gpui split.
    if !under {
        return if start == at { at } else { end };
    }
    let row = (inside.y / line_height) as usize;
    let row_x = match row
        .checked_sub(1)
        .and_then(|row| line.wrap_boundaries.get(row))
    {
        Some(wrap) => glyphs.runs[wrap.run_ix].glyphs[wrap.glyph_ix].position.x,
        None => Pixels::ZERO,
    };
    let x = inside.x + row_x;
    match x - glyphs.x_for_index(start) > glyphs.x_for_index(end) - x {
        true => end,
        false => start,
    }
}
