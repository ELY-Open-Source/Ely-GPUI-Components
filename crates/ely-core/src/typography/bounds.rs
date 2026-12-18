use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

/// The word around `offset`, for double-click selection.
pub(crate) fn word_at(text: &str, offset: usize) -> Range<usize> {
    let offset = text.floor_char_boundary(offset.min(text.len()));
    if let Some((ix, word)) = text
        .split_word_bound_indices()
        .find(|(ix, word)| *ix <= offset && offset < ix + word.len())
    {
        return ix..ix + word.len();
    }
    text.split_word_bound_indices()
        .find(|(ix, word)| *ix < offset && offset == ix + word.len())
        .map_or(offset..offset, |(ix, word)| ix..ix + word.len())
}

/// Start of the line holding `offset`.
pub(crate) fn line_start(text: &str, offset: usize) -> usize {
    let offset = text.floor_char_boundary(offset.min(text.len()));
    text[..offset].rfind('\n').map_or(0, |ix| ix + 1)
}

/// End of the line holding `offset`.
pub(crate) fn line_end(text: &str, offset: usize) -> usize {
    let offset = text.floor_char_boundary(offset.min(text.len()));
    text[offset..]
        .find('\n')
        .map_or(text.len(), |ix| offset + ix)
}

#[cfg(test)]
mod tests {
    use super::{line_end, line_start, word_at};

    #[test]
    fn words_cover_the_run_at_the_offset() {
        let text = "hello  brave, new";
        assert_eq!(word_at(text, 0), 0..5);
        assert_eq!(word_at(text, 8), 7..12);
        assert_eq!(word_at(text, text.len()), 14..17, "the last run");
        assert_eq!(word_at("hello ", 6), 5..6, "spaces at the end");
        assert_eq!(word_at("", 0), 0..0);
    }

    #[test]
    fn lines_span_between_newlines() {
        let text = "one\ntwo\nthree";
        assert_eq!(line_start(text, 5), 4);
        assert_eq!(line_end(text, 5), 7);
        assert_eq!(line_start(text, 0), 0);
        assert_eq!(line_end(text, 3), 3);
        assert_eq!(line_start(text, text.len()), 8);
        assert_eq!(line_end(text, text.len()), 13);
    }
}
