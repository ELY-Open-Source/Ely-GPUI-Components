//! The gate: `cargo verify`, run at the repository's root, passes only when every check a change must pass does.

mod revs;
mod scans;

use std::{
    fs,
    path::Path,
    process::{Command, ExitCode},
};

type Step<T = ()> = Result<T, String>;

const OWN: &str = "scripts/verify/Cargo.toml";
const KIT: &str = "compat/kit/Cargo.toml";
const CORE: &str = "crates/ely-core/src";
const GALLERY: &str = "crates/ely-gallery";
/// Where the real run writes its shots, inside this worktree's own target.
const SHOTS: &str = "target/verify/run";
/// The page the real run opens and shoots.
const PAGE: &str = "buttons";
/// Crates ely-core's graph must not hold.
const HEAVY: [&str; 7] = [
    "ratex-svg",
    "mermaid-rs-renderer",
    "alacritty_terminal",
    "isolang",
    "rqrr",
    "notify",
    "zbus",
];
/// The documents that tell an app which gpui rev to patch in.
const REV_DOCS: [&str; 2] = ["README.md", "frontend/src/docs/installation.md"];
const SOURCES: [&str; 9] = [
    "*.rs", "*.py", "*.sh", "*.ts", "*.tsx", "*.mjs", "*.css", "*.html", ":!vendor",
];

fn main() -> ExitCode {
    match gate() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => {
            eprintln!("verify: failed");
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("verify: {error}");
            ExitCode::FAILURE
        }
    }
}

fn gate() -> Step<bool> {
    if !Path::new(OWN).is_file() {
        return Err(format!("no {OWN} here; run from the repository's root"));
    }
    let python = python()?;
    build_rules(python)?;
    real_run()?;
    run(python, &["scripts/stories.py", "--check"], &[])?;
    run(python, &["scripts/stability.py"], &[])?;
    let mut pass = passes(python, &["scripts/links.py"])?;
    pass &= passes(python, &["scripts/platforms.py"])?;
    pass &= core_stays_light()?;
    pass &= licenses_match()?;
    pass &= revs_match()?;
    pass &= house_scans()?;
    Ok(pass)
}

/// Format, lints, tests and docs: the gate's own crate, the workspace, the Kit compat crate and the web lint.
fn build_rules(python: &str) -> Step {
    // The panic list and the web lint both build for wasm32.
    let installed = read("rustup", &["target", "list", "--installed"])?;
    if !installed
        .lines()
        .any(|target| target == "wasm32-unknown-unknown")
    {
        return Err("the web lint needs wasm32: rustup target add wasm32-unknown-unknown".into());
    }
    let own = ["--manifest-path", OWN];
    cargo(&["fmt"], &own, &["--check"])?;
    cargo(
        &["clippy"],
        &own,
        &["--all-targets", "--", "-D", "warnings"],
    )?;
    cargo(&["test"], &own, &["--quiet"])?;
    run("cargo", &["fmt", "--all", "--check"], &[])?;
    let workspace = ["--workspace", "--exclude", "ely-gallery", "--all-features"];
    run(
        "cargo",
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--all-features",
            "--",
            "-D",
            "warnings",
        ],
        &[],
    )?;
    run(python, &["scripts/panics.py"], &[])?;
    cargo(&["test"], &workspace, &["--lib", "--quiet"])?;
    cargo(&["test"], &workspace, &["--doc", "--quiet"])?;
    run(
        "cargo",
        &[
            "test",
            "-p",
            "ely-gpui-component",
            "--all-features",
            "--test",
            "*",
            "--quiet",
        ],
        &[],
    )?;
    // The docs as docs.rs builds them: default features, `docsrs` set.
    run(
        "cargo",
        &[
            "doc",
            "--workspace",
            "--exclude",
            "ely-gallery",
            "--no-deps",
            "--quiet",
        ],
        &[("RUSTDOCFLAGS", "--cfg docsrs -D warnings")],
    )?;
    kit()?;
    // gpui_web's wasm_thread asks for an unstable feature, as in scripts/web.sh.
    run(
        "cargo",
        &[
            "clippy",
            "-p",
            "ely-gallery",
            "--target",
            "wasm32-unknown-unknown",
            "--",
            "-D",
            "warnings",
        ],
        &[
            ("RUSTC_BOOTSTRAP", "1"),
            ("ELY_GALLERY_ASSETS", "https://example.invalid/"),
        ],
    )
}

/// Ely beside the newest GPUI Kit: a release that moves Kit's gpui pin fails to resolve here.
fn kit() -> Step {
    let found = read(
        "cargo",
        &["search", "gpui-kit", "--limit", "1", "--color", "never"],
    )?;
    let newest = found
        .lines()
        .find_map(|line| line.strip_prefix("gpui-kit = \"")?.split_once('"'))
        .map(|(version, _)| version)
        .filter(|version| !version.is_empty())
        .ok_or("crates.io named no gpui-kit release")?;
    let kit = ["--manifest-path", KIT];
    cargo(&["generate-lockfile"], &kit, &[])?;
    cargo(&["update"], &kit, &["-p", "gpui-kit", "--precise", newest])?;
    cargo(&["fmt"], &kit, &["--check"])?;
    cargo(
        &["clippy"],
        &kit,
        &["--all-targets", "--", "-D", "warnings"],
    )?;
    cargo(&["test"], &kit, &["--quiet"])
}

/// Opens the gallery, draws one page in light and in dark, shoots both and quits.
fn real_run() -> Step {
    if Path::new(SHOTS).exists() {
        fs::remove_dir_all(SHOTS).map_err(|error| format!("remove {SHOTS}: {error}"))?;
    }
    run(
        "cargo",
        &[
            "run",
            "-p",
            "ely-gallery",
            "--quiet",
            "--",
            "--page",
            PAGE,
            "--window",
            "1000x600",
            "--still",
            "--capture",
            SHOTS,
        ],
        &[],
    )?;
    let [light, dark] = ["light", "dark"].map(|mode| format!("{SHOTS}/{PAGE}-{mode}.png"));
    let sizes = drawn(&bytes(&light)?, &bytes(&dark)?)?;
    for (shot, size) in [light, dark].iter().zip(sizes) {
        eprintln!("verify: the gallery drew {shot}, {size} bytes");
    }
    Ok(())
}

/// The sizes of the page's two shots, once both hold a drawn page.
fn drawn(light: &[u8], dark: &[u8]) -> Step<[usize; 2]> {
    if light.is_empty() || dark.is_empty() {
        return Err("the real run left an empty shot".into());
    }
    if light == dark {
        return Err(
            "the real run shot one picture for light and dark: the window drew nothing".into(),
        );
    }
    Ok([light.len(), dark.len()])
}

/// ely-core's graph, dev edges too, holds no heavy crate.
fn core_stays_light() -> Step<bool> {
    let mut pass = true;
    for name in HEAVY {
        let tree = Command::new("cargo")
            .args(["tree", "-p", "ely-core", "--target", "all", "-i", name])
            .output()
            .map_err(|error| format!("cargo tree did not start: {error}"))?;
        let (out, err) = (
            String::from_utf8_lossy(&tree.stdout),
            String::from_utf8_lossy(&tree.stderr),
        );
        if tree.status.success() && !out.trim().is_empty() {
            eprintln!("ely-core pulls {name}\n{out}");
            pass = false;
        } else if !tree.status.success() && !err.contains("did not match any packages") {
            eprintln!("cargo tree failed for {name}\n{err}");
            pass = false;
        }
    }
    Ok(pass)
}

/// Each published crate carries Ely's MIT notice, the root's own text.
fn licenses_match() -> Step<bool> {
    let root = bytes("LICENSE")?;
    let mut pass = true;
    for name in entries("crates")? {
        let license = format!("crates/{name}/LICENSE");
        if name == "ely-gallery" || !Path::new(&format!("crates/{name}")).is_dir() {
            continue;
        }
        if fs::read(&license).ok().as_ref() != Some(&root) {
            eprintln!("{license} differs from LICENSE");
            pass = false;
        }
    }
    Ok(pass)
}

/// README's and the installation guide's gpui patch name the git and rev Cargo.toml patches in.
fn revs_match() -> Step<bool> {
    let ely = match revs::ely_sources(&text("Cargo.toml")?) {
        Ok(ely) => ely,
        Err(found) => return Ok(clean("gpui's patch in Cargo.toml:", &found)),
    };
    let mut found = Vec::new();
    for path in REV_DOCS {
        found.extend(revs::drift(path, &text(path)?, &ely));
    }
    Ok(clean("gpui's patch not as in Cargo.toml:", &found))
}

fn house_scans() -> Step<bool> {
    let mut pass = true;
    let sources = tracked(&SOURCES)?;
    let rust: Vec<&String> = sources
        .iter()
        .filter(|path| path.ends_with(".rs"))
        .collect();
    let mut stacked = Vec::new();
    for path in &rust {
        stacked.extend(scans::stacked_comments(path, &text(path)?));
    }
    pass &= clean("multi-line comments:", &stacked);

    let agents = text("AGENTS.md")?;
    if agents.len() > scans::AGENTS_BYTES {
        eprintln!("AGENTS.md passes 10 KB; move module rules to their own AGENTS.md");
        pass = false;
    }
    pass &= clean(
        "rules in AGENTS.md past three lines:",
        &scans::agents_form(&agents),
    );

    for path in &sources {
        let lines = scans::lines(&text(path)?);
        if lines > scans::SOURCE_LINES {
            eprintln!("{path} has {lines} lines, past 1000; split it by responsibility");
            pass = false;
        } else if lines > scans::WARN_LINES {
            eprintln!("warning: {path} has {lines} lines; split it by responsibility");
        }
    }
    let mut prose = tracked(&["*AGENTS.md"])?;
    prose.extend(["README.md".to_string(), "TASKS.md".to_string()]);
    prose.extend(
        entries("tasks")?
            .into_iter()
            .filter(|name| name.ends_with(".md"))
            .map(|name| format!("tasks/{name}")),
    );
    for path in &prose {
        let lines = scans::lines(&text(path)?);
        if lines > scans::WARN_LINES {
            eprintln!("warning: {path} has {lines} lines; split it by responsibility");
        }
    }

    let mut libraries = vec!["src".to_string()];
    libraries.extend(
        entries("crates")?
            .into_iter()
            .filter(|name| name != "ely-gallery")
            .map(|name| format!("crates/{name}/src"))
            .filter(|src| Path::new(src).is_dir()),
    );
    let (mut raw, mut deferred) = (Vec::new(), Vec::new());
    for path in libraries
        .iter()
        .map(|dir| walk(dir))
        .collect::<Step<Vec<_>>>()?
        .concat()
    {
        if !path.ends_with(".rs") {
            continue;
        }
        let contents = text(&path)?;
        if is_component(&path) {
            raw.extend(scans::raw_px(&path, &contents));
        }
        if !path.starts_with(&format!("{CORE}/primitives/layer.rs")) {
            deferred.extend(scans::holding(&path, &contents, "deferred("));
        }
    }
    pass &= clean("raw px in components:", &raw);
    pass &= clean("gpui deferred outside primitives::raise:", &deferred);

    let (mut instants, mut clocks) = (Vec::new(), Vec::new());
    for path in [walk("src")?, walk("crates")?].concat() {
        let contents = bytes(&path)?;
        instants.extend(scans::std_instants(&path, &contents));
        if path.ends_with(".rs") {
            clocks.extend(scans::clock_reads(
                &path,
                &String::from_utf8_lossy(&contents),
            ));
        }
    }
    pass &= clean(
        "std Instant panics in the browser, use web_time::Instant:",
        &instants,
    );
    // Drawn time reads typography::format::now, which a capture holds still.
    pass &= clean("read the time through typography::format::now:", &clocks);

    let manifest = text(&format!("{GALLERY}/Cargo.toml"))?;
    for file in entries(&format!("{GALLERY}/examples/docs"))? {
        let Some(name) = file.strip_suffix(".rs") else {
            continue;
        };
        let path = format!("path = \"examples/docs/{name}.rs\"");
        let example = format!("name = \"docs_{name}\"");
        if !manifest.lines().any(|line| line == path)
            || !manifest.lines().any(|line| line == example)
        {
            eprintln!(
                "{GALLERY}/examples/docs/{file} needs [[example]] docs_{name} in {GALLERY}/Cargo.toml"
            );
            pass = false;
        }
    }
    Ok(pass)
}

/// A component's file: a library source outside the theme, motion and tests.
fn is_component(path: &str) -> bool {
    !(path.starts_with(&format!("{CORE}/theme/"))
        || path.starts_with(&format!("{CORE}/motion/"))
        || path.contains("/tests/")
        || path.ends_with("/tests.rs")
        || path.ends_with("/testing.rs"))
}

/// Prints what a scan found under its title; true when it found nothing.
fn clean(title: &str, found: &[String]) -> bool {
    if found.is_empty() {
        return true;
    }
    eprintln!("{title}\n{}", found.join("\n"));
    false
}

/// Windows names its Python python.
fn python() -> Step<&'static str> {
    ["python3", "python"]
        .into_iter()
        .find(|name| {
            Command::new(name)
                .arg("--version")
                .output()
                .is_ok_and(|output| output.status.success())
        })
        .ok_or_else(|| "no python3 or python on PATH".into())
}

fn cargo(command: &[&str], scope: &[&str], rest: &[&str]) -> Step {
    run("cargo", &[command, scope, rest].concat(), &[])
}

/// Runs a command to its end; anything but success fails the gate there.
fn run(program: &str, args: &[&str], envs: &[(&str, &str)]) -> Step {
    if passes_with(program, args, envs)? {
        Ok(())
    } else {
        Err(format!("{program} {} failed", args.join(" ")))
    }
}

/// Runs a check whose failure the gate reports at its end.
fn passes(program: &str, args: &[&str]) -> Step<bool> {
    passes_with(program, args, &[])
}

fn passes_with(program: &str, args: &[&str], envs: &[(&str, &str)]) -> Step<bool> {
    eprintln!("verify: {program} {}", args.join(" "));
    let status = Command::new(program)
        .args(args)
        .envs(envs.iter().copied())
        .status()
        .map_err(|error| format!("{program} did not start: {error}"))?;
    Ok(status.success())
}

/// A command's standard output; anything but success fails the gate.
fn read(program: &str, args: &[&str]) -> Step<String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("{program} did not start: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "{program} {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    String::from_utf8(output.stdout).map_err(|error| format!("{program} wrote no UTF-8: {error}"))
}

/// The files git tracks or would, by pathspec; one deleted here and not yet committed is left out.
fn tracked(specs: &[&str]) -> Step<Vec<String>> {
    let listed = read(
        "git",
        &[
            &[
                "ls-files",
                "-co",
                "--exclude-standard",
                "--deduplicate",
                "--",
            ],
            specs,
        ]
        .concat(),
    )?;
    Ok(listed
        .lines()
        .filter(|path| Path::new(path).is_file())
        .map(str::to_string)
        .collect())
}

fn text(path: &str) -> Step<String> {
    fs::read_to_string(path).map_err(|error| format!("read {path}: {error}"))
}

fn bytes(path: &str) -> Step<Vec<u8>> {
    fs::read(path).map_err(|error| format!("read {path}: {error}"))
}

/// A directory's entries by name, sorted.
fn entries(dir: &str) -> Step<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(dir).map_err(|error| format!("list {dir}: {error}"))? {
        let entry = entry.map_err(|error| format!("list {dir}: {error}"))?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|name| format!("{dir} holds a name that is no UTF-8: {name:?}"))?;
        names.push(name);
    }
    names.sort();
    Ok(names)
}

/// Every file under a directory, with forward slashes on each OS.
fn walk(dir: &str) -> Step<Vec<String>> {
    let mut files = Vec::new();
    for name in entries(dir)? {
        let path = format!("{dir}/{name}");
        if Path::new(&path).is_dir() {
            files.extend(walk(&path)?);
        } else {
            files.push(path);
        }
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::drawn;

    #[test]
    fn a_window_that_draws_nothing_fails_the_real_run() {
        assert_eq!(drawn(b"light", b"dark"), Ok([5, 4]));
        assert!(drawn(b"", b"dark").is_err());
        assert!(drawn(b"light", b"").is_err());
        assert!(drawn(b"black", b"black").is_err());
    }
}
