use crate::markdown::mdast::Node;

use crate::markdown::{build, span, tree, walk};

/// Each formula's TeX and span, and the text left.
fn read(source: &str) -> (Vec<(String, std::ops::Range<usize>)>, String) {
    let root = tree(source);
    let mut nodes = Vec::new();
    walk(&root, &mut nodes);
    let mut maths = Vec::new();
    let mut text = String::new();
    for node in nodes {
        match node {
            Node::InlineMath(math) => maths.push((math.value.clone(), span(node))),
            Node::Text(written) => text.push_str(&written.value),
            _ => {}
        }
    }
    (maths, text)
}

fn tex(source: &str) -> Vec<String> {
    read(source).0.into_iter().map(|(tex, _)| tex).collect()
}

fn untouched(source: &str) {
    let plain = build::tree(source, false);
    assert_eq!(tree(source), plain, "{source:?}");
}

#[test]
fn a_pair_spans_its_delimiters_and_keeps_its_tex() {
    assert_eq!(
        read(r"a \(x\) b"),
        (vec![("x".into(), 2..7)], "a  b".into())
    );
    assert_eq!(tex(r"\( x \)"), [" x "]);
    assert_eq!(tex(r"\(x \)\(y\)"), ["x ", "y"]);
}

#[test]
fn adjacent_formulas_stay_two() {
    for (source, maths) in [
        (r"\(x\)\(y\)", vec!["x", "y"]),
        (r"$x$\(y\)", vec!["x", "y"]),
        (r"\(y\)$x$", vec!["y", "x"]),
        (r"\[x\]\(y\)", vec!["x", "y"]),
    ] {
        let (found, text) = read(source);
        let found: Vec<_> = found.into_iter().map(|(tex, _)| tex).collect();
        assert_eq!(found, maths, "{source:?}");
        assert_eq!(text, "", "no parting space shows: {source:?}");
    }
}

#[test]
fn dollars_stay_dollars() {
    assert_eq!(tex(r"\(\$5\)"), [r"\$5"]);
    assert_eq!(tex(r"\[a \$ b\]"), [r"a \$ b"]);
    assert_eq!(tex(r"\(a$b\)"), ["a$b"]);
    assert_eq!(
        read(r"costs $5 and \(x\)"),
        (vec![("x".into(), 13..18)], "costs $5 and ".into()),
        "a stray dollar does not pair with a formula"
    );
    assert_eq!(read(r"\$\(x\)").1, "$", "an escaped dollar before");
    assert_eq!(read(r"\(x\)\$").1, "$", "an escaped dollar after");
}

#[test]
fn addresses_keep_their_parentheses() {
    let link = r"[go](https://e.test/\(x\))";
    untouched(link);
    untouched(r"![p](pics/\(x\).png)");
    untouched("[go][a\\(x\\)]\n\n[a\\(x\\)]: /u");
    untouched(r"<https://e.test/\(x\)>");
    assert_eq!(tex(r"[\(x\)](https://e.test)"), ["x"], "link text is prose");
    untouched(r"[a\(b](c)\)");
}

#[test]
fn code_and_tags_stay_literal() {
    untouched(r"a <code>\(x\)</code> b");
    untouched(r"a <kbd>\(x\)</kbd> b");
    untouched(r"a <code>\(x\) b");
    untouched(r"a <code><code>\(x\)</code> \(y\)</code> b");
    untouched(r"a <kbd><code>\(x\)</code> \(y\)</kbd> b");
    assert_eq!(tex(r"<code>a</code> \(x\)"), ["x"], "after code, prose");
    for crossed in [
        r"a <code><kbd>x</code> \(y\) b",
        r"a <b><kbd>x</b> \(y\) b",
        r"a <code><b>x</code> \(y\)</b> b",
    ] {
        assert_eq!(
            tex(crossed),
            ["y"],
            "a crossed close ends code: {crossed:?}"
        );
    }
    // A Markdown container's end closes the kbd in it.
    for container in [
        r"*<kbd>x* \(y\)",
        r"**<kbd>x** \(y\)",
        r"[<kbd>x](/u) \(y\)",
        r"~~<kbd>x~~ \(y\)",
    ] {
        assert_eq!(tex(container), ["y"], "{container:?}");
    }
    untouched(r"*<code>x* \(y\)");
    let note = "a <a href=\"/u\"><kbd>x[^n] \\(y\\)\n\n[^n]: note\n";
    assert_eq!(tex(note), ["y"], "a footnote ends the link and its kbd");
    assert!(
        tex(&note.replace("kbd", "code")).is_empty(),
        "code reopens past it"
    );
    untouched(r"a <b><code>x</b> \(y\) b");
    let reopened = crate::tree::parse(r"a <b><code>x</b> \(y\) b");
    let crate::tree::Node::Paragraph(inline) = &reopened[0] else {
        panic!("a paragraph: {reopened:?}");
    };
    let code = crate::tree::Style::Code;
    assert!(
        (inline.styles.iter()).any(|(range, style)| *style == code && range.contains(&6)),
        "the reader reopens code over (y): {inline:?}"
    );
    untouched(r"`\(x\)`");
    untouched(r"\(a `b` c\)");
    assert_eq!(tex(r"<b>\(x\)</b>"), ["x"], "other tags hold prose");
}

#[test]
fn a_pair_stays_in_one_block() {
    untouched("- \\(a\n- b\\)");
    untouched("\\(a\r\rb\\)");
    untouched("\\(a\r\n\r\nb\\)");
    untouched("# \\(a\nb\\)");
    untouched("| \\(a | b\\) |\n| - | - |");
    assert_eq!(tex("> \\(a\n> b\\)"), ["a\nb"], "a quote's lines");
}

#[test]
fn a_note_in_a_markdown_link_frees_the_math_after_it() {
    // The vendored parser keeps the link; the note ends it.
    for source in [
        "[<kbd>x[^n] \\(y\\)](/u)\n\n[^n]: note\n",
        "[<kbd>x[^n] \\(y\\)][link]\n\n[link]: /u\n\n[^n]: note\n",
    ] {
        assert_eq!(tex(source), ["y"], "{source:?}");
    }
}

#[test]
fn github_math_runs_to_its_backtick_dollar() {
    for (source, maths, text) in [
        ("$`a^2`$", vec!["a^2"], ""),
        ("$`erb!a$b!`$", vec!["erb!a$b!"], ""),
        ("x $`a$b`$ y $c$", vec!["a$b", "c"], "x  y "),
        ("$`a$b`$ and $`c$`$", vec!["a$b", "c$"], " and "),
        ("$`a$b`$ and $`cd`$", vec!["a$b", "cd"], " and "),
    ] {
        let (found, written) = read(source);
        let found: Vec<_> = found.into_iter().map(|(tex, _)| tex).collect();
        assert_eq!(found, maths, "{source:?}");
        assert_eq!(written, text, "{source:?}");
    }
    assert_eq!(read("$`a$b`$").0[0].1, 0..7, "the span covers both marks");
}

#[test]
fn an_unclosed_github_open_leaves_dollars_as_they_read() {
    untouched("$`a $b$");
    untouched("`$`a$b`$`");
}

#[test]
fn an_address_after_github_math_keeps_its_dollar() {
    let root = tree("$`x`$https://example.invalid/a$b");
    let mut nodes = Vec::new();
    walk(&root, &mut nodes);
    let urls: Vec<_> = (nodes.into_iter())
        .filter_map(|node| match node {
            Node::Link(link) => Some(link.url.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(urls, ["https://example.invalid/a$b"]);
    assert_eq!(tex("$`x`$https://example.invalid/a$b"), ["x"]);
}

#[test]
fn many_github_formulas_read_in_one_pass() {
    let source = "Text $`a$b`$ more.\n\n".repeat(800);
    let started = web_time::Instant::now();
    assert_eq!(tex(&source).len(), 800);
    // One reread per pass, not per formula.
    assert!(
        started.elapsed() < std::time::Duration::from_secs(2),
        "{:?}",
        started.elapsed()
    );
}

#[test]
fn decoded_control_bytes_stay_as_written() {
    let root = tree("$`x`$ [go](https://example.invalid/a&#1;b) ![a&#1;b](p.png)");
    let mut nodes = Vec::new();
    walk(&root, &mut nodes);
    let mut seen = Vec::new();
    for node in nodes {
        match node {
            Node::Link(link) => seen.push(link.url.clone()),
            Node::Image(image) => seen.push(image.alt.clone()),
            _ => {}
        }
    }
    assert_eq!(seen, ["https://example.invalid/a\u{1}b", "a\u{1}b"]);
}

#[test]
fn unclosed_github_opens_read_in_one_pass() {
    let source = "$`abc123!".repeat(8000);
    let started = web_time::Instant::now();
    untouched(&source);
    // One unclosed open ends the paragraph's search.
    assert!(
        started.elapsed() < std::time::Duration::from_millis(500),
        "{:?}",
        started.elapsed()
    );
}
