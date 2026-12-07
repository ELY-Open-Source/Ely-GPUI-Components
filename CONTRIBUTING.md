# Contributing

Thanks for helping. Bugs, component requests and pull requests are all welcome.

## Before you start

- Try the component live at https://elygpui.com/components/ first; it may already do what you need.
- Open an issue from a template (Bug Report, Component Request or Other) before a large change, so we agree on the shape first.

## Setup

- Rust 1.100 with `rustup target add wasm32-unknown-unknown`. No full Xcode needed: gpui compiles its shaders at runtime.
- For the website: Node 24 and pnpm 11.
- Development happens on macOS; the capture tool needs it.

```sh
cargo run -p ely-gallery              # every chapter, light and dark
cargo run -p ely-gallery -- --page forms
```

## Where things go

- A component lives in its chapter's crate: `crates/ely-core/src/<chapter>/` for chapters 1–14, `crates/ely-<chapter>/src` after. One component, one home; anything that duplicates another points to it.
- Its demo is a story on the chapter's page, `crates/ely-gallery/src/pages/<chapter>.rs`. After adding or renaming a story, run `python3 scripts/stories.py`.
- `TASKS.md` and `tasks/` track every component; tick its line when it lands.
- The website is `frontend/`; its README section has the commands.

## House rules

The root `AGENTS.md` holds what every change needs; `crates/ely-core/AGENTS.md` holds the component rules every crate follows, and each crate or folder's own `AGENTS.md` adds its rules. Decisions are in `docs/adr/`. The ones reviews catch most:

- Colors, sizes, radii and shadows come from `cx.theme()`; no raw `px()` in components. Spacing uses gpui's rem helpers.
- Every component works in light and dark, at 280px wide, by keyboard (Tab reaches it, a 1px focus ring shows, Enter and Space press it), and holds still under reduced motion.
- Fail fast and log state changes; no silent fallbacks.
- A file holds one responsibility; `cargo verify` fails a source file past 1000 lines. A file under 40 lines is a module entry or a type of its own. Comments are one short line, and rare.
- A problem met twice becomes a check in `cargo verify`, not a line of prose; only what no check can hold is written down (`AGENTS.md`, 自进化). A new dependency gets a line in its crate's `AGENTS.md`; a decision gets a record in `docs/adr/`.

## Checks

```sh
cargo verify                             # fmt, clippy, tests, the web lint, a real run of the gallery, house rules
cd frontend && pnpm test && pnpm build && pnpm e2e   # when you touch the website
```

The command is the same on Windows, macOS and Linux, and CI runs it on all three for every pull request. `REVIEW.md` says how a change is reviewed. Fill in the pull request template: what and why, light and dark screenshots for anything that draws.

## License

Ely is MIT. Unless you say otherwise, what you contribute is licensed the same way.

## Opening a pull request on GitHub

1. Fork https://github.com/ELY-Open-Source/Ely-GPUI-Components and clone your fork:

   ```bash
   git clone https://github.com/<you>/Ely-GPUI-Components.git
   ```

2. Commit on a branch, push it to your fork, and open a pull request against `main`.
3. To update the pull request, push to the same branch.
