# AGENTS.md: ely-desktop

Rules for `ely-desktop`, on top of the root `AGENTS.md` and `crates/ely-core/AGENTS.md`.

## Stack

- Omarchy: `notify` 8 (CC0-1.0, native only) watches Omarchy's current folder for `desktop::follow_omarchy` (`ely-desktop`); Omarchy's 22 themes' `colors.toml` (MIT, its `LICENSE` beside them) in `crates/ely-desktop/src/omarchy/themes` are the reader's fixtures, held to LF by `.gitattributes`, as Omarchy writes them, so a Windows checkout keeps their bytes.
- Linux's tray: `zbus` 5 (MIT) speaks D-Bus. `vendor/zbus` is 5.19.0 with RUSTSEC-2026-0724 fixed by hand, a header field or flag it does not know ignored, since the advisory's fix is in 6.9 alone; `src/native/bus.rs` holds it, as `cargo deny` checks no advisory against a crate from a path. It goes once `accesskit_unix`, `atspi`, `ashpd`, `oo7` and `notify-rust` in the lock all take `zbus` 6.9 or later.

## Rules

- Omarchy's theme reaches every component through `desktop::follow_omarchy`, which holds both modes' palettes while it follows: the theme's on its mode, Ely's on the other and while the folder has no colors; `stop_omarchy` gives Ely's back. Its palette passes `devtools::audit`, the table `tooling::A11yChecker` renders, or the theme is refused.
