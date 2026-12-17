//! Shared visuals for folded code.

use ely_core::theme::{Radius, Theme};
use gpui::{Div, ParentElement, Styled, div};

/// The `⋯` chip shown after a folded line's header.
///
/// Callers place and activate it: the editor overlays it after the line, while a
/// diff row puts it after the text before the line is clipped.
#[doc(hidden)]
pub fn fold_marker(theme: &Theme) -> Div {
    div()
        .px_1()
        .rounded(theme.radius(Radius::Sm))
        .bg(theme.colors.hover)
        .text_color(theme.colors.fg_muted)
        .child("⋯")
}
