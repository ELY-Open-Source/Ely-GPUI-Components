use std::rc::Rc;

use ely_gpui_component::{
    buttons::{Button, ToggleButton, ToggleItem},
    forms::Highlight,
    git::{
        Blame, BlameAuthor, BlameColumn, BlameLayout, BlameView, ConflictResolver, DiffHighlighter,
        DiffLayout, DiffSide, DiffViewer, FindSpan, Take, ThreeWayMerge, regions,
    },
    layout::ScrollbarVisibility,
    theme::{ActiveTheme, Radius},
    typography::Caption,
};
use gpui::{
    App, Div, FontWeight, IntoElement, ParentElement, ScrollStrategy, SharedString, Styled,
    UniformListScrollHandle, Window, div, px,
};

use crate::{
    probe::probe,
    ui::{keep, row, section, set},
};

const OLD: &str = r#"use std::collections::HashMap;

/// A palette of named colors.
pub struct Palette {
    colors: HashMap<String, Color>,
    fallback: Color,
}

impl Palette {
    pub fn new(fallback: Color) -> Self {
        Self { colors: HashMap::new(), fallback }
    }

    pub fn insert(&mut self, name: &str, color: Color) {
        self.colors.insert(name.to_string(), color);
    }

    pub fn len(&self) -> usize {
        self.colors.len()
    }

    pub fn is_empty(&self) -> bool {
        self.colors.is_empty()
    }

    /// The color for `name`.
    pub fn lookup(&self, name: &str) -> Color {
        self.colors[name]
    }
}
"#;

const NEW: &str = r#"use std::collections::BTreeMap;

/// A palette of named colors, in a steady order.
pub struct Palette {
    colors: BTreeMap<String, Color>,
    fallback: Color,
}

impl Palette {
    pub fn new(fallback: Color) -> Self {
        Self { colors: BTreeMap::new(), fallback }
    }

    pub fn insert(&mut self, name: &str, color: Color) {
        self.colors.insert(name.to_string(), color);
    }

    pub fn len(&self) -> usize {
        self.colors.len()
    }

    pub fn is_empty(&self) -> bool {
        self.colors.is_empty()
    }

    /// The color for `name`, blended toward white by `lift`.
    pub fn lookup(&self, name: &str, lift: f32) -> Color {
        let base = self.colors.get(name).copied().unwrap_or(self.fallback);
        base.lift(lift)
    }
}
"#;

const ENDED: &str = "fn main() {\n    println!(\"Hello, world!\");\n}\n";
const UNENDED: &str = "fn main() {\n    println!(\"Hello, world!\");\n}";

const FOLD_OLD: &str = "export function createUser(input) {\n  const id = input.id;\n  const name = input.name;\n  return { id, name };\n}\n";
const FOLD_NEW: &str = "export function createUser(input) {\n  const id = Number(input.id);\n  const name = input.name;\n  const email = input.email.toLowerCase();\n  return { id, name, email };\n}\n";

const TYPE_OLD: &str = "fn lift(c: Color) -> Color {\n    c.mix(WHITE, 0.5)\n}\n";
const TYPE_NEW: &str = "fn lift(c: Color) -> Color {\n    c.mix(WHITE, 0.6)\n}\n";

const GUTTER_OLD: &str = r#"fn total(items: &[i32]) -> i32 {
    let base = items.len() as i32;
    base + 1
}
"#;
const GUTTER_NEW: &str = r#"fn total(items: &[i32]) -> i32 {
    let base = items.len() as i32;
    base + 2
}
"#;

const FIND_OLD: &str = "fn lift() {\n    color.mix(WHITE, 0.5)\n}\n";
const FIND_NEW: &str = "fn lift() {\n    color.mix(WHITE, 0.6)\n}\n";

const CARET_OLD: &str = "fn lift(color: Color) -> Color {\n    color.mix(WHITE, 0.5)\n}\n";
const CARET_NEW: &str = "fn lift(color: Color) -> Color {\n    color.mix(WHITE, 0.6)\n}\n";

const DISPLAY_OLD: &str = r#"use std::collections::HashMap;

pub struct Palette {
    colors: HashMap<String, Color>,
    fallback: Color,
}

impl Palette {
    pub fn is_empty(&self) -> bool {
        self.colors.is_empty()
    }

    pub fn len(&self) -> usize {
        self.colors.len()
    }

    pub fn remove(&mut self, name: &str) -> Option<Color> {
        self.colors.remove(name)
    }

    pub fn contains(&self, name: &str) -> bool {
        self.colors.contains_key(name)
    }

    pub fn lookup(&self, name: &str) -> Color {
        self.colors[name]
    }

    pub fn clear(&mut self) {
        self.colors.clear();
    }
}
"#;

const DISPLAY_NEW: &str = r#"use std::collections::BTreeMap;

pub struct Palette {
    colors: BTreeMap<String, Color>,
    fallback: Color,
}

impl Palette {
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn len(&self) -> usize {
        self.colors.len()
    }

    pub fn remove(&mut self, name: &str) -> Option<Color> {
        self.colors.remove(name)
    }

    pub fn contains(&self, name: &str) -> bool {
        self.colors.contains_key(name)
    }

    pub fn lookup(&self, name: &str) -> Color {
        self.colors.get(name).copied().unwrap_or(self.fallback)
    }

    pub fn reset(&mut self) {
        self.colors.clear();
    }
}"#;

fn framed(viewer: DiffViewer, cx: &App) -> Div {
    framed_in(viewer, px(840.), cx)
}

fn framed_in(viewer: DiffViewer, width: gpui::Pixels, cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .w(width)
        .rounded(theme.radius(Radius::Md))
        .border_1()
        .border_color(theme.colors.border)
        .overflow_hidden()
        .child(viewer)
}

pub fn viewer(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let layout = keep("git-layout", || DiffLayout::Unified, window, cx);
    let ratio = keep("git-split-ratio", || 0.5, window, cx);
    let open = keep("git-open", Vec::<usize>::new, window, cx);
    let (now_layout, now_ratio, now_open) =
        (*layout.read(cx), *ratio.read(cx), open.read(cx).clone());
    let (flip, reflip, resize, unfold, collapse) = (
        layout.clone(),
        layout.clone(),
        ratio.clone(),
        open.clone(),
        open.clone(),
    );
    let inline = section(
        "DiffViewer / InlineDiff",
        "One file's changes, unified or side by side: each change in its context with old and new numbers, the words that changed washed, the stretches between folded until pressed. In Split, drag the center divider or focus it and use Left, Right, Home or End to resize the panes. A file whose last line has no line end says so under it. InlineDiff inside an editor is CodeEditor::set_diff.",
        cx,
    )
    .child(probe(
        "git-diff",
        framed(
            DiffViewer::new("git-diff", "src/palette.rs", OLD, NEW)
                .layout(now_layout)
                .split_ratio(now_ratio)
                .on_split_ratio_change(move |next, _, cx| set(&resize, next, cx))
                .open(now_open)
                .on_layout(move |next, _, cx| set(&flip, next, cx))
                .on_open(move |stretch, _, cx| {
                    let mut next = unfold.read(cx).clone();
                    next.push(stretch);
                    set(&unfold, next, cx)
                })
                .on_close(move |stretch, _, cx| {
                    let mut next = collapse.read(cx).clone();
                    next.retain(|open| *open != stretch);
                    set(&collapse, next, cx)
                }),
            cx,
        )
        .h(px(360.)),
    ))
    .child(probe(
        "git-diff-unended",
        framed(
            DiffViewer::new("git-diff-unended", "src/main.rs", ENDED, UNENDED)
                .layout(now_layout)
                .on_layout(move |next, _, cx| set(&reflip, next, cx)),
            cx,
        )
        .h(px(160.)),
    ));
    div()
        .child(inline)
        .child(scrollbars(window, cx))
        .child(change_navigation(window, cx))
        .child(code_folds(window, cx))
        .child(gutter(window, cx))
        .child(adaptive_gutter(window, cx))
        .child(display(window, cx))
        .child(typography(window, cx))
        .child(find(window, cx))
        .child(caret(window, cx))
        .child(highlighter(window, cx))
        .child(blame(window, cx))
}

fn scrollbar_pair() -> (String, String) {
    let line = |ix: usize, lift: &str| {
        format!("fn lift_{ix:02}(color: Color) -> Color {{ color.mix(WHITE, {lift}) }}\n")
    };
    let long = |ix: usize, lift: &str, extra: usize| {
        format!(
            "fn lift_{ix:02}(color: Color) -> Color {{ color.mix(WHITE, {lift}) + accent_extension_for_horizontal_scrolling(color, \"{}\") }}\n",
            "0123456789abcdef".repeat(extra)
        )
    };
    let (mut old, mut new) = (String::new(), String::new());
    for ix in 0..18 {
        if ix == 2 {
            old.push_str(&long(ix, "0.5", 4));
            new.push_str(&long(ix, "0.6", 5));
        } else {
            old.push_str(&line(ix, "0.5"));
            new.push_str(&line(ix, "0.6"));
        }
    }
    (old, new)
}

fn scrollbars(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let (old, new) = scrollbar_pair();
    let unified_scroll = keep(
        "git-scrollbar-unified",
        UniformListScrollHandle::new,
        window,
        cx,
    )
    .read(cx)
    .clone();
    let split_scroll = keep(
        "git-scrollbar-split",
        UniformListScrollHandle::new,
        window,
        cx,
    )
    .read(cx)
    .clone();
    section(
        "DiffViewer / Scrollbars",
        "Opt into scrollbar chrome with `scrollbar_style`: each pane draws vertical and horizontal bars with the configured rounding, inset and visibility, split panes share vertical and horizontal scrolling while each clamps horizontal travel to its own code width, the split divider is a hairline with the left scrollbar inside its pane and the right gutter meeting the divider, and `gutter_strip` meets the code and tracks.",
        cx,
    )
    .child(
        probe(
            "git-diff-scrollbars",
            div().w(px(840.)).flex().flex_col().gap_4().child(
                div().flex().flex_col().gap_2().child(Caption::new("Unified")).child(
                    framed(
                        DiffViewer::new("git-scrollbar-unified-view", "src/palette.rs", &old, &new)
                            .layout(DiffLayout::Unified)
                            .gutter_strip(true)
                            .track_scroll(&unified_scroll)
                            .scrollbar_style(false, false, ScrollbarVisibility::Always),
                        cx,
                    )
                    .h(px(220.)),
                ),
            ).child(
                div().flex().flex_col().gap_2().child(Caption::new("Split")).child(
                    framed(
                        DiffViewer::new("git-scrollbar-split-view", "src/palette.rs", &old, &new)
                            .layout(DiffLayout::Split)
                            .gutter_strip(true)
                            .track_scroll(&split_scroll)
                            .scrollbar_style(false, false, ScrollbarVisibility::Always),
                        cx,
                    )
                    .h(px(220.)),
                ),
            ),
        ),
    )
}

fn change_nav_pair() -> (String, String) {
    let mut old = String::new();
    let mut new = String::new();
    for line in 1..=36 {
        old.push_str(&format!("fn step_{line:02}() {{}}\n"));
        if matches!(line, 3 | 18 | 33) {
            new.push_str(&format!("fn step_{line:02}() {{ changed(); }}\n"));
        } else {
            new.push_str(&format!("fn step_{line:02}() {{}}\n"));
        }
    }
    (old, new)
}

fn change_navigation(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let (old, new) = change_nav_pair();
    let scroll = keep(
        "git-change-nav-scroll",
        UniformListScrollHandle::new,
        window,
        cx,
    )
    .read(cx)
    .clone();
    let current = keep("git-change-nav-index", || 0usize, window, cx);
    let now = *current.read(cx);
    let viewer = DiffViewer::new("git-change-nav-view", "src/palette.rs", &old, &new)
        .layout(DiffLayout::Unified)
        .track_scroll(&scroll);
    let changes = viewer.change_rows();
    let (previous, next) = (current.clone(), current.clone());
    let (scroll_previous, scroll_next) = (scroll.clone(), scroll.clone());
    let (rows_previous, rows_next) = (changes.clone(), changes.clone());
    section(
        "DiffViewer / Change navigation",
        "`change_rows()` gives the visible row of each changed hunk for host previous and next navigation; the buttons scroll the shared list handle to that row.",
        cx,
    )
    .child(probe(
        "git-change-nav",
        div()
            .w(px(840.))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(probe(
                        "git-change-prev",
                        Button::new("git-change-prev", "Previous").on_click(move |_, _, cx| {
                            let Some(last) = rows_previous.len().checked_sub(1) else {
                                return;
                            };
                            let at = if now == 0 { last } else { now - 1 };
                            if let Some(row) = rows_previous.get(at) {
                                scroll_previous
                                    .scroll_to_item_strict(*row, ScrollStrategy::Center);
                            }
                            set(&previous, at, cx);
                        }),
                    ))
                    .child(probe(
                        "git-change-next",
                        Button::new("git-change-next", "Next").on_click(move |_, _, cx| {
                            let Some(last) = rows_next.len().checked_sub(1) else {
                                return;
                            };
                            let at = if now >= last { 0 } else { now + 1 };
                            if let Some(row) = rows_next.get(at) {
                                scroll_next.scroll_to_item_strict(*row, ScrollStrategy::Center);
                            }
                            set(&next, at, cx);
                        }),
                    )),
            )
            .child(framed(viewer, cx).h(px(240.))),
    ))
}

const BLAME_OLD: &str = "fn lift(c: Color) -> Color {\n    let a = c.mix(WHITE, 0.5);\n    a\n}\n";
const BLAME_NEW: &str = "fn lift(c: Color) -> Color {\n    let a = c.mix(WHITE, 0.6);\n    a\n}\n";

const HIGHLIGHT_OLD: &str =
    "fn lift(c: Color) -> Color {\n    // blend toward white\n    c.mix(WHITE, 0.5)\n}\n";
const HIGHLIGHT_NEW: &str =
    "fn lift(c: Color) -> Color {\n    // blend toward white\n    c.mix(WHITE, 0.6)\n}\n";

fn highlighter(_window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let highlighter: DiffHighlighter = Rc::new(|line, cx| {
        let colors = &cx.theme().colors;
        let keyword = Highlight {
            weight: Some(FontWeight::BOLD),
            ..Highlight::new(colors.accent)
        };
        let subject = Highlight {
            background: Some(colors.accent.opacity(0.14)),
            ..Highlight::new(colors.warning)
        };
        let comment = Highlight {
            italic: true,
            ..Highlight::new(colors.success)
        };
        let mut spans = Vec::new();
        if let Some(at) = line.find("//") {
            spans.push((at..line.len(), comment));
        }
        for (needle, highlight) in [("fn", keyword), ("WHITE", subject)] {
            for (at, _) in line.match_indices(needle) {
                spans.push((at..at + needle.len(), highlight));
            }
        }
        spans
    });
    section(
        "DiffViewer / Highlighter",
        "A host `DiffHighlighter` colors each line from its own span styles instead of the path's syntax; unset keeps the built-in syntax colors, and changing the handle measures the new styles again.",
        cx,
    )
    .child(probe(
        "git-diff-highlighter",
        div()
            .w(px(840.))
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(Caption::new("Path syntax"))
                    .child(
                        framed_in(
                            DiffViewer::new("git-highlight-syntax", "src/lift.rs", HIGHLIGHT_OLD, HIGHLIGHT_NEW),
                            px(840.),
                            cx,
                        )
                        .h(px(150.)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(Caption::new("Host highlighter"))
                    .child(
                        framed_in(
                            DiffViewer::new("git-highlight-host", "src/lift.rs", HIGHLIGHT_OLD, HIGHLIGHT_NEW)
                                .highlighter(highlighter),
                            px(840.),
                            cx,
                        )
                        .h(px(150.)),
                    ),
            ),
    ))
}

fn blame_entry(commit: &str, author: &str, when: &str, subject: &str, age: f32) -> Blame {
    Blame {
        commit: commit.into(),
        author: author.into(),
        when: when.into(),
        subject: subject.into(),
        age,
        avatar: None,
        timestamp: None,
        offset_minutes: 0,
    }
}

fn blame(_window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let layout = BlameLayout::new()
        .columns([BlameColumn::Author, BlameColumn::Date])
        .author(BlameAuthor::Name);
    let old_blame = BlameView::sparse(
        "git-diff-blame-old",
        BLAME_OLD,
        [Some(0), Some(1), Some(1), Some(0)],
        [
            blame_entry("5c21d9e", "Sam Ortiz", "5 days ago", "First palette", 1.0),
            blame_entry("2f8a1c4", "Mei Lin", "3 days ago", "Reserve room", 0.4),
        ],
    )
    .layout(layout.clone());
    let new_blame = BlameView::sparse(
        "git-diff-blame-new",
        BLAME_NEW,
        [Some(0), Some(1), Some(1), Some(0)],
        [
            blame_entry("5c21d9e", "Sam Ortiz", "5 days ago", "First palette", 1.0),
            blame_entry("9f2c1a4", "Ada Park", "1 day ago", "Lift colors", 0.15),
        ],
    )
    .layout(layout);
    section(
        "DiffViewer / Blame",
        "Optional per-side blame columns sit before the line numbers: old text on the left and new text on the right in split rows, while unified rows attribute each line to its side, preferring new.",
        cx,
    )
    .child(probe(
        "git-diff-blame",
        div()
            .w(px(840.))
            .flex()
            .flex_col()
            .gap_4()
            .child(
                framed_in(
                    DiffViewer::new("git-diff-blame-split", "src/palette.rs", BLAME_OLD, BLAME_NEW)
                        .layout(DiffLayout::Split)
                        .blame(DiffSide::Old, old_blame.clone())
                        .blame(DiffSide::New, new_blame.clone()),
                    px(840.),
                    cx,
                )
                .h(px(200.)),
            )
            .child(
                framed_in(
                    DiffViewer::new(
                        "git-diff-blame-unified",
                        "src/palette.rs",
                        BLAME_OLD,
                        BLAME_NEW,
                    )
                    .layout(DiffLayout::Unified)
                    .blame(DiffSide::Old, old_blame)
                    .blame(DiffSide::New, new_blame),
                    px(840.),
                    cx,
                )
                .h(px(200.)),
            ),
    ))
}

fn gutter(_window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    section(
        "DiffViewer / Gutter",
        "When `gutter_strip` is on, line numbers sit on the theme's sunken gutter strip at the left of each pane, in unified and split layouts.",
        cx,
    )
    .child(probe(
        "git-diff-gutter",
        row()
            .w(px(840.))
            .h(px(220.))
            .items_stretch()
            .gap_4()
            .child(framed_in(
                DiffViewer::new("git-gutter-unified", "src/total.rs", GUTTER_OLD, GUTTER_NEW)
                    .layout(DiffLayout::Unified)
                    .gutter_strip(true),
                px(400.),
                cx,
            ))
            .child(framed_in(
                DiffViewer::new("git-gutter-split", "src/total.rs", GUTTER_OLD, GUTTER_NEW)
                    .layout(DiffLayout::Split)
                    .gutter_strip(true),
                px(400.),
                cx,
            )),
    ))
}

const SPACING_OLD: &str =
    "fn total(items: &[i32]) -> i32 {\n    let base = items.len() as i32;\n    base + 1\n}\n";
const SPACING_NEW: &str =
    "fn total(items: &[i32]) -> i32 {\n    let base = items.len() as i32;\n    base + 2\n}\n";

fn adaptive_gutter(_window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let layout = BlameLayout::new()
        .columns([BlameColumn::Author])
        .author(BlameAuthor::Name);
    let old_blame = BlameView::sparse(
        "git-spacing-old",
        SPACING_OLD,
        [Some(0), Some(1), Some(1), Some(0)],
        [
            blame_entry("5c21d9e", "Sam Ortiz", "5 days ago", "First palette", 1.0),
            blame_entry("2f8a1c4", "Mei Lin", "3 days ago", "Reserve room", 0.4),
        ],
    )
    .layout(layout.clone());
    let new_blame = BlameView::sparse(
        "git-spacing-new",
        SPACING_NEW,
        [Some(0), Some(1), Some(1), Some(0)],
        [
            blame_entry("5c21d9e", "Sam Ortiz", "5 days ago", "First palette", 1.0),
            blame_entry("9f2c1a4", "Ada Park", "1 day ago", "Lift colors", 0.15),
        ],
    )
    .layout(layout);
    section(
        "DiffViewer / Gutter spacing",
        "A blame shell pads one code advance on both sides before its 1 px divider. `adaptive_gutter(true)` opts into the editor's compact gutter: padded number and fold cells, two-advance fold slots, and separated old/new numbers in unified rows; off by default.",
        cx,
    )
    .child(probe(
        "git-diff-gutter-spacing",
        div()
            .w(px(840.))
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(Caption::new("Blame shell"))
                    .child(
                        framed_in(
                            DiffViewer::new("git-gutter-blame", "src/total.rs", SPACING_OLD, SPACING_NEW)
                                .layout(DiffLayout::Split)
                                .blame(DiffSide::Old, old_blame)
                                .blame(DiffSide::New, new_blame),
                            px(840.),
                            cx,
                        )
                        .h(px(160.)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(Caption::new("Adaptive Split"))
                    .child(
                        framed_in(
                            DiffViewer::new(
                                "git-gutter-adaptive-split",
                                "src/total.rs",
                                SPACING_OLD,
                                SPACING_NEW,
                            )
                            .layout(DiffLayout::Split)
                            .gutter_strip(true)
                            .adaptive_gutter(true)
                            .code_folds(true),
                            px(840.),
                            cx,
                        )
                        .h(px(160.)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(Caption::new("Adaptive Unified"))
                    .child(
                        framed_in(
                            DiffViewer::new(
                                "git-gutter-adaptive-unified",
                                "src/total.rs",
                                SPACING_OLD,
                                SPACING_NEW,
                            )
                            .layout(DiffLayout::Unified)
                            .gutter_strip(true)
                            .adaptive_gutter(true)
                            .code_folds(true),
                            px(840.),
                            cx,
                        )
                        .h(px(160.)),
                    ),
            ),
    ))
}

fn find(_window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let spans = vec![
        FindSpan {
            side: DiffSide::Old,
            line: 2,
            range: 14..19,
            current: false,
        },
        FindSpan {
            side: DiffSide::Old,
            line: 2,
            range: 21..24,
            current: false,
        },
        FindSpan {
            side: DiffSide::New,
            line: 2,
            range: 21..24,
            current: true,
        },
    ];
    section(
        "DiffViewer / Find",
        "A query's search hits wash on their rows; the hit the owner stepped to is stronger than the rest.",
        cx,
    )
    .child(probe(
        "git-diff-find",
        framed(
            DiffViewer::new("git-diff-find", "src/lift.rs", FIND_OLD, FIND_NEW).find_spans(spans),
            cx,
        )
        .h(px(180.)),
    ))
}

fn caret(_window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    section(
        "DiffViewer / Caret",
        "Selectable diff text shows a blinking caret at the pressed glyph only when `show_caret(true)` is set; off by default, and the caret follows focus, clicks and selection in the theme's caret width and focus color.",
        cx,
    )
    .child(probe(
        "git-diff-caret",
        framed(
            DiffViewer::new("git-diff-caret", "src/lift.rs", CARET_OLD, CARET_NEW).show_caret(true),
            cx,
        )
        .h(px(180.)),
    ))
}

fn typography(_window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    section(
        "DiffViewer / Typography",
        "Each viewer sets its own code font, size, weight and leading; a viewer without them keeps the theme's monospace text and leading.",
        cx,
    )
    .child(probe(
        "git-diff-typography",
        row()
            .w(px(840.))
            .h(px(240.))
            .items_stretch()
            .gap_4()
            .child(framed_in(
                DiffViewer::new("git-type-theme", "src/lift.rs", TYPE_OLD, TYPE_NEW),
                px(400.),
                cx,
            ))
            .child(framed_in(
                DiffViewer::new("git-type-custom", "src/lift.rs", TYPE_OLD, TYPE_NEW)
                    .font_size(15.0)
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .line_height(1.3),
                px(400.),
                cx,
            )),
    ))
}

fn code_folds(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let folded = keep(
        "git-code-folds-state",
        || vec![(DiffSide::New, 1)],
        window,
        cx,
    );
    let now = folded.read(cx).clone();
    let toggle = folded.clone();
    section(
        "DiffViewer / Code folds",
        "JavaScript function blocks fold from gutter chevrons in split and unified diffs; a folded block hides its body rows and leaves its opening and closing lines in place.",
        cx,
    )
    .child(probe(
        "git-diff-code-folds",
        framed(
            DiffViewer::new("git-diff-code-folds", "src/user.js", FOLD_OLD, FOLD_NEW)
                .layout(DiffLayout::Split)
                .code_folds(true)
                .folded_code(now)
                .on_code_fold(move |side, line, _, cx| {
                    let mut next = toggle.read(cx).clone();
                    if let Some(index) = next.iter().position(|target| *target == (side, line)) {
                        next.remove(index);
                    } else {
                        next.push((side, line));
                    }
                    set(&toggle, next, cx)
                }),
            cx,
        )
        .h(px(260.)),
    ))
}

fn display(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let note = keep("git-display-note-state", || true, window, cx);
    let controls = keep("git-display-controls-state", || true, window, cx);
    let headers = keep("git-display-headers-state", || true, window, cx);
    let open = keep("git-display-open-state", Vec::<usize>::new, window, cx);
    let (note_now, controls_now, headers_now) =
        (*note.read(cx), *controls.read(cx), *headers.read(cx));
    let open_now = open.read(cx).clone();
    let (note_toggle, controls_toggle, headers_toggle) =
        (note.clone(), controls.clone(), headers.clone());
    let (unfold, collapse) = (open.clone(), open.clone());
    section(
        "DiffViewer / Display",
        "Toggle each display part on its own: the no-newline note, fold rows and controls (off expands all stretches), and hunk headers. All three default to on.",
        cx,
    )
    .child(probe(
        "git-diff-display-controls",
        row()
            .w(px(840.))
            .child(
                ToggleButton::new(
                    "git-display-note",
                    ToggleItem::new("note").label("No-newline note"),
                    note_now,
                )
                .on_toggle(move |on, _, cx| set(&note_toggle, on, cx)),
            )
            .child(
                ToggleButton::new(
                    "git-display-controls",
                    ToggleItem::new("controls").label("Fold controls"),
                    controls_now,
                )
                .on_toggle(move |on, _, cx| set(&controls_toggle, on, cx)),
            )
            .child(
                ToggleButton::new(
                    "git-display-headers",
                    ToggleItem::new("headers").label("Hunk headers"),
                    headers_now,
                )
                .on_toggle(move |on, _, cx| set(&headers_toggle, on, cx)),
            )
    ))
    .child(probe(
        "git-diff-display",
        framed(
            DiffViewer::new("git-diff-display", "src/palette.rs", DISPLAY_OLD, DISPLAY_NEW)
                .layout(DiffLayout::Unified)
                .no_newline_note(note_now)
                .fold_controls(controls_now)
                .hunk_headers(headers_now)
                .open(open_now)
                .on_open(move |stretch, _, cx| {
                    let mut next = unfold.read(cx).clone();
                    next.push(stretch);
                    set(&unfold, next, cx)
                })
                .on_close(move |stretch, _, cx| {
                    let mut next = collapse.read(cx).clone();
                    next.retain(|open| *open != stretch);
                    set(&collapse, next, cx)
                }),
            cx,
        )
        .h(px(620.)),
    ))
}

const BASE: &str =
    "fn lift(color: Color) -> Color {\n    color.mix(WHITE, 0.5)\n}\n\nfn keep() {}\n";
const OURS: &str =
    "fn lift(color: Color) -> Color {\n    color.mix(WHITE, 0.6)\n}\n\nfn keep() {}\n";
const THEIRS: &str = "fn lift(color: Color) -> Color {\n    color.mix(WHITE, LIFT)\n}\n\nfn keep() { log::info!(\"kept\") }\n";

const MARKED: &str = "fn lift(color: Color) -> Color {\n<<<<<<< HEAD\n    color.mix(WHITE, 0.6)\n=======\n    color.mix(WHITE, LIFT)\n>>>>>>> feature/lift\n}\n\nfn keep() { log::info!(\"kept\") }\n";

pub fn merges(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let takes = keep("git-takes", Vec::<Option<Take>>::new, window, cx);
    let marked = keep("git-marked", || SharedString::from(MARKED), window, cx);
    let (now_takes, now_marked) = (takes.read(cx).clone(), marked.read(cx).clone());
    let (take, settle) = (takes.clone(), marked.clone());
    section(
        "ThreeWayMerge / ConflictResolver",
        "Ours, the base and theirs side by side: clean changes merge themselves, each conflict waits for a side, and the result shows what is still open. In a file with markers, each conflict offers the current change, the incoming one, or both.",
        cx,
    )
    .child(
        div().w(px(840.)).h(px(320.)).child(
            ThreeWayMerge::new("git-merge", ["main", "base", "feature/lift"], Rc::new(regions(BASE, OURS, THEIRS)))
                .takes(now_takes)
                .on_take(move |conflict, side, _, cx| {
                    let mut next = take.read(cx).clone();
                    if next.len() <= conflict {
                        next.resize(conflict + 1, None);
                    }
                    next[conflict] = Some(side);
                    set(&take, next, cx)
                }),
        ),
    )
    .child(
        div().w(px(840.)).child(
            ConflictResolver::new("git-conflicts", now_marked)
                .on_resolve(move |text, _, cx| set(&settle, SharedString::from(text), cx)),
        ),
    )
}
