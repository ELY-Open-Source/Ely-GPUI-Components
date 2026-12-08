//! The house rules read from text: each scan takes a file's path and contents and names the lines that break a rule.

use std::{collections::BTreeSet, sync::LazyLock};

use regex::{Regex, bytes};

/// The most lines a hand-written source file may hold.
pub const SOURCE_LINES: usize = 1000;
/// Past this many lines a file draws a warning.
pub const WARN_LINES: usize = 800;
/// The root AGENTS.md's size cap, in bytes.
pub const AGENTS_BYTES: usize = 10240;
const RULE_CHARS: usize = 300;
/// gpui's five crates, each patched to one rev of ely-gpui-pre.
pub const GPUI: [&str; 5] = [
    "gpui-pre",
    "gpui-pre-windows",
    "gpui-pre-macos",
    "gpui-pre-linux",
    "gpui-pre-d3d11",
];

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
static RESOLVED: LazyLock<Regex> =
    LazyLock::new(|| regex(r"/ely-gpui-pre\.git\?rev=([0-9a-f]+)#([a-z0-9-]+)@"));
static WRITTEN: LazyLock<Regex> =
    LazyLock::new(|| regex(r#"^([a-z0-9-]+)\s*=.*/ely-gpui-pre\.git".*\brev\s*=\s*"([^"]*)""#));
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

/// The one rev `cargo metadata` resolves gpui's five crates to, or what breaks that.
pub fn patched_rev(metadata: &str) -> Result<String, Vec<String>> {
    let pairs: BTreeSet<(&str, &str)> = RESOLVED
        .captures_iter(metadata)
        .map(|found| {
            (
                found.get(2).map_or("", |m| m.as_str()),
                found.get(1).map_or("", |m| m.as_str()),
            )
        })
        .collect();
    let mut found: Vec<String> = GPUI
        .iter()
        .filter(|name| !pairs.iter().any(|(crate_, _)| crate_ == *name))
        .map(|name| {
            format!("Cargo.toml: no [patch.crates-io] entry takes {name} from ely-gpui-pre")
        })
        .collect();
    let revs: BTreeSet<&str> = pairs.iter().map(|(_, rev)| *rev).collect();
    if revs.len() > 1 {
        found.push(format!("Cargo.toml: gpui at several revs: {revs:?}"));
    }
    match (found.is_empty(), revs.first()) {
        (true, Some(rev)) => Ok(rev.to_string()),
        _ => Err(found),
    }
}

/// A document's gpui `[patch.crates-io]` lines at another rev than `rev`, and the five crates it leaves out.
pub fn rev_drift(path: &str, text: &str, rev: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut named = BTreeSet::new();
    for (index, line) in text.lines().enumerate() {
        let Some(entry) = WRITTEN.captures(line) else {
            continue;
        };
        let (name, written) = (&entry[1], &entry[2]);
        named.insert(name.to_string());
        if written != rev {
            found.push(format!("{path}:{}: {name} at {written}", index + 1));
        }
    }
    for name in GPUI.iter().filter(|name| !named.contains(**name)) {
        found.push(format!("{path}: no [patch.crates-io] line for {name}"));
    }
    found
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

    const REV: &str = "95b1ddd314480b73d5e002a3918aef30c941d9cd";
    const README: &str = include_str!("../../../README.md");
    const GUIDE: &str = include_str!("../../../frontend/src/docs/installation.md");
    const CARGO: &str = include_str!("../../../Cargo.toml");

    /// The rev the first gpui patch line in `text` names.
    fn rev_of(text: &str) -> String {
        WRITTEN
            .captures(
                text.lines()
                    .find(|line| WRITTEN.is_match(line))
                    .unwrap_or(""),
            )
            .map(|entry| entry[2].to_string())
            .expect("the document holds a gpui patch line")
    }

    /// A copy of `text` with gpui-pre-macos's rev changed passes unchanged and fails changed.
    fn named_when_one_rev_moves(path: &str, text: &str) {
        let rev = rev_of(CARGO);
        assert_eq!(rev_drift(path, text, &rev), [] as [&str; 0]);
        let line = text
            .lines()
            .position(|line| line.starts_with("gpui-pre-macos "))
            .expect("the document patches gpui-pre-macos");
        let changed: Vec<String> = text
            .lines()
            .enumerate()
            .map(|(at, text)| match at == line {
                true => text.replace(&rev, "0000000"),
                false => text.to_string(),
            })
            .collect();
        assert_eq!(
            rev_drift(path, &changed.join("\n"), &rev),
            [format!("{path}:{}: gpui-pre-macos at 0000000", line + 1)]
        );
    }

    #[test]
    fn one_rev_changed_in_the_readme_is_named() {
        named_when_one_rev_moves("README.md", README);
    }

    #[test]
    fn one_rev_changed_in_the_installation_guide_is_named() {
        named_when_one_rev_moves("frontend/src/docs/installation.md", GUIDE);
    }

    #[test]
    fn a_document_missing_one_of_the_five_is_named() {
        let rev = rev_of(CARGO);
        let text: String = README
            .lines()
            .filter(|line| !line.starts_with("gpui-pre-d3d11 "))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(
            rev_drift("README.md", &text, &rev),
            ["README.md: no [patch.crates-io] line for gpui-pre-d3d11"]
        );
    }

    #[test]
    fn cargo_metadata_gives_one_rev_for_all_five() {
        let id = |name: &str, rev: &str| {
            format!(
                "\"git+https://github.com/ELY-Open-Source/ely-gpui-pre.git?rev={rev}#{name}@0.3.16\""
            )
        };
        let all: String = GPUI.iter().map(|name| id(name, REV)).collect();
        assert_eq!(patched_rev(&format!("{all}{all}")), Ok(REV.to_string()));
        let four: String = GPUI[..4].iter().map(|name| id(name, REV)).collect();
        assert_eq!(
            patched_rev(&four),
            Err(vec![
                "Cargo.toml: no [patch.crates-io] entry takes gpui-pre-d3d11 from ely-gpui-pre"
                    .to_string()
            ])
        );
        let split = format!("{four}{}", id("gpui-pre-d3d11", "fff"));
        assert_eq!(
            patched_rev(&split),
            Err(vec![format!(
                "Cargo.toml: gpui at several revs: {{\"{REV}\", \"fff\"}}"
            )])
        );
    }
}
