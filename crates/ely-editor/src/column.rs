use gpui::{AnyElement, App, Pixels, Window};

/// A column drawn beside the editor's rows, before its built-in gutter.
pub trait GutterColumn: 'static {
    /// Width the column takes beside the code, without the editor's inset and divider; zero, negative or non-finite widths hide it.
    fn width(&self, advance: Pixels, rem_size: Pixels, window: &Window, cx: &App) -> Pixels;
    /// One row's cell: `line` is its zero-based text line when it has one (none for removed, blank, continuation and room rows); `width` is the measured column width.
    fn render(
        &self,
        line: Option<usize>,
        width: Pixels,
        advance: Pixels,
        rem_size: Pixels,
        window: &Window,
        cx: &App,
    ) -> AnyElement;
    /// Schedules redraws for content that changes with time; runs when a positive width was measured.
    fn refresh(&self, _window: &mut Window, _cx: &mut App) {}
}
