//! `DiffViewer`'s builder: what a host sets before it draws.

use super::*;
use crate::rows;

/// Unchanged lines kept around each change.
pub(super) const CONTEXT: usize = 3;

pub(super) type OnIndex = Rc<dyn Fn(usize, &mut Window, &mut App)>;
pub(super) type OnLayout = Rc<dyn Fn(DiffLayout, &mut Window, &mut App)>;
pub(super) type OnLine = Rc<dyn Fn(Place, bool, &mut Window, &mut App)>;
pub(super) type OnCodeFold = Rc<dyn Fn(DiffSide, usize, &mut Window, &mut App)>;

impl DiffViewer {
    /// Views the change in `path` from `old` to `new`.
    pub fn new(
        id: impl Into<ElementId>,
        path: impl Into<SharedString>,
        old: &str,
        new: &str,
    ) -> Self {
        let path: SharedString = path.into();
        Self {
            id: id.into(),
            syntax: syntax_of(&path),
            highlighter: None,
            path,
            stretches: Rc::new(diff(old, new, CONTEXT)),
            stat: super::super::diff::stat(old, new),
            layout: DiffLayout::Unified,
            split_ratio: 0.5,
            open: Vec::new(),
            on_open: None,
            on_close: None,
            on_layout: None,
            on_split_ratio_change: None,
            headless: false,
            selected: Rc::default(),
            on_line: None,
            hunk_action: None,
            no_newline_note: true,
            fold_controls: true,
            code_folds: false,
            folded_code: Vec::new(),
            on_code_fold: None,
            hunk_headers: true,
            gutter_strip: false,
            adaptive_gutter: false,
            show_caret: false,
            old_blame: None,
            new_blame: None,
            find: Rc::default(),
            font_family: None,
            font_size: None,
            font_weight: None,
            line_height: None,
            scroll: None,
            scrollbar: None,
        }
    }

    /// Shows per-pane scrollbars with the editor's shape and visibility rules.
    pub fn scrollbar_style(
        mut self,
        rounded: bool,
        inset: bool,
        visibility: ScrollbarVisibility,
    ) -> Self {
        self.scrollbar = Some(super::chrome::ScrollbarStyle {
            rounded,
            inset,
            visibility,
        });
        self
    }

    /// Shares a host-owned scroll handle for the diff viewport.
    pub fn track_scroll(mut self, scroll: &gpui::UniformListScrollHandle) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }

    /// First visible row of each changed hunk under the current layout, folds and code folds.
    pub fn change_rows(&self) -> Vec<usize> {
        let shown_rows = rows::shown(
            &self.stretches,
            rows::ShownOptions {
                layout: self.layout,
                open: &self.open,
                closable: self.on_close.is_some(),
                notes: self.no_newline_note,
                folds: self.fold_controls,
                headers: self.hunk_headers,
            },
        );
        let visible = match self
            .code_folds
            .then(|| Rc::new(CodeFolds::from_stretches(&self.stretches)))
        {
            Some(folds) => {
                let hidden = Hidden::new(&folds, &self.folded_code);
                visible_rows(shown_rows, &hidden)
            }
            None => shown_rows,
        };
        rows::change_rows(&visible, &self.stretches)
    }

    /// Stretches made elsewhere, such as from Git's own diff.
    pub fn from_stretches(
        id: impl Into<ElementId>,
        path: impl Into<SharedString>,
        stretches: Rc<Vec<Stretch>>,
    ) -> Self {
        let stat = stretches
            .iter()
            .filter_map(|stretch| match stretch {
                Stretch::Hunk { lines, .. } => Some(lines),
                Stretch::Folded(_) => None,
            })
            .flatten()
            .fold((0, 0), |(added, removed), line| match line.kind {
                LineKind::Added => (added + 1, removed),
                LineKind::Removed => (added, removed + 1),
                LineKind::Same => (added, removed),
            });
        Self {
            stretches,
            stat,
            ..Self::new(id, path, "", "")
        }
    }

    /// Changed lines shown as picked.
    pub fn selected(mut self, places: impl IntoIterator<Item = Place>) -> Self {
        self.selected = Rc::new(places.into_iter().collect());
        self
    }

    /// Makes changed lines pressable; true when Shift was held.
    pub fn on_line(
        mut self,
        handler: impl Fn(Place, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_line = Some(Rc::new(handler));
        self
    }

    /// A button on each hunk header, given its place.
    pub fn hunk_action(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.hunk_action = Some((label.into(), Rc::new(handler)));
        self
    }

    /// Leaves header, path, counts and layout to the owner.
    pub fn headless(mut self) -> Self {
        self.headless = true;
        self
    }

    /// How its lines lay out.
    pub fn layout(mut self, layout: DiffLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Colors each line with the host's spans instead of the path's syntax; reuse the same handle across renders to keep measured widths.
    pub fn highlighter(mut self, highlight: DiffHighlighter) -> Self {
        self.highlighter = Some(highlight);
        self
    }

    /// The font for this viewer's text, without changing the theme.
    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font_family = Some(family.into());
        self
    }

    /// Text size in pixels; otherwise the theme's extra-small text size.
    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = positive(size, "font size");
        self
    }

    /// The base text weight, retaining semantic syntax highlights.
    pub fn font_weight(mut self, weight: FontWeight) -> Self {
        self.font_weight = Some(weight);
        self
    }

    /// Row height as a multiple of the text size; otherwise the theme's leading.
    pub fn line_height(mut self, multiplier: f32) -> Self {
        self.line_height = positive(multiplier, "line height");
        self
    }

    /// Whether to show the "no newline" note after a line without a trailing line end; on by default.
    pub fn no_newline_note(mut self, show: bool) -> Self {
        self.no_newline_note = show;
        self
    }

    /// Whether folded stretches keep their fold rows and controls; off expands every stretch; on by default.
    pub fn fold_controls(mut self, show: bool) -> Self {
        self.fold_controls = show;
        self
    }

    /// Whether hunk headers (`@@ … @@`) and any `hunk_action` button on them draw; on by default.
    pub fn hunk_headers(mut self, show: bool) -> Self {
        self.hunk_headers = show;
        self
    }

    /// Whether indentation code blocks show gutter fold controls and hide folded lines; off by default.
    pub fn code_folds(mut self, show: bool) -> Self {
        self.code_folds = show;
        self
    }

    /// Code block headers shown folded, by side and 1-based line.
    pub fn folded_code(mut self, folds: impl IntoIterator<Item = (DiffSide, usize)>) -> Self {
        self.folded_code = folds.into_iter().collect();
        self
    }

    /// Runs with the side and 1-based header line when a code-block fold control is pressed.
    pub fn on_code_fold(
        mut self,
        handler: impl Fn(DiffSide, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_code_fold = Some(Rc::new(handler));
        self
    }

    /// Whether line-number gutter cells draw on the theme's sunken strip; off by default.
    pub fn gutter_strip(mut self, show: bool) -> Self {
        self.gutter_strip = show;
        self
    }

    /// Whether the gutter uses the editor's compact adaptive geometry; off by default.
    pub fn adaptive_gutter(mut self, adaptive: bool) -> Self {
        self.adaptive_gutter = adaptive;
        self
    }

    /// Whether clicking selectable text shows a blinking caret; off by default.
    pub fn show_caret(mut self, show: bool) -> Self {
        self.show_caret = show;
        self
    }

    /// Optional blame column for one side beside the diff; absent sides draw nothing.
    pub fn blame(mut self, side: DiffSide, view: BlameView) -> Self {
        match side {
            DiffSide::Old => self.old_blame = Some(view),
            DiffSide::New => self.new_blame = Some(view),
        }
        self
    }

    /// Search hits to wash on matching drawn lines (folded hits wait until opened; `current` layers over other hits; invalid ranges are logged and skipped).
    pub fn find_spans(mut self, spans: Vec<FindSpan>) -> Self {
        self.find = Rc::new(spans);
        self
    }

    /// Folded stretches shown in full, by their place.
    pub fn open(mut self, stretches: impl IntoIterator<Item = usize>) -> Self {
        self.open = stretches.into_iter().collect();
        self
    }

    /// Runs with the place of a folded stretch pressed open.
    pub fn on_open(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_open = Some(Rc::new(handler));
        self
    }

    /// Runs with the place of an opened stretch pressed closed; its control stays above the lines it shows.
    pub fn on_close(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// Runs with the layout picked.
    pub fn on_layout(
        mut self,
        handler: impl Fn(DiffLayout, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_layout = Some(Rc::new(handler));
        self
    }

    /// The old pane's share of the split width, clamped to 0.2..0.8; non-finite values log and keep 0.5.
    pub fn split_ratio(mut self, ratio: f32) -> Self {
        self.split_ratio = split::ratio(ratio);
        self
    }

    /// Runs with the new old-pane share when the split divider is dragged; clamped to 0.2..0.8.
    pub fn on_split_ratio_change(
        mut self,
        handler: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_split_ratio_change = Some(Rc::new(handler));
        self
    }
}

/// A size or multiplier a host gave, if it is above zero and its square finite; otherwise an error names it.
fn positive(value: f32, what: &'static str) -> Option<f32> {
    // A finite square keeps any size times any leading finite.
    if value > 0.0 && (value * value).is_finite() {
        return Some(value);
    }
    crate::error!(
        "diff viewer: {} {} is not above zero or is too large; the default stays",
        what,
        value
    );
    None
}

#[cfg(test)]
mod tests {
    #[test]
    fn split_ratio_is_clamped_and_non_finite_keeps_the_middle() {
        let viewer =
            |ratio| super::DiffViewer::new("ratio", "a.txt", "a\n", "b\n").split_ratio(ratio);
        assert_eq!(viewer(0.0).split_ratio, 0.2);
        assert_eq!(viewer(0.7).split_ratio, 0.7);
        assert_eq!(viewer(1.0).split_ratio, 0.8);
        assert_eq!(viewer(f32::NAN).split_ratio, 0.5);
        assert_eq!(viewer(f32::INFINITY).split_ratio, 0.5);
    }

    #[test]
    fn stretches_made_elsewhere_count_their_lines() {
        let stretches = std::rc::Rc::new(super::diff("a\nb\nc\n", "a\nx\ny\nc\n", 1));
        let viewer = super::DiffViewer::from_stretches("counted", "a.txt", stretches);
        assert_eq!(viewer.stat, (2, 1));
    }

    #[test]
    fn gutter_strip_is_opt_in() {
        let viewer = super::DiffViewer::new("gutter", "a.txt", "", "");
        assert!(!viewer.gutter_strip);
        assert!(viewer.gutter_strip(true).gutter_strip);
    }

    #[test]
    fn adaptive_gutter_is_opt_in() {
        let viewer = super::DiffViewer::new("gutter", "a.txt", "", "");
        assert!(!viewer.adaptive_gutter);
        assert!(viewer.adaptive_gutter(true).adaptive_gutter);
    }
}
