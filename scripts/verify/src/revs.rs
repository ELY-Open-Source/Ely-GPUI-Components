//! gpui's patch: the documents tell an app to build the gpui that Ely's own `Cargo.toml` builds.

use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};
use toml::Table;

/// gpui's five crates, each patched to one rev of ely-gpui-pre.
pub const GPUI: [&str; 5] = [
    "gpui-pre",
    "gpui-pre-windows",
    "gpui-pre-macos",
    "gpui-pre-linux",
    "gpui-pre-d3d11",
];

/// A patch entry's `git` and `rev`.
type Source = (String, String);

/// Each of the five crates' `git` and `rev` under `[patch.crates-io]`, `None` where it has no such pair.
fn sources(manifest: &Table) -> Vec<Option<Source>> {
    GPUI.iter()
        .map(|name| {
            let entry = manifest.get("patch")?.get("crates-io")?.get(*name)?;
            let (git, rev) = (entry.get("git")?.as_str()?, entry.get("rev")?.as_str()?);
            Some((git.to_string(), rev.to_string()))
        })
        .collect()
}

/// `Cargo.toml`'s five gpui sources, or what it lacks.
pub fn ely_sources(cargo: &str) -> Result<Vec<Source>, Vec<String>> {
    let manifest: Table = cargo
        .parse()
        .map_err(|error| vec![format!("Cargo.toml does not parse: {error}")])?;
    let found = sources(&manifest);
    let missing: Vec<String> = GPUI
        .iter()
        .zip(&found)
        .filter(|(_, source)| source.is_none())
        .map(|(name, _)| format!("Cargo.toml: [patch.crates-io] has no git and rev for {name}"))
        .collect();
    match missing.is_empty() {
        true => Ok(found.into_iter().flatten().collect()),
        false => Err(missing),
    }
}

/// Where a document's fenced toml `[patch.crates-io]` parts from `ely`, Cargo.toml's five sources.
pub fn drift(path: &str, text: &str, ely: &[Source]) -> Vec<String> {
    let mut found = Vec::new();
    let mut patches = Vec::new();
    for (line, block) in toml_blocks(text) {
        match block.parse::<Table>() {
            Err(error) => found.push(format!(
                "{path}:{line}: a toml block does not parse: {error}"
            )),
            Ok(table) if table.contains_key("patch") => patches.push((line, table)),
            Ok(_) => {}
        }
    }
    if patches.is_empty() {
        found.push(format!("{path}: no toml block holds [patch.crates-io]"));
    }
    for (line, table) in &patches {
        for ((name, written), (git, rev)) in GPUI.iter().zip(sources(table)).zip(ely) {
            match written {
                None => found.push(format!("{path}:{line}: no git and rev for {name}")),
                Some((wgit, wrev)) if wgit != *git || wrev != *rev => found.push(format!(
                    "{path}:{line}: {name} at rev {wrev} of {wgit}; Cargo.toml has rev {rev} of {git}"
                )),
                Some(_) => {}
            }
        }
    }
    found
}

/// Each fenced code block whose info string's first word is `toml`, with the line its fence opens on, read by CommonMark.
fn toml_blocks(text: &str) -> Vec<(usize, String)> {
    let mut blocks = Vec::new();
    let mut open: Option<(usize, String)> = None;
    for (event, range) in Parser::new(text).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info)))
                if info.split_whitespace().next() == Some("toml") =>
            {
                let line = text
                    .get(..range.start)
                    .map_or(0, |before| before.matches('\n').count());
                open = Some((line + 1, String::new()));
            }
            Event::Text(code) => {
                if let Some((_, block)) = open.as_mut() {
                    block.push_str(&code);
                }
            }
            Event::End(TagEnd::CodeBlock) => blocks.extend(open.take()),
            _ => {}
        }
    }
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    const README: &str = include_str!("../../../README.md");
    const GUIDE: &str = include_str!("../../../frontend/src/docs/installation.md");
    const CARGO: &str = include_str!("../../../Cargo.toml");
    const GIT: &str = "https://github.com/ELY-Open-Source/ely-gpui-pre.git";
    const REV: &str = "1111111111111111111111111111111111111111";

    /// The five entries, each written by `line` from its name.
    fn entries(line: impl Fn(&str) -> String) -> String {
        GPUI.iter().map(|name| line(name) + "\n").collect()
    }

    /// The five entries at `REV`, `odd` written at `rev` instead.
    fn at(odd: &str, rev: &str) -> String {
        entries(|name| {
            let rev = if name == odd { rev } else { REV };
            format!("{name} = {{ git = \"{GIT}\", rev = \"{rev}\" }}")
        })
    }

    fn manifest(body: &str) -> String {
        format!("[package]\nname = \"a\"\n\n[patch.crates-io]\n{body}")
    }

    fn document(body: &str) -> String {
        format!("# Use\n\n```toml\n[patch.crates-io]\n{body}```\n")
    }

    fn ely() -> Vec<Source> {
        ely_sources(&manifest(&at("", REV))).expect("five sources")
    }

    fn wrong(line: usize, name: &str) -> String {
        format!("a.md:{line}: {name} at rev 0 of {GIT}; Cargo.toml has rev {REV} of {GIT}")
    }

    #[test]
    fn rev_written_before_git_passes() {
        let body = entries(|name| format!("{name} = {{ rev = \"{REV}\", git = \"{GIT}\" }}"));
        assert_eq!(drift("a.md", &document(&body), &ely()), [] as [&str; 0]);
    }

    #[test]
    fn a_wrong_rev_with_the_right_one_in_a_comment_fails() {
        let body = at("gpui-pre-macos", "0").replace(
            "rev = \"0\" }",
            &format!("rev = \"0\" }} # rev = \"{REV}\""),
        );
        assert_eq!(
            drift("a.md", &document(&body), &ely()),
            [wrong(3, "gpui-pre-macos")]
        );
    }

    #[test]
    fn an_entry_without_spaces_or_with_a_quoted_key_passes() {
        let bare = entries(|name| format!("{name}={{git=\"{GIT}\",rev=\"{REV}\"}}"));
        let quoted = entries(|name| format!("\"{name}\" = {{ git = \"{GIT}\", rev = \"{REV}\" }}"));
        for body in [bare, quoted] {
            assert_eq!(drift("a.md", &document(&body), &ely()), [] as [&str; 0]);
        }
    }

    #[test]
    fn a_fence_with_a_space_before_toml_is_read() {
        let text = format!(
            "# Use\n\n``` toml\n[patch.crates-io]\n{}```\n",
            at("gpui-pre-linux", "0")
        );
        assert_eq!(drift("a.md", &text, &ely()), [wrong(3, "gpui-pre-linux")]);
        let text = format!(
            "# Use\n\n``` toml title\n[patch.crates-io]\n{}```\n",
            at("", REV)
        );
        assert_eq!(drift("a.md", &text, &ely()), [] as [&str; 0]);
    }

    #[test]
    fn a_second_tilde_block_with_a_wrong_rev_fails() {
        let text = format!(
            "{}\n~~~toml\n[patch.crates-io]\n{}~~~\n",
            document(&at("", REV)),
            at("gpui-pre", "0")
        );
        assert_eq!(drift("a.md", &text, &ely()), [wrong(12, "gpui-pre")]);
    }

    #[test]
    fn a_document_missing_one_of_the_five_fails() {
        let body = entries(|name| match name {
            "gpui-pre-d3d11" => String::new(),
            _ => format!("{name} = {{ git = \"{GIT}\", rev = \"{REV}\" }}"),
        });
        assert_eq!(
            drift("a.md", &document(&body), &ely()),
            ["a.md:3: no git and rev for gpui-pre-d3d11"]
        );
        assert_eq!(
            drift("a.md", "no toml here\n```rust\nlet a = 1;\n```\n", &ely()),
            ["a.md: no toml block holds [patch.crates-io]"]
        );
    }

    #[test]
    fn cargo_toml_missing_one_of_the_five_fails() {
        let body = entries(|name| match name {
            "gpui-pre-linux" => format!("{name} = {{ git = \"{GIT}\" }}"),
            _ => format!("{name} = {{ git = \"{GIT}\", rev = \"{REV}\" }}"),
        });
        assert_eq!(
            ely_sources(&manifest(&body)),
            Err(vec![
                "Cargo.toml: [patch.crates-io] has no git and rev for gpui-pre-linux".to_string()
            ])
        );
    }

    /// `text` passes as it is; with any one occurrence of Cargo.toml's rev moved it fails once, and the five moves name the five crates.
    fn named_when_one_rev_moves(path: &str, text: &str) {
        let ely = ely_sources(CARGO).expect("Cargo.toml patches all five");
        assert_eq!(drift(path, text, &ely), [] as [&str; 0]);
        let rev = ely[0].1.as_str();
        let at: Vec<usize> = text.match_indices(rev).map(|(at, _)| at).collect();
        assert_eq!(at.len(), GPUI.len(), "{path} writes the rev once per crate");
        let mut named = Vec::new();
        for start in at {
            let moved = format!("{}0000000{}", &text[..start], &text[start + rev.len()..]);
            let found = drift(path, &moved, &ely);
            assert_eq!(found.len(), 1, "{found:?}");
            named.extend(
                GPUI.iter()
                    .copied()
                    .filter(|name| found[0].contains(&format!(": {name} at rev 0000000 of "))),
            );
        }
        named.sort();
        let mut five = GPUI.to_vec();
        five.sort();
        assert_eq!(named, five);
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
    fn a_quoted_key_in_a_live_document_keeps_the_test_whole() {
        let quoted = GPUI.iter().fold(README.to_string(), |text, name| {
            text.replace(&format!("\n{name} ="), &format!("\n\"{name}\" ="))
        });
        assert_ne!(quoted, README);
        named_when_one_rev_moves("README.md", &quoted);
    }
}
