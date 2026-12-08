//! gpui's patch: the documents tell an app to build the gpui that Ely's own `Cargo.toml` builds.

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

/// Each fenced toml block in Markdown, with the line its fence opens on.
fn toml_blocks(text: &str) -> Vec<(usize, String)> {
    let mut blocks = Vec::new();
    let mut open: Option<(usize, Vec<&str>)> = None;
    for (index, line) in text.lines().enumerate() {
        let fence = line.trim_end();
        match open.as_mut() {
            Some((at, lines)) if fence == "```" => {
                blocks.push((*at, lines.join("\n")));
                open = None;
            }
            Some((_, lines)) => lines.push(line),
            None if fence == "```toml" => open = Some((index + 1, Vec::new())),
            None => {}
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

    fn manifest(body: &str) -> String {
        format!("[package]\nname = \"a\"\n\n[patch.crates-io]\n{body}")
    }

    fn document(body: &str) -> String {
        format!("# Use\n\n```toml\n[patch.crates-io]\n{body}```\n")
    }

    fn ely() -> Vec<Source> {
        let body = entries(|name| format!("{name} = {{ git = \"{GIT}\", rev = \"{REV}\" }}"));
        ely_sources(&manifest(&body)).expect("five sources")
    }

    #[test]
    fn rev_written_before_git_passes() {
        let body = entries(|name| format!("{name} = {{ rev = \"{REV}\", git = \"{GIT}\" }}"));
        assert_eq!(drift("a.md", &document(&body), &ely()), [] as [&str; 0]);
    }

    #[test]
    fn a_wrong_rev_with_the_right_one_in_a_comment_fails() {
        let body = entries(|name| match name {
            "gpui-pre-macos" => {
                format!("{name} = {{ git = \"{GIT}\", rev = \"0\" }} # rev = \"{REV}\"")
            }
            _ => format!("{name} = {{ git = \"{GIT}\", rev = \"{REV}\" }}"),
        });
        assert_eq!(
            drift("a.md", &document(&body), &ely()),
            [format!(
                "a.md:3: gpui-pre-macos at rev 0 of {GIT}; Cargo.toml has rev {REV} of {GIT}"
            )]
        );
    }

    #[test]
    fn an_entry_without_spaces_passes() {
        let body = entries(|name| format!("{name}={{git=\"{GIT}\",rev=\"{REV}\"}}"));
        assert_eq!(drift("a.md", &document(&body), &ely()), [] as [&str; 0]);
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
            drift("a.md", "no toml here\n", &ely()),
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

    /// A copy of `text` passes as it is and fails, naming gpui-pre-macos, with that rev moved.
    fn named_when_one_rev_moves(path: &str, text: &str) {
        let ely = ely_sources(CARGO).expect("Cargo.toml patches all five");
        assert_eq!(drift(path, text, &ely), [] as [&str; 0]);
        let rev = &ely[2].1;
        let moved: String = text
            .lines()
            .map(
                |line| match line.trim_start().starts_with("gpui-pre-macos") {
                    true => line.replace(rev.as_str(), "0000000") + "\n",
                    false => line.to_string() + "\n",
                },
            )
            .collect();
        assert_ne!(moved.trim_end(), text.trim_end(), "{path} names the rev");
        let found = drift(path, &moved, &ely);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains(": gpui-pre-macos at rev 0000000 of "),
            "{found:?}"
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
}
