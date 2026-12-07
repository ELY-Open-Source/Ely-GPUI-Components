//! The house rules read from text: each scan takes a file's path and contents and names the lines that break a rule.

use std::sync::LazyLock;

use regex::{Regex, bytes};

/// The most lines a hand-written source file may hold.
pub const SOURCE_LINES: usize = 1000;
/// Past this many lines a file draws a warning.
pub const WARN_LINES: usize = 800;
/// The root AGENTS.md's size cap, in bytes.
pub const AGENTS_BYTES: usize = 10240;
const RULE_CHARS: usize = 300;

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("a scan's pattern is a constant")
}

static COMMENT: LazyLock<Regex> = LazyLock::new(|| regex(r"^[[:space:]]*//([^/!]|$|//)"));
static ANY_COMMENT: LazyLock<Regex> = LazyLock::new(|| regex(r"^[[:space:]]*//"));
static RAW_PX: LazyLock<Regex> = LazyLock::new(|| regex(r"(^|[^.[:alnum:]_])px\("));
static OTHER_LIST: LazyLock<Regex> =
    LazyLock::new(|| regex(r"^[*+][ \t]|^[0-9]+[.)]([ \t]|$)|^-\t|^-$"));
static NOW: LazyLock<Regex> =
    LazyLock::new(|| regex(r"(Timestamp|Zoned|SystemTime)::now([^_[:alnum:]]|$)"));
static NOW_ALLOWED: LazyLock<Regex> =
    LazyLock::new(|| regex(r"/tests/|tests\.rs:|typography/format\.rs:|:[0-9]+:[[:space:]]*//"));
static INSTANT: LazyLock<bytes::Regex> = LazyLock::new(|| {
    bytes::Regex::new(r"(?-u)(^|[^_[:alnum:]])time::(Instant|\{[^}]*Instant)")
        .expect("a scan's pattern is a constant")
});

/// A file's line count.
pub fn lines(text: &str) -> usize {
    text.lines().count()
}

/// Plain `//` comments that run past one line; `///` and `//!` may.
pub fn stacked_comments(path: &str, text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut previous = false;
    for (index, line) in text.lines().enumerate() {
        let comment = COMMENT.is_match(line);
        if comment && previous {
            found.push(format!("{path}:{}", index + 1));
        }
        previous = comment;
    }
    found
}

/// The root AGENTS.md's form: each rule one `- ` line of at most 300 characters, no other list form.
pub fn agents_form(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rule = false;
    for (index, line) in text.lines().enumerate() {
        let at = index + 1;
        if line.starts_with(|first: char| first.is_ascii_whitespace()) {
            found.push(format!("AGENTS.md:{at}: an indented line"));
            rule = false;
        } else if OTHER_LIST.is_match(line) {
            found.push(format!(
                "AGENTS.md:{at}: a rule is one line starting with - and a space"
            ));
            rule = false;
        } else if line.starts_with("- ") {
            let length = line.chars().count();
            if length > RULE_CHARS {
                found.push(format!("AGENTS.md:{at}: {length} characters"));
            }
            rule = true;
        } else if line.is_empty() || line.starts_with('#') {
            rule = false;
        } else {
            if rule {
                found.push(format!("AGENTS.md:{at}: a rule runs onto a second line"));
            }
            rule = false;
        }
    }
    found
}

/// Raw `px(` in a component, comments and the file's tests aside.
pub fn raw_px(path: &str, text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.contains("#[cfg(test)]") {
            break;
        }
        if !ANY_COMMENT.is_match(line) && RAW_PX.is_match(line) {
            found.push(format!("{path}:{}: {line}", index + 1));
        }
    }
    found
}

/// Lines that hold `needle`.
pub fn holding(path: &str, text: &str, needle: &str) -> Vec<String> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| line.contains(needle))
        .map(|(index, line)| format!("{path}:{}:{line}", index + 1))
        .collect()
}

/// A read of the clock outside `typography::format`, tests and comments aside.
pub fn clock_reads(path: &str, text: &str) -> Vec<String> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| NOW.is_match(line))
        .map(|(index, line)| format!("{path}:{}:{line}", index + 1))
        .filter(|hit| !NOW_ALLOWED.is_match(hit))
        .collect()
}

/// std's `Instant`, which panics in the browser, in any file's bytes.
pub fn std_instants(path: &str, contents: &[u8]) -> Vec<String> {
    contents
        .split(|byte| *byte == b'\n')
        .enumerate()
        .filter(|(_, line)| INSTANT.is_match(line))
        .map(|(index, line)| format!("{path}:{}:{}", index + 1, String::from_utf8_lossy(line)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_plain_comment_line_is_named_and_doc_comments_are_not() {
        let text = "// one\n// two\n// three\nfn a() {}\n/// doc\n/// more\n//! inner\n//! more\n";
        assert_eq!(stacked_comments("a.rs", text), ["a.rs:2", "a.rs:3"]);
        assert_eq!(
            stacked_comments("a.rs", "// one\nlet a = 1; // two\n// three\n"),
            [] as [&str; 0]
        );
    }

    #[test]
    fn agents_rules_hold_one_dash_line_each() {
        let long = format!("- {}", "字".repeat(299));
        let text = format!(
            "# Title\n\nProse.\n\n- a rule\n\n1. numbered\n* star\n  indented\n- one\nrunning on\n{long}\n"
        );
        assert_eq!(
            agents_form(&text),
            [
                "AGENTS.md:7: a rule is one line starting with - and a space",
                "AGENTS.md:8: a rule is one line starting with - and a space",
                "AGENTS.md:9: an indented line",
                "AGENTS.md:11: a rule runs onto a second line",
                "AGENTS.md:12: 301 characters",
            ]
        );
        assert_eq!(
            agents_form(&format!("- {}\n", "字".repeat(298))),
            [] as [&str; 0]
        );
    }

    #[test]
    fn raw_px_stops_at_the_tests_and_passes_comments_and_methods() {
        let text = "let a = px(4.0);\n// px(1.0)\nlet b = x.px(2.0);\nlet c = my_px(3.0);\nf(px(5.));\n#[cfg(test)]\nlet d = px(6.0);\n";
        assert_eq!(
            raw_px("a.rs", text),
            ["a.rs:1: let a = px(4.0);", "a.rs:5: f(px(5.));"]
        );
    }

    #[test]
    fn clock_reads_pass_tests_the_format_module_and_comments() {
        let line = "let t = Timestamp::now();\n";
        assert_eq!(
            clock_reads("crates/a/src/b.rs", line),
            ["crates/a/src/b.rs:1:let t = Timestamp::now();"]
        );
        assert_eq!(
            clock_reads("crates/a/src/tests/b.rs", line),
            [] as [&str; 0]
        );
        assert_eq!(clock_reads("crates/a/src/tests.rs", line), [] as [&str; 0]);
        assert_eq!(
            clock_reads("crates/ely-core/src/typography/format.rs", line),
            [] as [&str; 0]
        );
        assert_eq!(
            clock_reads(
                "a.rs",
                "  // Zoned::now() is frozen\nSystemTime::now_or(1);\n"
            ),
            [] as [&str; 0]
        );
    }

    #[test]
    fn std_instants_are_named_and_web_time_passes() {
        let text = b"use std::time::Instant;\nuse web_time::Instant;\nuse std::time::{Duration, Instant};\n";
        assert_eq!(
            std_instants("a.rs", text),
            [
                "a.rs:1:use std::time::Instant;",
                "a.rs:3:use std::time::{Duration, Instant};"
            ]
        );
    }

    #[test]
    fn lines_and_needles_count_by_line() {
        assert_eq!(lines("a\nb\nc\n"), 3);
        assert_eq!(lines(&"x\n".repeat(SOURCE_LINES + 1)), 1001);
        assert_eq!(
            holding("a.rs", "one\ndeferred(two)\n", "deferred("),
            ["a.rs:2:deferred(two)"]
        );
    }
}
