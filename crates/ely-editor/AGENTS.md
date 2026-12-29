# AGENTS.md: ely-editor

Rules for `ely-editor`, on top of the root `AGENTS.md` and `crates/ely-core/AGENTS.md`.

## Stack

- `unicode-segmentation` (MIT OR Apache-2.0) finds grapheme cluster boundaries for cursor movement, word ranges, edits and visual column math.
- `unicode-width` (MIT OR Apache-2.0) measures grapheme, wide glyph and tab visual columns for vertical movement and minimap spans.

## Rules

- A find box is `editor::FindWidget`, over code, a terminal or a document's pages. It shows the replace fold and the option toggles only when the owner handles them.
- Editor rows read their text through `CodeEditor::row_text`: a multi-line ghost cuts its line, and the rest follows the ghost's last line.
