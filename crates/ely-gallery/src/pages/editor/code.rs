use ely_gpui_component::{
    buttons::{Button, SegmentedControl},
    editor::{
        CodeEditor, CodeLens, CursorShape, Diagnostic, DiffHunk, GhostText, GitMark, InlayHint,
        LineNumbers, VimMode, VimModeIndicator,
    },
    git::{
        Blame, BlameAlignment, BlameAuthor, BlameColumn, BlameLayout, BlameTime, BlameView,
        BlameWidth,
    },
    navigation::{Breadcrumb, Crumb},
    primitives::Severity,
    theme::{ActiveTheme, Radius},
    typography::{Caption, format},
};
use gpui::{
    App, Div, Entity, FontWeight, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
};
use jiff::SignedDuration;

use crate::{
    probe::probe,
    ui::{keep, row, section, set},
};

/// The code the editors open with.
pub(super) const SAMPLE: &str = r#"use std::collections::HashMap;

/// A palette of named colors, looked up by the component that paints.
pub struct Palette {
    colors: HashMap<String, Color>,
    fallback: Color,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
}

impl Palette {
    pub fn new(fallback: Color) -> Self {
        Self {
            colors: HashMap::new(),
            fallback,
        }
    }

    pub fn insert(&mut self, name: &str, color: Color) {
        self.colors.insert(name.to_string(), color);
    }

    /// The color for `name`, blended toward white by `lift`.
    pub fn lookup(&self, name: &str, lift: f32) -> Color {
        let base = self.colors.get(name).copied().unwrap_or(self.fallback);
        match lift {
            lift if lift <= 0.0 => base,
            lift if lift >= 1.0 => Color { red: 1.0, green: 1.0, blue: 1.0 },
            lift => Color {
                red: base.red + (1.0 - base.red) * lift,
                green: base.green + (1.0 - base.green) * lift,
                blue: base.blue + (1.0 - base.blue) * lift,
            },
        }
    }
}

fn main() {
    let mut palette = Palette::new(Color { red: 0.1, green: 0.1, blue: 0.1 });
    palette.insert("accent", Color { red: 0.21, green: 0.45, blue: 0.73 });
    let tints: Vec<Color> = (0..5u8).map(|step| palette.lookup("accent", step as f32 / 4.0)).collect();
    let count: u32 = tints.len();
    let spare = 12;
    println!("{count} tints of accent, the last {:?}", tints.last());
}
"#;

/// The byte where `needle` first starts in `text`.
pub(super) fn at(text: &str, needle: &str) -> usize {
    text.find(needle)
        .unwrap_or_else(|| panic!("{needle:?} is in the sample"))
}

/// The line `needle` first sits on in `text`.
fn line_of(text: &str, needle: &str) -> usize {
    text[..at(text, needle)].matches('\n').count()
}

/// A bordered box an editor fills.
pub(super) fn framed(width: f32, height: f32, cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .w(px(width))
        .h(px(height))
        .rounded(theme.radius(Radius::Md))
        .border_1()
        .border_color(theme.colors.border)
        .overflow_hidden()
}

fn main_editor(window: &mut Window, cx: &mut App) -> Entity<CodeEditor> {
    window.use_keyed_state("editor-main", cx, |window, cx| {
        let mut editor = CodeEditor::new(SAMPLE, window, cx)
            .language("Rust")
            .gutter_strip(true)
            .minimap()
            .sticky_scroll()
            .rainbow_brackets()
            .rulers([100]);
        let map = at(SAMPLE, "HashMap;");
        let len = at(SAMPLE, "tints.len();");
        let spare = at(SAMPLE, "spare");
        let step = at(SAMPLE, "step as f32");
        editor.set_diagnostics(
            vec![
                Diagnostic {
                    range: map..map + 7,
                    severity: Severity::Info,
                    message: "a BTreeMap keeps a steady order".into(),
                },
                Diagnostic {
                    range: spare..spare + 5,
                    severity: Severity::Warning,
                    message: "unused variable: `spare`".into(),
                },
                Diagnostic {
                    range: len..len + 11,
                    severity: Severity::Danger,
                    message: "mismatched types: expected `u32`, found `usize`".into(),
                },
            ],
            cx,
        );
        editor.set_inlay_hints(
            vec![
                InlayHint {
                    offset: at(SAMPLE, "let base") + 8,
                    text: ": Color".into(),
                },
                InlayHint {
                    offset: at(SAMPLE, "\"accent\", step"),
                    text: "name: ".into(),
                },
                InlayHint {
                    offset: step,
                    text: "lift: ".into(),
                },
            ],
            cx,
        );
        editor.set_code_lenses(
            vec![CodeLens {
                line: line_of(SAMPLE, "    pub fn lookup"),
                items: vec!["3 references".into(), "Run test".into(), "Debug".into()],
            }],
            cx,
        );
        let main = line_of(SAMPLE, "fn main");
        editor.set_git_marks(
            vec![
                (main + 2, GitMark::Added),
                (main + 3, GitMark::Modified),
                (4, GitMark::Deleted),
            ],
            cx,
        );
        editor.toggle_breakpoint(main + 3, cx);
        editor
    })
}

pub fn editor(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let editor = main_editor(window, cx);
    let (line, column) = editor.read(cx).position();
    let crumbs = Breadcrumb::new(
        "editor-crumbs",
        [
            Crumb::new("src", "src"),
            Crumb::new("palette", "palette.rs"),
            Crumb::new("impl", "impl Palette"),
            Crumb::new("lookup", "lookup"),
        ],
    );
    section(
        "CodeEditor / EditorGutter / LineNumbers / FoldingControl / Minimap / Ruler / IndentGuide / BracketMatcher / RainbowBrackets / MultiCursor / SelectionHighlight / StickyScroll / Breadcrumb / InlayHints / CodeLens / InlineDecoration",
        "Rust, colored as it reads. The gutter holds breakpoints, problems, numbers, folds and git marks (on the theme's sunken strip when `gutter_strip` is enabled), and the blocks around the top line stay pinned as it scrolls. Cmd-D selects the next match, Cmd-Alt-Down adds a cursor, Alt-click adds one anywhere, Cmd-/ comments, Tab indents.",
        cx,
    )
    .child(crumbs)
    .child(probe("editor-main", framed(840.0, 460.0, cx).child(editor)))
    .child(Caption::new(format!("Ln {line}, Col {column}")))
}

pub fn looks(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let shape = keep("editor-shape", || CursorShape::Block, window, cx);
    let numbers = keep("editor-numbers", || LineNumbers::Relative, window, cx);
    let (now_shape, now_numbers) = (*shape.read(cx), *numbers.read(cx));
    let editor = window.use_keyed_state("editor-looks", cx, |window, cx| {
        CodeEditor::new(&SAMPLE[..at(SAMPLE, "impl Palette")], window, cx)
            .language("Rust")
            .show_whitespace()
    });
    editor.update(cx, |editor, cx| {
        editor.set_cursor_shape(now_shape, cx);
        editor.set_line_numbers(now_numbers, cx);
    });
    let (pick_shape, pick_numbers) = (shape.clone(), numbers.clone());
    let shapes = SegmentedControl::new(
        "editor-shapes",
        match now_shape {
            CursorShape::Line => "line",
            CursorShape::Block => "block",
            CursorShape::Underline => "underline",
        },
    )
    .segment("line", "Line", None)
    .segment("block", "Block", None)
    .segment("underline", "Underline", None)
    .on_change(move |key, _, cx| {
        let shape = match key.as_ref() {
            "line" => CursorShape::Line,
            "underline" => CursorShape::Underline,
            _ => CursorShape::Block,
        };
        set(&pick_shape, shape, cx)
    });
    let counting = SegmentedControl::new(
        "editor-counting",
        match now_numbers {
            LineNumbers::Absolute => "absolute",
            LineNumbers::Relative => "relative",
            LineNumbers::Hidden => "hidden",
        },
    )
    .segment("absolute", "Absolute", None)
    .segment("relative", "Relative", None)
    .segment("hidden", "Hidden", None)
    .on_change(move |key, _, cx| {
        let numbers = match key.as_ref() {
            "absolute" => LineNumbers::Absolute,
            "hidden" => LineNumbers::Hidden,
            _ => LineNumbers::Relative,
        };
        set(&pick_numbers, numbers, cx)
    });
    section(
        "WhitespaceRenderer / CursorRenderer",
        "Dots for spaces, and the cursor as a line, a block or an underline; it blinks, and holds still under reduced motion. Numbers count from the top or from the cursor.",
        cx,
    )
    .child(row().gap_4().child(shapes).child(counting))
    .child(framed(840.0, 260.0, cx).child(editor))
}

const CARET_SAMPLE: &str = "fn lift(c: Color) -> Color {\n    c.mix(WHITE, 0.5)\n}\n";

pub fn caret(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let shown = window.use_keyed_state("editor-caret-visible", cx, |window, cx| {
        CodeEditor::new(CARET_SAMPLE, window, cx).language("Rust")
    });
    let hidden = window.use_keyed_state("editor-caret-hidden", cx, |window, cx| {
        CodeEditor::new(CARET_SAMPLE, window, cx)
            .language("Rust")
            .show_caret(false)
    });
    section(
        "CodeEditor / Caret",
        "The blinking caret shows by default; `show_caret(false)` hides it while focus, selection and navigation still work and nothing blinks.",
        cx,
    )
    .child(
        row()
            .gap_4()
            .items_start()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(Caption::new("Default: caret shown"))
                    .child(probe("editor-caret-visible", framed(400.0, 180.0, cx).child(shown))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(Caption::new("show_caret(false): caret hidden"))
                    .child(probe("editor-caret-hidden", framed(400.0, 180.0, cx).child(hidden))),
            ),
    )
}

const TYPE_SAMPLE: &str = "fn lift(c: Color) -> Color {\n    c.mix(WHITE, 0.5)\n}\n";

pub fn typography(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let plain = window.use_keyed_state("editor-type-plain", cx, |window, cx| {
        CodeEditor::new(TYPE_SAMPLE, window, cx).language("Rust")
    });
    let custom = window.use_keyed_state("editor-type-custom", cx, |window, cx| {
        CodeEditor::new(TYPE_SAMPLE, window, cx)
            .language("Rust")
            .font_size(15.0)
            .font_weight(FontWeight::MEDIUM)
            .line_height(1.3)
    });
    section(
        "CodeEditor / Typography",
        "Each editor sets its own code font, size, weight and leading; an editor without them keeps the theme's monospace text and leading.",
        cx,
    )
    .child(
        row()
            .gap_4()
            .items_start()
            .child(framed(400.0, 180.0, cx).child(plain))
            .child(framed(400.0, 180.0, cx).child(custom)),
    )
}

pub fn wrapping(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let wrap = keep("editor-wrap", || true, window, cx);
    let on = *wrap.read(cx);
    let editor = window.use_keyed_state("editor-wrapping", cx, |window, cx| {
        let ramp: Vec<String> = (0..40).map(|step| format!("{:.3}", step as f32 / 40.0)).collect();
        let text = format!(
            "fn main() {{\n    let ramp: [f32; 40] = [{}];\n\tlet tints: Vec<Color> = ramp.iter().map(|lift| palette.lookup(\"accent\", *lift)).filter(|tint| tint.red < 0.9 && tint.green < 0.9 && tint.blue < 0.9).collect();\n}}\n",
            ramp.join(", ")
        );
        CodeEditor::new(text, window, cx).language("Rust")
    });
    editor.update(cx, |editor, cx| editor.set_soft_wrap(on, cx));
    let toggle = SegmentedControl::new("editor-wrap", if on { "on" } else { "off" })
        .segment("off", "No wrap", None)
        .segment("on", "Wrap", None)
        .on_change(move |key, _, cx| set(&wrap, key.as_ref() == "on", cx));
    section(
        "CodeEditor (Soft wrap)",
        "Long lines break at the row width after the last fitting space or glyph, leaving wrapped gutters blank. Up, Down and Page step by row; Home and End hit the row edge first. Off keeps long lines on one row and clips them at the edge.",
        cx,
    )
    .child(row().child(toggle))
    .child(framed(560.0, 220.0, cx).child(editor))
}

const TAB_SAMPLE: &str = "fn main() {\n\tlet widths = [2, 4];\n\tfor width in widths {\n\t\tprintln!(\"{width}\");\n\t}\n}\n";

pub fn tabs(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let editor = window.use_keyed_state("editor-tabs", cx, |window, cx| {
        CodeEditor::new(TAB_SAMPLE, window, cx)
            .language("Rust")
            .tab_size(2)
    });
    section(
        "CodeEditor (Tab stops)",
        "Tabs expand to the editor's tab size when measured, wrapped, painted and hit-tested; syntax colors, selections, carets and indent guides follow the stops. This editor sets two-column stops.",
        cx,
    )
    .child(framed(560.0, 220.0, cx).child(editor))
}

pub fn changes(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let text = &SAMPLE[at(SAMPLE, "impl Palette")..at(SAMPLE, "fn main")];
    let editor = window.use_keyed_state("editor-changes", cx, |window, cx| {
        let mut editor = CodeEditor::new(text, window, cx).language("Rust");
        editor.set_diff(
            vec![DiffHunk {
                line: line_of(text, "        let base"),
                added: 1,
                removed: vec!["        let base = self.colors[name];".into()],
            }],
            cx,
        );
        let end = at(text, "        match lift");
        editor.set_ghost_text(
            Some(GhostText {
                offset: end,
                text: "        // a lift past one stays white\n".into(),
            }),
            cx,
        );
        let cursor = end..end;
        editor.select([cursor], cx);
        editor
    });
    let readonly = window.use_keyed_state("editor-readonly", cx, |window, cx| {
        CodeEditor::new(&SAMPLE[..at(SAMPLE, "impl Palette")], window, cx)
            .language("Rust")
            .read_only()
    });
    let quiet = window.use_keyed_state("editor-preview", cx, |window, cx| {
        CodeEditor::new(&SAMPLE[..at(SAMPLE, "impl Palette")], window, cx)
            .language("Rust")
            .read_only()
            .read_only_notice(false)
            .gutter_strip(true)
            .adaptive_gutter(true)
    });
    let open = editor.read(cx).chat_line().is_some();
    let chat_editor = editor.clone();
    let toggle = Button::new(
        "editor-chat",
        if open {
            "Close inline chat"
        } else {
            "Open inline chat"
        },
    )
    .on_click(move |_, window, cx| {
        chat_editor.update(cx, |editor, cx| {
            let next = editor.chat_line().is_none().then_some(3);
            editor.set_chat(next, window, cx)
        })
    });
    section(
        "InlineDiff / GhostText / InlineChat / ReadOnlyBanner / VimModeIndicator",
        "A changed line under the one it replaced; a suggestion in grey that Tab takes; a prompt between lines; a banner over code that cannot change here, and a preview that leaves the banner out and fits its gutter to the marks it has; and the mode of a modal editor.",
        cx,
    )
    .child(row().child(toggle))
    .child(framed(840.0, 300.0, cx).child(editor))
    .child(framed(840.0, 180.0, cx).child(readonly))
    .child(framed(840.0, 180.0, cx).child(quiet))
    .child(
        row()
            .gap_4()
            .child(VimModeIndicator::new(VimMode::Normal))
            .child(VimModeIndicator::new(VimMode::Insert))
            .child(VimModeIndicator::new(VimMode::Visual).pending("d2"))
            .child(VimModeIndicator::new(VimMode::Replace)),
    )
}

const BLAME_SAMPLE: &str = "fn lift(color: Color, amount: f32) -> Color {\n    let base = color.on_surface();\n    base.mix(WHITE, amount.clamp(0.0, 1.0))\n}";

fn blame_entries() -> Vec<Blame> {
    let now = format::now();
    vec![
        Blame {
            commit: "a1b2c3d".into(),
            author: "Mei Lin".into(),
            when: "2 h ago".into(),
            subject: "Lift palette colors toward white".into(),
            age: 0.1,
            avatar: None,
            timestamp: Some(now - SignedDuration::from_hours(2)),
            offset_minutes: 480,
        },
        Blame {
            commit: "b2c3d4e".into(),
            author: "Ada Park".into(),
            when: "3 days ago".into(),
            subject: "Keep fallback color for missing entries".into(),
            age: 0.7,
            avatar: None,
            timestamp: Some(now - SignedDuration::from_hours(72)),
            offset_minutes: -300,
        },
        Blame {
            commit: "c3d4e5f".into(),
            author: "Mei Lin".into(),
            when: "5 h ago".into(),
            subject: "Clamp lift in the public helper".into(),
            age: 0.3,
            avatar: None,
            timestamp: Some(now - SignedDuration::from_hours(5)),
            offset_minutes: 480,
        },
    ]
}

fn blame_layout(
    columns: &SharedString,
    author: &SharedString,
    time: &SharedString,
    alignment: &SharedString,
    subject: &SharedString,
) -> BlameLayout {
    BlameLayout::new()
        .columns(match columns.as_ref() {
            "date-author-subject" => {
                vec![BlameColumn::Date, BlameColumn::Author, BlameColumn::Subject]
            }
            "author-date" => vec![BlameColumn::Author, BlameColumn::Date],
            "date-author" => vec![BlameColumn::Date, BlameColumn::Author],
            _ => vec![BlameColumn::Author, BlameColumn::Date, BlameColumn::Subject],
        })
        .author(match author.as_ref() {
            "avatar" => BlameAuthor::Avatar,
            "both" => BlameAuthor::AvatarAndName,
            _ => BlameAuthor::Name,
        })
        .time(match time.as_ref() {
            "relative" => BlameTime::Relative,
            _ => BlameTime::Absolute,
        })
        .alignment(match alignment.as_ref() {
            "natural" => BlameAlignment::Natural,
            _ => BlameAlignment::Columns,
        })
        .subject_width(match subject.as_ref() {
            "max" => BlameWidth::Max(24),
            _ => BlameWidth::Full,
        })
}

fn blame_view(layout: BlameLayout, blames: &[Blame]) -> BlameView {
    let owners: Vec<Option<usize>> = (0..BLAME_SAMPLE.lines().count())
        .map(|line| (line < blames.len()).then_some(line))
        .collect();
    BlameView::sparse(
        "editor-blame-view",
        BLAME_SAMPLE,
        owners,
        blames.iter().cloned(),
    )
    .layout(layout)
}

#[derive(Clone)]
struct BlameStory {
    editor: Entity<CodeEditor>,
    columns: Entity<SharedString>,
    author: Entity<SharedString>,
    time: Entity<SharedString>,
    alignment: Entity<SharedString>,
    subject: Entity<SharedString>,
    blames: Entity<Vec<Blame>>,
}

impl BlameStory {
    fn apply(&self, cx: &mut App) {
        let layout = blame_layout(
            self.columns.read(cx),
            self.author.read(cx),
            self.time.read(cx),
            self.alignment.read(cx),
            self.subject.read(cx),
        );
        let view = blame_view(layout, self.blames.read(cx));
        self.editor.update(cx, |editor, cx| {
            editor.set_gutter_column(Some(Box::new(view)), cx);
        });
    }
}

pub fn blame(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let columns = keep(
        "editor-blame-columns",
        || SharedString::from("author-date-subject"),
        window,
        cx,
    );
    let author = keep(
        "editor-blame-author",
        || SharedString::from("name"),
        window,
        cx,
    );
    let time = keep(
        "editor-blame-time",
        || SharedString::from("absolute"),
        window,
        cx,
    );
    let alignment = keep(
        "editor-blame-alignment",
        || SharedString::from("columns"),
        window,
        cx,
    );
    let subject = keep(
        "editor-blame-subject",
        || SharedString::from("full"),
        window,
        cx,
    );
    let blames = keep("editor-blame-data", blame_entries, window, cx);
    let (column_key, author_key, time_key, alignment_key, subject_key) = (
        columns.read(cx).clone(),
        author.read(cx).clone(),
        time.read(cx).clone(),
        alignment.read(cx).clone(),
        subject.read(cx).clone(),
    );
    let initial_layout = blame_layout(
        &column_key,
        &author_key,
        &time_key,
        &alignment_key,
        &subject_key,
    );
    let initial_view = blame_view(initial_layout, blames.read(cx));
    let editor = window.use_keyed_state("editor-blame", cx, |window, cx| {
        CodeEditor::new(BLAME_SAMPLE, window, cx)
            .language("Rust")
            .read_only()
            .read_only_notice(false)
            .gutter_column(initial_view)
    });
    let story = BlameStory {
        editor: editor.clone(),
        columns,
        author,
        time,
        alignment,
        subject,
        blames,
    };
    let column_control = {
        let story = story.clone();
        SegmentedControl::new("editor-blame-columns", column_key)
            .segment("author-date-subject", "Author, Date, Subject", None)
            .segment("date-author-subject", "Date, Author, Subject", None)
            .segment("author-date", "Author, Date", None)
            .segment("date-author", "Date, Author", None)
            .on_change(move |key, _, cx| {
                set(&story.columns, key.clone(), cx);
                story.apply(cx);
            })
    };
    let author_control = {
        let story = story.clone();
        SegmentedControl::new("editor-blame-author", author_key)
            .segment("name", "Name", None)
            .segment("avatar", "Avatar", None)
            .segment("both", "Both", None)
            .on_change(move |key, _, cx| {
                set(&story.author, key.clone(), cx);
                story.apply(cx);
            })
    };
    let time_control = {
        let story = story.clone();
        SegmentedControl::new("editor-blame-time", time_key)
            .segment("absolute", "Absolute", None)
            .segment("relative", "Relative", None)
            .on_change(move |key, _, cx| {
                set(&story.time, key.clone(), cx);
                story.apply(cx);
            })
    };
    let alignment_control = {
        let story = story.clone();
        SegmentedControl::new("editor-blame-alignment", alignment_key)
            .segment("columns", "Columns", None)
            .segment("natural", "Natural", None)
            .on_change(move |key, _, cx| {
                set(&story.alignment, key.clone(), cx);
                story.apply(cx);
            })
    };
    let subject_control = {
        let story = story.clone();
        SegmentedControl::new("editor-blame-subject", subject_key)
            .segment("full", "Full subject", None)
            .segment("max", "Subject max 24", None)
            .on_change(move |key, _, cx| {
                set(&story.subject, key.clone(), cx);
                story.apply(cx);
            })
    };
    section(
        "CodeEditor / Blame",
        "A BlameView mounted on CodeEditor's gutter column: author and date order, with or without the subject last; absolute or relative dates; an author's name, avatar or both; aligned or natural columns; and a full subject or one capped at 24 cells.",
        cx,
    )
    .child(column_control)
    .child(
        row()
            .child(author_control)
            .child(time_control)
            .child(alignment_control)
            .child(subject_control),
    )
    .child(framed(840.0, 220.0, cx).child(editor))
}
