# AGENTS.md

Ely GPUI Component. A component library for GPUI, in light and dark.

This file holds what every change needs. Before working in a crate or folder, read its own `AGENTS.md`; every crate also follows `crates/ely-core/AGENTS.md`, the component rules. Decisions live in `docs/adr/`.

## Stack

- Rust 1.100 (gpui's floor), edition 2024. A Cargo workspace (`docs/adr/0001-workspace.md`): `ely-core` (chapters 1–14), one crate per later chapter in `crates/ely-<chapter>`, `ely-desktop`, the root `ely-gpui-component` re-exporting all, and `crates/ely-gallery`.
- gpui, gpui_platform and gpui_web come from Zed's `gpui`, `gpui_platform` and `gpui_platform_web` on crates.io, pinned with `=` to the version GPUI Kit holds (now `0.3.0`, ADR 0068). Every other dependency takes a caret, and `Cargo.lock` holds the build.
- `[patch.crates-io]` swaps gpui's five crates, `gpui`, `gpui_platform_{windows,macos,linux}` and `gpui_renderer_d3d11`, for one rev of the version's branch of `ELY-Open-Source/ely-gpui-pre` (now `gpui-0.3.0`), shared with ELYTerminal and ElyOffice (ADRs 0067, 0068).
- A gpui fix is made in `ely-gpui-pre` alone and pushed, then the rev here moves; it never goes into `vendor/`. An upstream upgrade opens a new version branch there, and the three projects move together.
- `vendor/` keeps only non-gpui crates.io crates with Ely's fix, swapped in by `[patch.crates-io]`: first commit as published, the fix after.
- An app on Ely must write the same five gpui `[patch.crates-io]` entries itself, at this repository's rev, and `vendor/`'s, because a patch does not reach a dependent.
- A dependency beyond gpui is named, with its license and why it is there, in the `AGENTS.md` of the crate that brings it. A new one adds its line there and passes `cargo deny`.

## 门禁

完成的唯一证据是 verify 通过。命令：`cargo verify`

verify 在 Windows、macOS、Linux 上是同一条命令：用项目自己的语言或任务运行器写，不用 shell 脚本，不写死路径分隔符和系统命令。CI 在这三个系统上各跑一遍 verify。

verify 的完整形态依次跑：格式和 lint、类型检查、构建、测试、一次真实运行（启动应用或示例，走通主流程后关掉，只连本地或测试资源）、本仓库的机械规则；不适用的环节跳过。退出码非 0 就是没完成。它要能在多个 worktree 里同时跑：端口和数据目录不写死，不扫描 `.cindy-worktrees/`。

机械规则用现成的 lint、工具和测试来查，不自己写解析器；这样查不了的，留在下面当文字规则。由 verify 检查的有：手写的源码单文件不超过 1000 行；没有未使用的代码。

- `cargo verify` runs at the root; it is `scripts/verify`, and `scripts/AGENTS.md` names each check. It fails by its exit status; a pipe into `tail` hides it.
- Its real run opens the gallery, shoots one page light and dark into `target/verify/run` and quits; it needs a display and moves the pointer.
- It also holds rules written in `crates/ely-core/AGENTS.md` and `scripts/AGENTS.md`: the panic list, theme values over raw `px()`, one-line comments, rustdoc on every public item, shipped copy through `i18n::text`, `Platforms:` doc lines, `web_time::Instant`.
- CI runs it on GitHub-hosted Linux, Windows and macOS, beside `api`, `semver`, `deny`, `msrv`, `pixels`, `bench` and `site`. A public API change commits its `api/` snapshot (`scripts/api.py --write`, on Linux).
- Every pressable thing is a Tab stop with a role and a name on the element that takes focus; `gallery --audit` proves it on Windows, in CI.
- `cargo run -p ely-gallery` opens the gallery; `crates/ely-gallery/AGENTS.md` names its flags, captures and the web build. The site's commands are in `frontend/AGENTS.md`.
- Local builds run on [huacnlee/cargo](https://huacnlee.github.io/cargo/) over `cargo`: output in `~/.cargo/targets/`, binaries in `./target`. It ignores `--target-dir` and `CARGO_TARGET_DIR`; scripts ask `cargo metadata` where a build landed.

## Layout

- `crates/ely-core/src/<chapter>/`: chapters 1–14 of `gpui-components.md`, with `theme`, `motion`, `i18n`, `platform` and the bundled `assets`.
- `crates/ely-<chapter>/src`: a vertical chapter. It imports core's modules and earlier verticals under their chapter names, so `crate::theme` reads as before. Chapters import only earlier chapters.
- `src/lib.rs`: `ely-gpui-component`, which re-exports every crate under its chapter name; its `init` binds every crate's keys. `tests/` holds three apps an outside crate would write.
- `crates/ely-gallery`: the gallery, one page per chapter. `compat/kit`: Ely beside GPUI Kit. `api/`: the public API snapshots. `scripts/`: the gate and CI's checks.
- `TASKS.md` and `tasks/`: progress; `tasks/reviews.md` keeps every review round. `REVIEW.md`: how a change is reviewed.

## 规则

只写机器查不了的，最多 12 条。

- 不猜。API、接口、需求先查代码和文档；能复用就不新建。
- 只做要求的。不加抽象层，不留扩展点，不改无关代码。
- 错误必须暴露。不吞错，不兜底，修根因；定位不到就补日志并回报 BLOCKED。关键路径留日志。
- 修 bug 先写一个会失败的测试，优先写成属性测试，再改代码。
- 不放宽检查。不跳过测试，不加 sleep 或重试，不删断言。
- 不在项目目录外写任何东西，工具链自己的缓存除外。
- 用户可见文案用任务说明里的原文；缺了就回报 BLOCKED，不自己写。
- 注释最多 1 行，非必要不写；文档注释除外。
- 开发者只改自己 worktree 里的文件，只在它自带的分支上提交，不新建分支；不动主分支，不改 TASKS.md。
- A state live data or the outside world can reach logs an error naming its owner and draws a visible state, and the app runs on. An assert stays only on a caller's argument or a fact true by construction.
- Tests never depend on the host: what a test asserts holds on any machine. The few that read host fonts or a clock, and why they stay sound, are named in `crates/ely-core/AGENTS.md`.
- Every crate stays unstable until the owner signs `tasks/signoffs/<crate>.md`; a vertical crate also needs an outside user's feedback. A model never writes a sign-off or marks a crate stable (`tasks/stability.md`).

## 自进化

同一类问题出现两次，由 lead 另开一条任务：把它写成 verify 里的一项检查，同时删掉它取代的文字。查不了的，才加一行文字：写的人要守的加进「规则」，审的人要查的加进 REVIEW.md「项目专属」，各满 12 条先删再加。放宽或删除检查、改 REVIEW.md 的其他部分，只能在回报里提案，由人决定。
