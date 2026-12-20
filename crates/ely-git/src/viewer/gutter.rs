//! Gutter geometry shared by the diff painter and its horizontal scroll layout.

use gpui::{FontWeight, Pixels, SharedString, Window, font};

use crate::diff::Stretch;

/// Digits the line-number column needs, at least two.
pub(super) fn digits(stretches: &[Stretch]) -> usize {
    stretches
        .iter()
        .flat_map(|stretch| match stretch {
            Stretch::Hunk { lines, .. } | Stretch::Folded(lines) => lines.iter(),
        })
        .flat_map(|line| [line.old, line.new])
        .flatten()
        .max()
        .unwrap_or(1)
        .to_string()
        .len()
        .max(2)
}

/// The code font's advance, or a guess when the text system cannot resolve it.
pub(super) fn advance(
    family: SharedString,
    font_size: Pixels,
    weight: Option<FontWeight>,
    window: &Window,
) -> Pixels {
    let mut code_font = font(family);
    code_font.weight = weight.unwrap_or_default();
    let resolved = window.text_system().resolve_font(&code_font);
    window
        .text_system()
        .advance(resolved, font_size, '0')
        .map(|size| size.width)
        .unwrap_or_else(|error| {
            log::error!("diff viewer: no code font advance: {error:#}; gutter guessed");
            font_size * 0.62
        })
}

/// The width a line-number cell takes before gutters are padded.
pub(super) fn number_width(
    adaptive: bool,
    custom_typography: bool,
    digits: usize,
    advance: Pixels,
    font_size: Pixels,
    theme_size: Pixels,
) -> Pixels {
    if adaptive {
        advance * digits as f32
    } else if custom_typography {
        advance * digits as f32 + font_size * 0.8
    } else {
        theme_size * (digits as f32 * 0.62 + 0.8)
    }
}

/// The fold slot width; the adaptive gutter uses the editor's two-advance slot.
pub(super) fn fold_width(adaptive: bool, advance: Pixels, fold_size: Pixels) -> Pixels {
    if adaptive {
        advance * 2.0
    } else {
        fold_size * 4.0 / 3.0
    }
}

/// The widths and gaps a diff gutter draws with.
#[derive(Clone, Copy)]
pub(super) struct Geometry {
    pub(super) adaptive: bool,
    pub(super) gutter_strip: bool,
    pub(super) advance: Pixels,
    pub(super) gap: Pixels,
    pub(super) number_width: Pixels,
    pub(super) fold_width: Pixels,
    /// Whether rows reserve a fold slot, even when this row has no control.
    pub(super) fold_slot: bool,
}

impl Geometry {
    /// Outer padding on both edges of the adaptive number/fold content.
    pub(super) fn content_padding(&self) -> Pixels {
        if self.adaptive && self.gutter_strip {
            self.advance
        } else {
            Pixels::ZERO
        }
    }

    fn adaptive_unified_content(&self) -> Pixels {
        let padding = self.content_padding();
        let fold = if self.fold_slot {
            self.fold_width
        } else {
            Pixels::ZERO
        };
        padding * 2.0 + self.number_width * 2.0 + self.gap + fold
    }

    fn adaptive_split_content(&self) -> Pixels {
        let padding = self.content_padding();
        let fold = if self.fold_slot {
            self.fold_width
        } else {
            Pixels::ZERO
        };
        padding * 2.0 + self.number_width + fold
    }

    fn default_outer(&self) -> Pixels {
        if self.gutter_strip {
            self.gap
        } else {
            Pixels::ZERO
        }
    }

    fn default_unified_inner(&self, blame: Pixels) -> Pixels {
        let mut width = self.number_width * 2.0 + self.gap;
        if blame > Pixels::ZERO {
            width += blame + self.gap;
        }
        if self.fold_slot {
            width += self.gap + self.fold_width;
        }
        width
    }

    fn default_split_inner(&self, blame: Pixels) -> Pixels {
        let mut width = self.number_width;
        if blame > Pixels::ZERO {
            width += blame + self.gap;
        }
        if self.fold_slot {
            width += self.gap + self.fold_width;
        }
        width
    }

    /// Total width of a unified gutter, including its padding and optional blame shell.
    pub(super) fn unified_width(&self, blame: Pixels) -> Pixels {
        if self.adaptive {
            blame + self.adaptive_unified_content()
        } else {
            self.default_outer() + self.default_unified_inner(blame)
        }
    }

    /// Total width of one split pane's gutter, including its padding and optional blame shell.
    pub(super) fn split_width(&self, blame: Pixels) -> Pixels {
        if self.adaptive {
            blame + self.adaptive_split_content()
        } else {
            self.default_outer() + self.default_split_inner(blame)
        }
    }
}

/// A fold target on a row: side, one-based line and whether it is folded.
pub(super) fn fold_target(
    folds: Option<&crate::code_fold::CodeFolds>,
    folded_code: &[(crate::DiffSide, usize)],
    old: Option<usize>,
    new: Option<usize>,
) -> Option<(crate::DiffSide, usize, bool)> {
    let folds = folds?;
    let old = old
        .filter(|line| folds.starts(crate::DiffSide::Old, *line))
        .map(|line| (crate::DiffSide::Old, line));
    let new = new
        .filter(|line| folds.starts(crate::DiffSide::New, *line))
        .map(|line| (crate::DiffSide::New, line));
    let chosen = new
        .filter(|target| folded_code.contains(target))
        .or_else(|| old.filter(|target| folded_code.contains(target)));
    let target = chosen.or(new).or(old)?;
    Some((target.0, target.1, folded_code.contains(&target)))
}
