//! `\(…\)`, `\[…\]` and GitHub's `` $`…`$ `` read as math between dollars.

use std::ops::Range;

use super::{build, mdast::Node, span, walk};
use crate::tree::{Style, html};

/// Bytes free for a bare dollar and a delimiter's pad while parsing.
const STAND_INS: std::ops::RangeInclusive<u8> = 0x01..=0x08;

/// One pair's delimiters as written.
struct Pair {
    open: Range<usize>,
    close: Range<usize>,
}

/// `text` as a syntax tree, each pair read as inline math.
pub(super) fn parse(text: &str, frontmatter: bool) -> Node {
    let plain = build::tree(text, frontmatter);
    if !text.contains("\\(") && !text.contains("\\[") && !text.contains("$`") {
        return plain;
    }
    let mut taken = text.as_bytes().to_vec();
    decoded(&plain, &mut taken);
    let mut free = STAND_INS.filter(|byte| !taken.contains(byte));
    let (Some(stand_in), Some(pad)) = (free.next(), free.next()) else {
        crate::warn!("markdown: \\( reads as text; the stand-in bytes are in use");
        return plain;
    };
    let (ticks, mut dollars, masked) = ticked(text, frontmatter);
    // With each `$`…`$` blanked, the rest reads as it would alone.
    let read = match ticks.is_empty() {
        true => plain.clone(),
        false => build::tree(&masked, frontmatter),
    };
    let mut nodes = Vec::new();
    walk(&read, &mut nodes);
    let mut kept = vec![false; text.len()];
    let mut pairs = Vec::new();
    for pair in &ticks {
        kept[pair.open.start..pair.close.end].fill(true);
    }
    for node in nodes {
        if blocks(node) {
            keep(node, text, true, &mut kept);
            paired(text, span(node), &kept, &mut pairs, &mut dollars);
        }
    }
    pairs.extend(ticks);
    loop {
        if pairs.is_empty() {
            return plain;
        }
        let swapped = written(text, &pairs, &dollars, stand_in, pad);
        let swapped = String::from_utf8(swapped).expect("ASCII swaps keep UTF-8");
        let mut root = build::tree(&swapped, frontmatter);
        let mut maths = Vec::new();
        walk(&root, &mut maths);
        let opens: Vec<usize> = (maths.into_iter())
            .filter(|node| matches!(node, Node::InlineMath(_)))
            .map(|node| span(node).start)
            .collect();
        let count = pairs.len();
        // Unmatched braces keep a pair from reading as math.
        pairs.retain(|pair| opens.binary_search(&pair.open.start).is_ok());
        if pairs.len() == count {
            mend(&mut root, &pairs, stand_in, pad);
            return root;
        }
        crate::debug!(
            "markdown: {} of {} \\( pairs read as math",
            pairs.len(),
            count
        );
    }
}

/// Whether `node` holds prose where formulas are read.
fn blocks(node: &Node) -> bool {
    matches!(
        node,
        Node::Paragraph(_) | Node::Heading(_) | Node::TableCell(_)
    )
}

/// GitHub's `$`…`$` pairs, found one at a time; their inner dollars; the text with each blanked.
fn ticked(text: &str, frontmatter: bool) -> (Vec<Pair>, Vec<usize>, String) {
    let (mut pairs, mut dollars) = (Vec::new(), Vec::new());
    let mut masked = text.to_string();
    let mut kept = vec![false; text.len()];
    // Each pass reads every block once; a blank may free more.
    loop {
        let root = build::tree(&masked, frontmatter);
        let mut nodes = Vec::new();
        walk(&root, &mut nodes);
        let mut found = Vec::new();
        for node in nodes.into_iter().filter(|node| blocks(node)) {
            let within = span(node);
            kept[within.clone()].fill(false);
            keep(node, &masked, false, &mut kept);
            found.extend(marked(masked.as_bytes(), within, &kept));
        }
        if found.is_empty() {
            return (pairs, dollars, masked);
        }
        for pair in found {
            let inner = pair.open.end..pair.close.start;
            dollars.extend(inner.filter(|&at| masked.as_bytes()[at] == b'$'));
            // Both ends are ASCII marks: the blank keeps every offset.
            let blank = "x".repeat(pair.close.end - pair.open.start);
            masked.replace_range(pair.open.start..pair.close.end, &blank);
            pairs.push(pair);
        }
    }
}

/// The `$`…`$` pairs in `within`, left to right.
fn marked(bytes: &[u8], within: Range<usize>, kept: &[bool]) -> Vec<Pair> {
    let mark = |at: usize, pair: &[u8; 2]| at + 1 < within.end && &bytes[at..at + 2] == pair;
    let (mut pairs, mut at) = (Vec::new(), within.start);
    while at < within.end {
        // The opening mark is prose; the closing one may sit in code a misread made.
        if !kept[at] && mark(at, b"$`") && !kept[at + 1] {
            // No closer here means none for any later open.
            let Some(close) = (at + 2..within.end).find(|&end| mark(end, b"`$")) else {
                break;
            };
            pairs.push(Pair {
                open: at..at + 2,
                close: close..close + 2,
            });
            at = close + 2;
            continue;
        }
        at += 1;
    }
    pairs
}

/// Marks what in `container` is not prose: code, tags, addresses; math if `math`.
fn keep(container: &Node, text: &str, math: bool, kept: &mut [bool]) {
    let mut kept = Kept {
        text,
        kept,
        math,
        open: Vec::new(),
        from: 0,
    };
    for child in container.children().into_iter().flatten() {
        kept.visit(child);
    }
    // An unclosed `<code>` runs to its block's end.
    if coded(&kept.open) {
        kept.kept[kept.from..span(container).end].fill(true);
    }
}

/// The walk's state: elements open as the reader opens them.
struct Kept<'a> {
    text: &'a str,
    kept: &'a mut [bool],
    /// Whether math already read counts as kept.
    math: bool,
    open: Vec<String>,
    /// Where code text last started.
    from: usize,
}

impl Kept<'_> {
    fn visit(&mut self, node: &Node) {
        use Node::*;
        let whole = span(node);
        let name = match node {
            InlineMath(_) if !self.math => return,
            InlineCode(_) | InlineMath(_) | Image(_) | ImageReference(_) => {
                return self.kept[whole].fill(true);
            }
            // The reader writes it as an `a`: the open one ends.
            FootnoteReference(_) => {
                self.kept[whole.clone()].fill(true);
                return self.change(whole, |open| end(open, "a"));
            }
            Html(_) => return self.html(whole),
            Link(_) | LinkReference(_) => {
                self.kept[whole.clone()].fill(true);
                // Bracketed text is prose; its address is not.
                let last = node.children().and_then(|children| children.last());
                if self.text[whole.clone()].starts_with('[')
                    && let Some(last) = last
                {
                    // A text's span skips a leading escape: start at `[`.
                    self.kept[whole.start + 1..span(last).end].fill(false);
                }
                Some("a")
            }
            Strong(_) => Some("strong"),
            Emphasis(_) => Some("em"),
            Delete(_) => Some("del"),
            _ => None,
        };
        // Markdown's containers open and close as their tags do.
        if let Some(name) = name {
            self.change(whole.start..whole.start, |open| {
                if name == "a" {
                    end(open, "a");
                }
                open.push(name.to_string());
            });
        }
        for child in node.children().into_iter().flatten() {
            self.visit(child);
        }
        if let Some(name) = name {
            self.change(whole.end..whole.end, |open| end(open, name));
        }
    }

    fn html(&mut self, whole: Range<usize>) {
        self.kept[whole.clone()].fill(true);
        let Some(tag) = html::tag(&self.text[whole.clone()]) else {
            return;
        };
        if html::inline_style(&tag.name).is_none() {
            return;
        }
        self.change(whole, |open| match tag.closing {
            true => end(open, &tag.name),
            false => {
                if tag.name == "a" {
                    end(open, "a");
                }
                open.push(tag.name);
            }
        });
    }

    /// Changes what is open; code may start or end at `at`.
    fn change(&mut self, at: Range<usize>, change: impl FnOnce(&mut Vec<String>)) {
        let was = coded(&self.open);
        change(&mut self.open);
        match (was, coded(&self.open)) {
            (false, true) => self.from = at.end,
            (true, false) => self.kept[self.from..at.start].fill(true),
            _ => {}
        }
    }
}

/// Whether an open tag shows its text as code.
fn coded(open: &[String]) -> bool {
    (open.iter()).any(|name| html::inline_style(name) == Some(Style::Code))
}

/// Ends the innermost `name` as the reader does: inner tags close.
fn end(open: &mut Vec<String>, name: &str) {
    let Some(at) = open.iter().rposition(|opened| opened == name) else {
        return;
    };
    let closed = open.split_off(at);
    open.extend(
        closed
            .into_iter()
            .skip(1)
            .filter(|name| html::reopens(name)),
    );
}

/// Pairs and bare dollars in `within`; pairs cross nothing kept.
fn paired(
    text: &str,
    within: Range<usize>,
    kept: &[bool],
    pairs: &mut Vec<Pair>,
    dollars: &mut Vec<usize>,
) {
    let bytes = text.as_bytes();
    let mut open: Option<(usize, u8)> = None;
    let mut at = within.start;
    while at < within.end {
        if kept[at] {
            open = None;
        } else if bytes[at] == b'$' {
            dollars.push(at);
        } else if bytes[at] == b'\\' && at + 1 < within.end {
            match (bytes[at + 1], open) {
                (b'(', None) => open = Some((at, b')')),
                (b'[', None) => open = Some((at, b']')),
                (close, Some((start, wanted))) if close == wanted && !kept[at + 1] => {
                    if !bytes[start + 2..at].iter().all(u8::is_ascii_whitespace) {
                        pairs.push(Pair {
                            open: start..start + 2,
                            close: at..at + 2,
                        });
                    }
                    open = None;
                }
                _ => {}
            }
            // An escaped byte escapes nothing after it.
            at += 2;
            continue;
        }
        at += 1;
    }
}

/// The swapped bytes: each delimiter a dollar and its pad, bare dollars stood in.
fn written(text: &str, pairs: &[Pair], dollars: &[usize], stand_in: u8, pad: u8) -> Vec<u8> {
    let mut out = text.as_bytes().to_vec();
    for at in dollars {
        out[*at] = stand_in;
    }
    for pair in pairs {
        out[pair.open.clone()].copy_from_slice(&[b'$', pad]);
        out[pair.close.clone()].copy_from_slice(&[pad, b'$']);
    }
    out
}

/// Adds the bytes `mend` would rewrite in `node` to `out`.
fn decoded(node: &Node, out: &mut Vec<u8>) {
    match node {
        Node::Text(text) | Node::InlineCode(text) | Node::Html(text) => {
            out.extend(text.value.bytes())
        }
        Node::Link(link) => out.extend(link.url.bytes()),
        Node::Image(image) => out.extend(image.url.bytes().chain(image.alt.bytes())),
        _ => {}
    }
    for child in node.children().into_iter().flatten() {
        decoded(child, out);
    }
}

/// Puts each formula's TeX and every bare dollar back.
fn mend(node: &mut Node, pairs: &[Pair], stand_in: u8, pad: u8) {
    let restore = |value: &str| value.replace(char::from(stand_in), "$");
    match node {
        Node::InlineMath(math)
            if pairs
                .iter()
                .any(|pair| pair.open.start == math.position.start) =>
        {
            let pad = char::from(pad);
            let tex = (math.value.strip_prefix(pad))
                .and_then(|value| value.strip_suffix(pad))
                .expect("a swapped pair keeps its pads");
            math.value = restore(tex);
        }
        Node::Text(text) | Node::InlineCode(text) | Node::Html(text) => {
            text.value = restore(&text.value)
        }
        // A blank may hide an address the swap then stood in.
        Node::Link(link) => link.url = restore(&link.url),
        Node::Image(image) => (image.url, image.alt) = (restore(&image.url), restore(&image.alt)),
        _ => {}
    }
    for child in node.children_mut().into_iter().flatten() {
        mend(child, pairs, stand_in, pad);
    }
}

#[cfg(test)]
mod tests;
