//! gpui's patch: the documents tell an app to build the gpui that Ely's own `Cargo.toml` builds.

use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};
use toml::Table;

/// gpui's five crates, each patched to one rev of ely-gpui-pre.
pub const GPUI: [&str; 5] = [
    "gpui",
    "gpui_platform_windows",
    "gpui_platform_macos",
    "gpui_platform_linux",
    "gpui_renderer_d3d11",
];

/// A patch entry's `git` and `rev`.
type Source = (String, String);

/// A toml block's `[patch.crates-io]`: the line its fence opens on, and each of the five crates' source, `None` where it has none.
type Patch = (usize, Vec<Option<Source>>);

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
    let (patches, mut found) = read(path, text);
    found.extend(compare(path, &patches, ely));
    found
}

/// A document's patches, each toml block that holds `[patch.crates-io]`, and what keeps it from being read.
fn read(path: &str, text: &str) -> (Vec<Patch>, Vec<String>) {
    let (mut patches, mut found) = (Vec::new(), Vec::new());
    for (line, block) in toml_blocks(text) {
        match block.parse::<Table>() {
            Err(error) => found.push(format!(
                "{path}:{line}: a toml block does not parse: {error}"
            )),
            Ok(table) if table.contains_key("patch") => patches.push((line, sources(&table))),
            Ok(_) => {}
        }
    }
    if patches.is_empty() {
        found.push(format!("{path}: no toml block holds [patch.crates-io]"));
    }
    (patches, found)
}

/// Each patch's five entries against `ely`: one missing or at another source is named.
fn compare(path: &str, patches: &[Patch], ely: &[Source]) -> Vec<String> {
    let mut found = Vec::new();
    for (line, written) in patches {
        for ((name, written), (git, rev)) in GPUI.iter().zip(written).zip(ely) {
            match written {
                None => found.push(format!("{path}:{line}: no git and rev for {name}")),
                Some((wgit, wrev)) if wgit != git || wrev != rev => found.push(format!(
                    "{path}:{line}: {name} at rev {wrev} of {wgit}; Cargo.toml has rev {rev} of {git}"
                )),
                Some(_) => {}
            }
        }
    }
    found
}

/// Each fenced code block whose info string's first word is `toml`, read by CommonMark, with the line its fence opens on.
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
    use std::path::PathBuf;

    use super::*;

    const GIT: &str = "https://github.com/ELY-Open-Source/ely-gpui-pre.git";
    const REV: &str = "1111111111111111111111111111111111111111";

    fn source(rev: &str) -> Option<Source> {
        Some((GIT.to_string(), rev.to_string()))
    }

    fn ely() -> Vec<Source> {
        vec![(GIT.to_string(), REV.to_string()); 5]
    }

    /// The five entries at `REV`, `odd` at `rev`, each written by `line` from its key and rev.
    fn entries(odd: &str, rev: &str, line: impl Fn(&str, &str) -> String) -> String {
        GPUI.iter()
            .map(|name| line(name, if *name == odd { rev } else { REV }) + "\n")
            .collect()
    }

    /// The entries written plainly.
    fn plain(name: &str, rev: &str) -> String {
        format!("{name} = {{ git = \"{GIT}\", rev = \"{rev}\" }}")
    }

    fn document(body: &str) -> String {
        format!("# Use\n\n```toml\n[patch.crates-io]\n{body}```\n")
    }

    /// One patch, its fence on `line`, all five at `REV` but `odd` at `rev`.
    fn one(line: usize, odd: &str, rev: &str) -> Vec<Patch> {
        let written = GPUI
            .iter()
            .map(|name| source(if *name == odd { rev } else { REV }));
        vec![(line, written.collect())]
    }

    fn reads_as(text: &str, patches: Vec<Patch>) {
        assert_eq!(read("a.md", text), (patches, Vec::new()));
    }

    #[test]
    fn rev_written_before_git_reads_the_same() {
        let body = entries("", REV, |name, rev| {
            format!("{name} = {{ rev = \"{rev}\", git = \"{GIT}\" }}")
        });
        reads_as(&document(&body), one(3, "", REV));
    }

    #[test]
    fn keys_quoted_either_way_or_without_spaces_read_the_same() {
        let double = entries("", REV, |name, rev| plain(&format!("\"{name}\""), rev));
        let single = entries("", REV, |name, rev| plain(&format!("'{name}'"), rev));
        let bare = entries("", REV, |name, rev| {
            format!("{name}={{git=\"{GIT}\",rev=\"{rev}\"}}")
        });
        for body in [double, single, bare] {
            reads_as(&document(&body), one(3, "", REV));
        }
    }

    #[test]
    fn escapes_in_a_key_or_a_rev_read_as_what_they_stand_for() {
        let body = entries("", REV, |name, rev| {
            let key = name.replacen('-', "\\u002d", 1);
            plain(&format!("\"{key}\""), &rev.replacen('1', "\\u0031", 1))
        });
        reads_as(&document(&body), one(3, "", REV));
    }

    #[test]
    fn fences_indented_spaced_or_of_tildes_read_the_same() {
        let body = entries("", REV, plain);
        let indented: String = body.lines().map(|line| format!("  {line}\n")).collect();
        let fenced = [
            format!("# Use\n\n  ```toml\n  [patch.crates-io]\n{indented}  ```\n"),
            format!("# Use\n\n``` toml title\n[patch.crates-io]\n{body}```\n"),
            format!("# Use\n\n~~~toml\n[patch.crates-io]\n{body}~~~\n"),
        ];
        for text in fenced {
            reads_as(&text, one(3, "", REV));
        }
    }

    #[test]
    fn a_wrong_rev_behind_a_comment_naming_the_right_one_reads_wrong() {
        let body = entries("gpui_platform_macos", "0", |name, rev| {
            format!("{} # rev = \"{REV}\"", plain(name, rev))
        });
        reads_as(&document(&body), one(3, "gpui_platform_macos", "0"));
    }

    #[test]
    fn the_rev_in_prose_or_another_block_is_not_a_patch() {
        let text = format!(
            "Ely builds gpui at {REV}.\n\n```rust\nlet rev = \"{REV}\";\n```\n\n{}",
            document(&entries("", REV, plain))
        );
        reads_as(&text, one(9, "", REV));
    }

    #[test]
    fn every_patch_block_is_read_and_compared() {
        let text = format!(
            "{}\n~~~toml\n[patch.crates-io]\n{}~~~\n",
            document(&entries("", REV, plain)),
            entries("gpui", "0", plain)
        );
        let (patches, found) = read("a.md", &text);
        assert_eq!(found, [] as [&str; 0]);
        assert_eq!(patches, [one(3, "", REV), one(12, "gpui", "0")].concat());
        assert_eq!(
            compare("a.md", &patches, &ely()),
            [format!(
                "a.md:12: gpui at rev 0 of {GIT}; Cargo.toml has rev {REV} of {GIT}"
            )]
        );
    }

    #[test]
    fn a_crate_missing_or_no_patch_block_is_named() {
        let body = entries("", REV, |name, rev| match name {
            "gpui_renderer_d3d11" => String::new(),
            _ => plain(name, rev),
        });
        assert_eq!(
            drift("a.md", &document(&body), &ely()),
            ["a.md:3: no git and rev for gpui_renderer_d3d11"]
        );
        assert_eq!(
            drift("a.md", "no toml here\n```rust\nlet a = 1;\n```\n", &ely()),
            ["a.md: no toml block holds [patch.crates-io]"]
        );
    }

    #[test]
    fn cargo_toml_missing_one_of_the_five_fails() {
        let body = entries("", REV, |name, rev| match name {
            "gpui_platform_linux" => format!("{name} = {{ git = \"{GIT}\" }}"),
            _ => plain(name, rev),
        });
        assert_eq!(
            ely_sources(&format!(
                "[package]\nname = \"a\"\n\n[patch.crates-io]\n{body}"
            )),
            Err(vec![
                "Cargo.toml: [patch.crates-io] has no git and rev for gpui_platform_linux"
                    .to_string()
            ])
        );
    }

    /// The repository's root, found as the gate finds it: the folder that holds `scripts/verify/Cargo.toml`.
    fn root() -> PathBuf {
        let here = std::env::current_dir().expect("a working directory");
        here.ancestors()
            .find(|dir| dir.join(crate::OWN).is_file())
            .expect("the tests run inside the repository")
            .to_path_buf()
    }

    /// A file of the repository as it is now, read at run time, never built in.
    fn live(path: &str) -> String {
        std::fs::read_to_string(root().join(path)).expect("the repository holds the file")
    }

    fn ely_live() -> Vec<Source> {
        ely_sources(&live("Cargo.toml")).expect("Cargo.toml patches all five")
    }

    #[test]
    fn the_live_documents_pass_as_they_are() {
        let ely = ely_live();
        for path in crate::REV_DOCS {
            assert_eq!(drift(path, &live(path), &ely), [] as [&str; 0]);
        }
    }

    #[test]
    fn one_rev_changed_in_a_live_document_s_entries_names_its_crate() {
        let ely = ely_live();
        for path in crate::REV_DOCS {
            let (patches, found) = read(path, &live(path));
            assert_eq!(found, [] as [&str; 0]);
            for (index, name) in GPUI.iter().enumerate() {
                let mut moved = patches.clone();
                let entry = moved[0].1[index]
                    .as_mut()
                    .expect("the document patches the crate");
                entry.1 = "0000000".to_string();
                let found = compare(path, &moved, &ely);
                assert_eq!(found.len(), 1, "{found:?}");
                assert!(
                    found[0].contains(&format!(": {name} at rev 0000000 of ")),
                    "{found:?}"
                );
            }
        }
    }
}
