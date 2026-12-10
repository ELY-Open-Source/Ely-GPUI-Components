# Tasks

Goal, round of 2026-12-07 (T62–T72): a Cindy automation scans this repository's issues and PRs every 12 hours and the lead session it wakes lands or answers each one; the gpui source stays the head of `ely-gpui-pre`'s branch for crates.io's newest `gpui-pre`; CI stays green. Baseline: 5 open PRs (#21, #23, #26, #27, #28), 3 open issues (#22, #24, #25), no automation, rev 95b1ddd3 the `0.3.16` head, crates.io's newest 0.3.16, CI green at c406cdef. Target: 0 open PRs and 0 open issues but those waiting on their author, each with a reply; one active automation bound to the lead session; the rev the branch head; CI green on `main`'s head.

Progress truth. Work runs top to bottom. No item is skipped.
Each `T` item ends with a review in a herdr split pane, three rounds at most: codex (`gpt-6-astra`, effort `max`) through T24d round 2; from T24d round 3, after codex ran out of quota on 2026-09-26, a Claude session on Fable 5.1 at max effort, at the user's word; from T44a round 2, codex again, as the user asked; from T45d round 2, Claude Code on Fable 5.1 at high effort, at the user's word; from T50a, codex `gpt-6.1-sol` at `max`, at the user's word.

Per-component lines live in `tasks/`. Tags there:

| Tag | Meaning |
|-----|---------|
| `→ path` | Alias or duplicate. One home, at `path`. |
| `native` | gpui ships it. The gallery shows the native call. |
| `host` | Ely draws the UI. The host app supplies the engine data. |
| `prove` | Needs a crate or platform API not yet proven with gpui. |
| `blocked` | Cannot be real on gpui. Reason given. |
| `(Txx)` | Built early in task `Txx` as a dependency. |

## Items

- [x] T00 Foundation: package, theme, motion, assets, Icon, Button, gallery shell, docs
- [x] T01 Primitives — `tasks/ch01-10.md`
- [x] T02 Typography
- [x] T03 Layout
- [x] T04 Window & Shell
- [x] T05 Buttons & Actions
- [x] T06a Forms · Text
- [x] T06b Forms · Selection
- [x] T06c Forms · Date & Time
- [x] T06d Forms · Color
- [x] T06e Forms · Files
- [x] T06f Forms · Other
- [x] T06g Forms · Structure
- [x] T07a Navigation · Tabs & paths
- [x] T07b Navigation · Places
- [x] T07c Navigation · Palettes & tour
- [x] T08a Menus · Menu & hosts
- [x] T08b Menus · Bar, search & pie
- [x] T09a Overlays · Popovers & dialogs
- [x] T09b Overlays · Guides & floats
- [x] T10a Feedback · Messages
- [x] T10b Feedback · States
- [x] T11a Loading · Spinners & skeletons — `tasks/ch11-20.md`
- [x] T11b Loading · Progress & states
- [x] T11c Motion · Presence & order
- [x] T11d Motion · Effects
- [x] T12a Data Display · People & numbers
- [x] T12b Data Display · Records
- [x] T12c Data Display · Media
- [x] T12d Data Display · Codes & measures
- [x] T13a Lists & Trees · Lists
- [x] T13b Lists & Trees · Trees
- [x] T13c Lists & Trees · Files
- [x] T14a Tables · Core
- [x] T14b Tables · Columns & rows
- [x] T14c Tables · Grids
- [x] T15a Charts · Cartesian
- [x] T15b Charts · Parts and spreads
- [x] T15c Charts · Flows and relations
- [x] T16a Finance · Market charts
- [x] T16b Finance · Technical analysis
- [x] T16c Finance · Quotes & book
- [x] T16d Finance · Trading
- [x] T16e Finance · Markets & assets
- [x] T17a Editor · Core
- [x] T17b Editor · Intelligence
- [x] T17c Editor · Search
- [x] T17d Editor · Panels
- [x] T17e Editor · Status items
- [x] T18 Terminal
- [x] T19 Git
- [x] T20 Debug
- [x] T21a Documents · Editing — `tasks/ch21-30.md`
- [x] T21b Documents · Reading
- [x] T21c Documents · Knowledge
- [x] T22 Collaboration
- [x] T23a AI Chat · Messages
- [x] T23b AI Chat · Citations
- [x] T23c AI Chat · Input
- [x] T23d AI Chat · Conversations
- [x] T23e AI Chat · Welcome
- [x] T24a Agent · Tool calls
- [x] T24b Agent · Progress
- [x] T24c Agent · Changes
- [x] T24d Agent · Previews
- [x] T24e Agent · Environment
- [x] T24f Agent · Control and cost
- [x] T25a Generative · Prompt and settings
- [x] T25b Generative · Queue and results
- [x] T25c Generative · Canvas
- [x] T25d Generative · Sound and motion
- [x] T25e Generative · Models
- [x] T25f Generative · Data and prompts
- [x] T26a Media · Images
- [x] T26b Media · Crop and annotate
- [x] T26c Media · Video
- [x] T26d Media · Audio and controls
- [x] T26e Media · Capture and devices
- [x] T27a Files · Items
- [x] T27b Files · Explorer
- [x] T27c Files · Find and look
- [x] T27d Files · Transfers
- [x] T28a Messaging · Channels
- [x] T28b Messaging · Messages
- [x] T28c Messaging · People
- [x] T28d Messaging · Calls
- [x] T28e Messaging · Stickers and GIFs
- [x] T29a Mail · Boxes and lists
- [x] T29b Mail · Reading
- [x] T29c Mail · Writing
- [x] T29d Mail · Sorting
- [x] T30a Calendar · Months
- [x] T30b Calendar · Time grid
- [x] T30c Calendar · Agenda and people
- [x] T30d Calendar · Editing
- [x] T31a Project · Tasks — `tasks/ch31-43.md`
- [x] T31b Project · Issues and boards
- [x] T31c Project · Plans
- [x] T31d Project · Time and databases
- [x] T32a Canvas · Plane — `tasks/ch31-43.md`
- [x] T32b Canvas · Tools — `tasks/ch31-43.md`
- [x] T32c Canvas · Panels — `tasks/ch31-43.md`
- [x] T32d Canvas · Graphs and boards — `tasks/ch31-43.md`
- [x] T33a DB & Dev Tools · Databases — `tasks/ch31-43.md`
- [x] T33b DB & Dev Tools · Data formats — `tasks/ch31-43.md`
- [x] T33c DB & Dev Tools · APIs — `tasks/ch31-43.md`
- [x] T33d DB & Dev Tools · Tools and machines — `tasks/ch31-43.md`
- [x] T34 Dashboard — `tasks/ch31-43.md` (its two maps lines wait for T41)
- [x] T35 Settings — `tasks/ch31-43.md`
- [x] T36a Account · Sign in — `tasks/ch31-43.md`
- [x] T36b Account · Profile and access — `tasks/ch31-43.md`
- [x] T36c Account · Billing and team — `tasks/ch31-43.md`
- [x] T37a Onboarding · Flows and highlights — `tasks/ch31-43.md`
- [x] T37b Onboarding · Help — `tasks/ch31-43.md`
- [x] T38a Interaction · Pointer — `tasks/ch31-43.md`
- [x] T38b Interaction · Keys, scroll and focus — `tasks/ch31-43.md`
- [x] T39a Theme · Editing — `tasks/ch31-43.md`
- [x] T39b Theme · Importing — `tasks/ch31-43.md`
- [x] T39c Theme · Platform — `tasks/ch31-43.md`
- [x] T40a i18n — `tasks/ch31-43.md`
- [x] T40b a11y — `tasks/ch31-43.md`
- [x] T41a Maps · View — `tasks/ch31-43.md`
- [x] T41b Maps · Layers — `tasks/ch31-43.md`
- [x] T41c Maps · World — `tasks/ch31-43.md`
- [x] T42a Misc · Time — `tasks/ch31-43.md`
- [x] T42b Misc · Numbers — `tasks/ch31-43.md`
- [x] T42c Misc · Codes and checks — `tasks/ch31-43.md`
- [x] T42d Misc · Asking and learning — `tasks/ch31-43.md`
- [x] T42e Misc · Terms and notices — `tasks/ch31-43.md`
- [x] T42f Misc · Web — `tasks/ch31-43.md`
- [x] T42g Misc · Export and import — `tasks/ch31-43.md`
- [x] T43a Tooling · Workbench — `tasks/ch31-43.md`
- [x] T43b Tooling · Inspection — `tasks/ch31-43.md`
- [x] T43c Tooling · Catalogs — `tasks/ch31-43.md`
- [x] T44a Capture · Roots: roots still on `w_full` drop it, checked at 280px and in padded cards
- [x] T44b Port · Build: gpui and gpui_platform from Zed's repo by git at 1a28cff; the crate, its tests and the gallery build, and check.sh passes
- [x] T44c Port · Parity: every page and scripted state captured light and dark and matched against T44a's shots; AGENTS.md's gpui 0.2.2 and taffy 0.9 rules re-tested at 1a28cff and rewritten
- [x] T44d Web · Stories: the gallery builds for wasm32 through gpui_web; one story per component, chosen by URL, themed by the host page; what cannot run in a browser says why
- [x] T45 Website: `frontend/` rebuilt after `frontend-reference/` (serro.ai's language: heavy titles, thin faint text, hairlines, one accent), Vite 8, pnpm, React 19, TanStack Router, light and dark; isometric line miniatures that grow cell by cell on a marimba beat; every story live, a native capture where a browser cannot run it; no box inside a box, no subheadings; run locally, not published
- [x] T45a Site · Stack: the old `frontend/` replaced by Vite 8, React 19 and TanStack Router under pnpm; routes `/`, `/components/`, `/components/$page/$story`; theme, fonts, the stories manifest
- [x] T45b Site · Iso: isometric line miniatures on a canvas, no perspective, hidden lines removed, cells growing on a sixteenth-note marimba beat, playable under the pointer, light and dark, still under reduced motion
- [x] T45c Site · Home: a full-screen hero and full-screen sections, each a miniature beside its live component, counts, the chapters as a city of plinths, a closing call; motion from scroll and route changes
- [x] T45d Site · Components: the chapter index and the story page redesigned; live stories without frames, native captures for what a browser cannot run, search, keys
- [x] T45e Site · Local: the gallery bundle built for localhost and the site served for the owner to see; not published
- [x] T46 E2E: Playwright against the built site
- [x] T46a Site · Owner's notes: the city title whole, header icons on one line, less space above a story, no visible scroll bars, each story named by its first component, every page laid out at phone, tablet and desktop widths
- [x] T47 Ship: GitHub repo (public), CI, Cloudflare deploy through `npx wrangler`
- [x] T48 Docs: a Docs tab after gpui-kit.com/docs, a rail of guides, an on-this-page list, previous and next; every claim checked against the code, every full Rust sample an example `scripts/check.sh` compiles and the page imports as text
- [x] T48a Docs · Frame: the Docs tab, `/docs/` and `/docs/$page/`, Markdown pages, the rail, the on-this-page list, previous and next, code blocks, light and dark, phone to desktop
- [x] T48b Docs · Introduction: what Ely is, the order to read, what is stable, a first example, license
- [x] T48c Docs · Installation: Rust, the git dependencies, gpui_platform's fonts, runtime shaders, the gallery as a check, what `init` refuses
- [x] T48d Docs · Getting started: an app from `init` to a window under a root `FocusScope`, with a Button
- [x] T48e Docs · Theme: modes, tokens through `cx.theme()`, high contrast, color-blind safe charts, an owner's palette
- [x] T48f Docs · Focus and keyboard: Tab and Shift-Tab, the root scope, tab stops, the focus ring, overlays that take and give back focus
- [x] T48g Docs · Motion: durations, reduced motion, springs, motion from a change
- [x] T48h Docs · Icons, fonts and assets: `Assets`, `IconName`, adding icons, the embedded fonts, file icons
- [x] T48i Docs · Overlays: what draws over the page, dialogs, popovers, toasts
- [x] T48j Docs · Internationalization: the `I18n` global, catalogs, right-to-left
- [x] T48k Docs · WebAssembly: the web gallery build, its URL, the host protocol, what stays native
- [x] T48l Docs · Testing: the `test-support` feature, frames, clocks and reduced motion in tests
- [x] T48m Docs · E2E: the Docs routes, rail, list, previous and next, and code blocks under Playwright
- [ ] T49 Acceptance: live URL and MVP checklist
- [x] T50a Rendering · Plan: chapter 44 in the PRD, `tasks/ch44.md`, these lines
- [x] T50b Rendering · Surface: `rendering::RenderSurface`, tested — `tasks/ch44.md`
- [x] T50c Rendering · Gallery: a Rendering page, its story, `stories.json`; the gallery runs on Linux
- [x] T50d Rendering · Web: the story runs live on the site from the wasm gallery, checked in a browser
- [x] T50e Rendering · Platforms: CI builds and tests the crate on Linux, macOS and Windows, arm64 and x86_64
- [x] T50f Rendering · Docs: a guide with an example `scripts/check.sh` compiles; AGENTS.md
- [x] T50g Rendering · Acceptance: the checklist, item by item
- [x] T51 Showcase · an apps page fed by a public repo — `tasks/showcase.md`
- [x] T52 Logo · an isometric mark for the header, favicon and OG image — `tasks/logo.md`
- [x] T53 Panics · handlers move into `new`, live states log and show, asserts audited — `tasks/panics.md`
- [x] T54 GPUI Kit · Ely and Kit share one app and one window — `tasks/kit.md`
- [x] T55 Omarchy · every component wears Omarchy's theme when the app follows it — `tasks/omarchy.md`
- [ ] T56 Optimization · OPTIMIZATION.md's 28 items, the workspace split first — `tasks/optimization.md`
- [x] T57 PR #19 · review, main merged into its branch, merge
- [x] T58 Showcase · Colab Playground in the catalog, live on elygpui.com
- [x] T59 Issue #18 · page transitions and shared elements; the sidebar's fold
- [ ] T60 Acceptance · `cargo verify` on Omarchy Linux, Windows and macOS at the last commit; the table
- [x] T61 gpui · one source: the five gpui crates patch to one rev of `ELY-Open-Source/ely-gpui-pre`'s `0.3.16` branch, shared with ELYTerminal and ElyOffice; `vendor/gpui-pre*` goes
- [x] T62 Automation · a Cindy schedule, every 12 hours, bound to the lead session: issues, PRs, replies, the `ely-gpui-pre` rev, CI
- [x] T63 Hosts · the Mac and Omarchy build this repository with huacnlee cargo and Rust 1.100.1
- The owner's order, 2026-12-08: no Windows build, test or `cargo verify` on the lead's computer; they run on the remote Windows host at port 7884 (`WIN-VVDE0R06MIM`, 8 cores, 24 GB, huacnlee cargo 0.103.0-2, Rust 1.100.1 with wasm32 added that day). A developer pushes its own branch to `origin` as `cindy/<name>` (CI runs on `main` and PRs alone), and the host checks the sha out in a worktree of its own and runs the command in the desktop session. This replaces "a developer does not push" for its own branch only; the lead's merge gate runs there too. Found there on 2026-12-08: three cargo runs started together stopped for 6.5 hours with no rustc alive, each `Blocking waiting for file lock`, the same stall that held the local builds for 12 hours; the host now runs one job at a time, the rest queue. Its jobs set `CARGO_SHARE_WORKSPACE_UNITS=0`, so each worktree builds its own crates.
- [x] T64 PR #23 and issue #22 · `ColumnShell`'s ground stays inside `ResizeBorder`'s rounded corners
- [x] T65 PR #26 · a form control's frame keeps focus from a focus-tracking ancestor
- [ ] T66 PR #27 · Chat: a code block drawn elsewhere joins the drag selection
- [!] T67 PR #28 · ely-terminal: kitty keyboard, mouse and focus reporting
- [x] T68 PR #21 · `elyterminal-0.1.1`, a branch from before the workspace: what `main` lacks lands, the PR is answered and closed
- [ ] T69 Issue #24 · Windows: a blurred client-decorated window shows no empty band at its edges
- [ ] T70 Issue #25 · `CodeEditor` soft wrap
- [x] T71 Gate · `cargo verify` fails when a gpui rev in `README.md` or the installation guide is not `Cargo.toml`'s
- [ ] T72 Acceptance · this round's table; T60a's three-host run with it
- [ ] T75 CI · `pixels (macos-latest)` failed on `7bb9d71d`, a push that changes `scripts/verify` and `TASKS.md` alone: ten `primitives-light` shots, 0.067% each
- [x] T74 Test · `ely-documents`' `cells_past_the_head_keep_their_text_as_written` holds a clock and failed once under load
- [ ] T73 CI · `bench` fails on unchanged code: runs 47964358883 and 47965047352 on `main`, both on commits that change only `TASKS.md`
- [x] T78 (2026-12-10: review round 1 FAIL, round 2 PASS; `cargo verify` exit 0 in CI's three `gate` jobs and `bench` passed on 1defed22, run 48443941956; the owner approves 380 ms; `scripts/bench.py`, `scripts/test_bench.py` and `scripts/AGENTS.md` carry it) CI · `bench`'s absolute budget fails on a slow runner: `markdown_read_2mib` 345.08 ms (run 48217264025, 0cbcd0c0), 346.83 ms (run 48254561978, 2873c71f) 341.72 ms (run 48307737450, b4cb53d9) and 360.19 ms (run 48387781674, f4bbe4c9, base +0.4%) over its budget, then 330 ms, base equally slow (-0.2%, +0.2%); passing runs read 212 to 293 ms. The owner raised the budget to 380 ms on 2026-12-10.
- [x] T76 Takeover · the scan's schedule bound to the lead session of 2026-12-08; the round of 2026-12-07's open items finished by the lead on `main`
- [x] T77 CI · `deny` fails on `5c8e02f9`: crates.io yanked serde 1.0.229
- [x] T79 (review round 1 PASS at 3596a15e; CI's `api` on it is run 48272478733) CI · `api` fails on `2d6fb87b` (run 48268170456): #28's `Terminal` gained `accepts_text_input` from gpui's `EntityInputHandler`, and `api/ely-terminal.txt` was not written. The line goes in where `scripts/api.py`'s diff puts it, line 177.
- [x] T80 (review round 2 PASS at e8d02c91; the grid inherits weight and style, so the rule reaches a light or italic face) PR #32 (icefery, 33de9fde) · ely-terminal: a bold run is the base weight plus 300, up to black; a plain run keeps the base style. Done when the head is an ancestor of `main`, `cargo test -p ely-terminal --lib paint::tests` passes, `cargo verify` exits 0. Then a reply on #32.
- [x] T81 (review round 1 PASS at 4852a812) PR #33 (icefery, 1233d64b) · ely-git: `DiffViewer::on_close` folds an opened stretch back; its fold row stays above the lines. Done when the head is an ancestor, `cargo test -p ely-git --lib folds` passes, `api/ely-git.txt` matches CI's `api`, `cargo verify` exits 0. Then a reply on #33.
- [x] T82 (review round 3 PASS at b75e31c5; shutdown stops handling events and asks the reader to stop; a Linux test waits on the program's pidfd, 10 s, named in ely-core's AGENTS.md) PR #34 (icefery, 1a062cba) · ely-terminal: `Terminal::shutdown`, idempotent, and `Drop` calls it. Done when the head is an ancestor, the unix test runs on Linux, `api/ely-terminal.txt` matches CI's `api`, `cargo verify` exits 0. Then a reply on #34.
  - The lead, 2026-12-09: the three PRs share base 3596a15e and touch `CHANGELOG.md` alone in common; they merge into `main` in number order and are reviewed as one batch. Their CI runs wait on `action_required`, a fork's first-run approval.
- [x] T83 (2026-12-10: review round 2 PASS; the owner skips it; the 2 s ceiling stays and a failure on it is reported, not hidden) CI · `gate (ubuntu-24.04)` failed on `f41b3980` (run 48335302468): `tree::html_block`'s `references_and_long_runs_read_as_a_browser_reads_them` read 256 KiB of `&` in 2.156 s, past its 2 s ceiling; the same test passed in `gate` on `7ee6239b` and `323f5f7c`. `crates/ely-core/AGENTS.md` names this ceiling among the eight. The bound cannot move to `documents::work`'s steps, as T74's did: html5ever's tokenizer decodes the references and no counter reaches it. Found by the lead, 2026-12-09. The owner skipped it on 2026-12-10: the 2 s ceiling stays.
- [ ] T84 PR #35 (icefery, b93916d7) · ely-git: `DiffLine::no_newline` marks a line with no line end, and `DiffViewer` says "No newline at end of file" under it, unified or split; ten languages' copy and a second gallery viewer. Done when the head is an ancestor of `main`, `cargo test -p ely-git --all-features` passes, `api/ely-git.txt` matches CI's `api`, `cargo verify` exits 0. Then a reply on #35.
- [ ] T85 PR #36 (icefery, 87124c8d) · ely-editor: bracket pairing skips the lex of a line with no `( ) [ ] { }`. Done when the head is an ancestor, `cargo test -p ely-editor --lib` passes, `bench` passes, `cargo verify` exits 0. Then a reply on #36.
- [ ] T86 PR #37 (icefery, c0c2d6e2) · ely-terminal: a link's text leaves out a wide glyph's filler column, so a URL or path holding one links whole; `Terminal::text()` adds no space after a wide character. Done when the head is an ancestor, `cargo test -p ely-terminal --lib --features test-support` passes, `cargo verify` exits 0. Then a reply on #37.
  - The lead, 2026-12-10: the three PRs share base 685bcba8 and touch `CHANGELOG.md` alone in common; they merge into `main` in number order and are reviewed as one batch. Their CI runs wait on `action_required`, a fork's first-run approval.

## T76 detail

Round of 2026-12-08, at the owner's word: a new lead session takes the 12-hour scan and every open item above. The lead implements on `main` itself: no worktree, no new branch, three agents at most at once. Workers: `advisor` (Claude Code, `claude-fable-5-2`, medium), `reviewer` (codex, `gpt-6.2-sol`, high), `writer` (Antigravity ACP, `gemini-4-neon`, medium); the three read and write nothing. Up to eight issue and PR items share one review. Replies on GitHub come from `writer`, posted as written.

Baseline at the takeover, 2026-12-08T20:00Z: open PRs #27, #28, and the drafts #30 (T73a) and #31 (T75a); open issues #24, #25; no reply on any since the round of 2026-12-07. `ely-gpui-pre`'s `0.3.16` head `95b1ddd3` equals the five revs here, in ELYTerminal and in ElyOffice; crates.io's newest `gpui-pre` is 0.3.16. CI on `main`: four runs red (`bench`, `pixels (macos-latest)`), `6b96a8fd` running.

Decisions the lead took for the owner, the recommended option each time:

- The scan runs at 00:00 and 12:00 America/New_York, as in T62: "noon each day" and "every 12 hours" both hold.
- The schedule of 2026-12-07, `0eb702d6`, is on no reachable computer (this one, the Mac mini, the MacBook Air); `AHF-YANG-ACTUAL` and `raidenmei-oamrchy` were offline, so nothing was deleted. The new one: `Ely GPUI Components 12-hour scan`, id `64945f9d-2eb9-42bb-b198-7769b4f98bf1`, cron `0 0,12 * * *`, bound to session `d2bce7cc`, silent when idle.
- The four `cindy/*` branches of 2026-12-07 (T66a `serene-hodgkin`, T73a `happy-hertz`, T74a `noble-bohr`, T75a `gentle-bohr`) are pushed and clean. The lead reads each, finishes it in commits on `main` and merges it there; a branch is not a new one. Their worktrees stay until their branch is on `main`.
- Hosts. The lead's computer is `RaidenMei`, Windows, the order's port 7888 host. Mac (port 6632, the Mac mini) and Omarchy (port 6689) take this round's tests; Windows gates run on the remote host at port 7884 (`WIN-VVDE0R06MIM`), by the owner's order of 2026-12-08 above. The three accept a password alone, so the lead logs in through a helper under `target/` that is removed at the round's end.
- Order, after the advisor's review: T63a's probe half (toolchain and a clean clone at `main`'s head on the Mac and Omarchy; its `cargo verify` half stays with T72a); T74a; T73a; T66a, one more review first, since the branch holds commits after its round 2; T75a, beside T66a; T69a's Windows diagnosis started early, since a gpui cause needs an `ely-gpui-pre` commit and a rev move in three projects; T67a to T67c, #28's head merged into `main` once and pushed after T67c; T69b; T70a to T70c; T62b when the clock runs it; T72a.
- Branches merge with true merges, no squash or rebase, so a PR's head stays an ancestor. `gentle-bohr`'s one commit is a diagnostic and never reaches `main`; only T75a's root fix does.
- Drafts #30 and #31 end merged or closed with a reply, in T73a and T75a. Their runs (T73a's three `bench` runs, T75a's two `pixels (macos-latest)`) run on their existing branches.
- `markdown_read_2mib`'s budget: 330 ms until 2026-12-10, then 380 ms by the owner's word (T78).
- Not this round's: ` M .gitignore` and `OPTIMIZATION.md` in the lead's tree stay out of every commit.

## T62–T72 detail

Round of 2026-12-07, at the owner's word: the lead splits, dispatches, merges and records, and writes no feature code; developers are Cindy workers `dev-1` to `dev-5` (Claude Code, `claude-opus-5-5`, effort `medium`), each in its own worktree; the reviewer is `reviewer` (codex, `gpt-6.2-sol`, effort `high`), three rounds at most, by `REVIEW.md`; user-visible copy comes from `writer`. The lead runs on the Windows host `RaidenMei`; the Mac and Omarchy are the other test hosts.

Decisions the lead took for the owner, the recommended option each time:

- This file keeps its name. The order says to rename a `TASKS.md` with another goal; this one is the repository's ledger, named by `AGENTS.md`, and every round before appended to it. The goal stands at its top.
- The scan runs at 00:00 and 12:00 America/New_York. The order says both "noon each day" and "every 12 hours"; the second holds the first.
- No automation for this repository existed on any reachable computer (two were offline), so nothing was deleted; ELYTerminal's and ElyOffice's stay.
- `AGENTS.md` at the start: nothing of the project's own repeats or contradicts 门禁 or 规则 after the merge of 2026-12-07, so it is unchanged. `cargo verify` is named there, passes on `main` (CI run 47953222806) and skips `.cindy-worktrees/`, so no gate item comes first.
- Every item adds a `CHANGELOG.md` line. Items run side by side all the same; a developer merges `main` before its report, and the lead merges one at a time.
- A PR lands as `tasks/github.md` says: a developer merges the PR's head into its own branch, fixes what the gate and `AGENTS.md` ask in commits after, and the lead merges that branch, so GitHub marks the PR merged.
- The plan review of 2026-12-07 (reviewer, 14 lines) is taken whole: tests run with `--features test-support`; #28 is reviewed in three passes and #25 built in three, each on one branch; #21 is listed before anything is ported; #24 names who fixes a gpui cause.
- T49 and T56 stay open: this round's goal does not name them.

Nothing here needs the owner: the hosts' logins came with the order and are written nowhere in the repository.

- [x] T62a The schedule exists. Done when `schedule_list` on this computer shows one active entry for this repository, cron `0 0,12 * * *`, its target this session. Files: none. Created 2026-12-07: `Ely GPUI Components 12-hour scan`, id 0eb702d6-43af-44b1-a2ac-6644e181b89c, silent when idle.
- [x] T62b (2026-12-09: run af489d3a fired 05:00Z and finished success; its line is `tasks/github.md`'s 2026-12-09T07:50Z; `schedule_list` with `device="all"` shows no other entry for this repository; AHF-YANG-ACTUAL and raidenmei-oamrchy still offline) The schedule's first run. Done when `schedule_list_runs` for `64945f9d` (T76; `0eb702d6` is gone) shows a finished run, `tasks/github.md` holds that scan's line (issues and PRs seen, crates.io's newest `gpui-pre`, the branch head against `Cargo.toml`'s rev, the last CI run on `main`), and `schedule_list` with `device="all"` shows no second entry for this repository on the two computers offline on 2026-12-07, or names them as still offline. Files: `tasks/github.md`.
- [x] T63a (2026-12-09: `cargo verify` exit 0 on both at `323f5f7c`, then `origin/main`, under T72a; the commits after it change `TASKS.md`, `tasks/acceptance.md` and `tasks/github.md` alone; both clones fast-forwarded to `80f1f658`, clean, equal to `origin/main`) The Mac and Omarchy are ready. Done when on each `cargo --version` names huacnlee, `rustc +1.100.1 --version` prints 1.100.1, `rustup target list --installed --toolchain 1.100.1` holds `wasm32-unknown-unknown`, `git status --porcelain` is empty, `git rev-parse HEAD` equals `git ls-remote origin refs/heads/main`, and `cargo verify` exits 0. Files: `tasks/acceptance.md`. Probed 2026-12-07: both hold huacnlee cargo 0.103.0-2, Rust 1.100.1 with the wasm target, Python 3.14 and a clean clone (the Mac's verify clone at 21c8b33e, Omarchy's at e8f26090, 15 GB free there); the clones move and `cargo verify` runs with T72a's commit. Probed again 2026-12-08 by the new lead, through the order's ports: the Mac (6632, the Mac mini, clone `~/Documents/GitHub/Ely-GPUI-Components-verify`) and Omarchy (6689, `~/Documents/Github/Ely-GPUI-Components`) hold huacnlee cargo 0.103.0-2, Rust 1.100.1 with `wasm32-unknown-unknown`, a clean tree at `main`'s head `6b96a8fd`; the probe half is done, the `cargo verify` half stays with T72a.
- [x] T64a (dev-1; review round 1 FAIL, round 2 PASS at 79f71045, merge rework PASS at c9087402, `cargo verify` exit 0 on the remote host; on main as c9087402; #23 and #22 answered, #22 closed 2026-12-08. The lead chose one shared `primitives::Scoped<T>` over a third copy of `forms::naming`'s scope element, so `forms/naming.rs` and `primitives/` joined the files. Not covered: a real Linux compositor, the test runs on the test platform with client decorations simulated) PR #23's head merged; the fix holds on `main`'s tree. Done when `git merge-base --is-ancestor <PR #23 head> HEAD` exits 0; a test fails when `ColumnShell`'s ground is drawn square inside a floating `ResizeBorder` and passes with the fix, by what the element paints and not by the radius it computes, run as `cargo test -p ely-core --features test-support shell`; `cargo verify` exits 0. After the merge the lead captures the floating gallery's corner on Omarchy, then replies on #23 and #22 and closes #22. Files: `crates/ely-core/src/shell/columns.rs`, `frame.rs`, their tests, `CHANGELOG.md`.
- [x] T65a (dev-2; review round 1 FAIL, round 2 PASS at 215fcc5c; merged as 9ff2950e, `cargo verify` exit 0 on the remote host; #26 answered 2026-12-08. Logged: a disabled field's own text area still takes focus through gpui's `track_focus`, `forms/text/actions.rs:433`, there before the PR) PR #26's head merged. Done when the head is an ancestor, `cargo test -p ely-core --features test-support forms::tests::focus` passes, `cargo verify` exits 0. Then a reply on #26. Files: `crates/ely-core/src/forms/{group,input,slider,tags}.rs`, `forms/tests/`, `CHANGELOG.md`.
- [!] T66a (dev-3; paused 2026-12-07, resumed 2026-12-08 on the remote host; merged by the lead as f99faacd; review rounds 1 and 2 on the branch FAIL, round 3 FAIL at f99faacd, so pushed by the review rule and T66b holds what is left; `cargo test -p ely-documents --features test-support select` 52 passed, `cargo verify` exit 0 on Windows with 1.100.1) PR #27's head merged. Done when the head is an ancestor; a new test drags from prose across a code block drawn through the `code` hand-off and the copy holds the code's bytes, failing on `main`, run as `cargo test -p ely-documents --features test-support select`; `api/` and `CHANGELOG.md` follow a public change; `cargo verify` exits 0. Then a reply on #27. Files: `crates/ely-chat/src/code.rs`, `crates/ely-documents/src/{lib,render}.rs`, `render/select*`, `api/`, `CHANGELOG.md`.
    - Unresolved, round 3: `crates/ely-documents/src/render/select.rs:147`: a code block under a gpui `div().hidden()` fills its seat in `CodeBlock::render` (`crates/ely-chat/src/code.rs:106`), but the hidden div skips its children's prepaint, where the layout gets bounds; a stored layout counts as laid out, so `layout.bounds()` unwraps missing bounds on a press, and `copied` (line 187) copies the hidden code.
    - Unresolved, round 3: `crates/ely-documents/src/render/select.rs:95`: `settle` (line 129) leaves the seat's generation open and only `Gather::finish` (line 299) moves it, so a seat cloned past its frame stays writable until the body gathers again; held into a later callback, or in a frame without the body, it replaces the drawn text and layout or returns the old wash. The stale-seat test (`render/select/tests.rs:382`) covers only a body that has gathered again.
- [!] T66b (review rounds 1 and 2 FAIL, advisor (b) gave a one-shot seat per frame; round 3 FAIL on the working tree over c383ce9c, pushed by the three-round rule; `cargo test -p ely-documents --features test-support select` 57 passed, four new tests fail on f99faacd, `cargo verify` exit 0 on Windows with 1.100.1) T66a's two round-3 findings, on `main`. Done when a lib test holds a code block under a hidden div: a press there does not panic and Copy leaves its bytes out; a lib test holds a seat cloned past its frame, written in a later callback with no gather between, changing neither the drawn text, the layout nor the wash; each fails on f99faacd; `cargo verify` exits 0. Then a reply on #27. Files: `crates/ely-documents/src/render/select.rs`, `render/select/tests.rs`, `crates/ely-chat/src/code.rs`.
  - Unresolved, round 3: `CodeSelect::prepainted`'s rustdoc (`render/select.rs:415`) says any call outside the text's prepaint leaves no bounds and a press panics; a refused call (unfilled, laid or superseded seat) changes nothing, so the trigger is accepting a layout before it has bounds.
- [!] T67a (merged by the lead as 56fadde3; review rounds 1, 2 and 3 FAIL, advisor (b) after round 2; round 3 FAIL at 4b679de7, pushed by the three-round rule and T67e holds what is left; `cargo test -p ely-terminal --features test-support` 48 and 8 passed, `cargo verify` exit 0) Unresolved: with `CSI > 3 u` (disambiguation and event types, not all keys) a held Backspace, Tab or Enter sends one byte, since the unmodified branch of `keys.rs:269` returns the legacy byte on Press alone; kitty sends it on press and repeat. PR #28's head merged into the developer's branch; the kitty keyboard protocol reviewed alone. Done when the head is an ancestor and `cargo test -p ely-terminal --features test-support` passes with tests named for press, repeat and release, alternate keys and associated text, and the macOS key cases. Not merged to `main` yet. Files: `crates/ely-terminal/src/{keys,input,lib}.rs`.
- [x] T67b (round 3 PASS at 4b679de7) PR #28: mouse reporting, SGR and legacy xterm, reviewed alone on the same branch. Done when tests named for press, release, motion and wheel in both encodings pass. Depends: T67a. Files: `crates/ely-terminal/src/{mouse,view}.rs`.
- [x] T67c (round 3 PASS at 4b679de7) PR #28: focus reporting, `pty.rs` and the whole. Done when tests for focus in and out pass, `git diff main -- api/` is shown (the plan expects none), `CHANGELOG.md` holds its line and `cargo verify` exits 0; the branch merges to `main` once. Then a reply on #28. Depends: T67b. Files: `crates/ely-terminal/src/{pty,view}.rs`, `CHANGELOG.md`.
- [x] T67d (2026-12-10: review round 2 PASS; the owner left it to the lead; decided: no change. `ely-gpui-pre` tracks upstream `gpui-pre` for three projects, and a public field upstream lacks would fork its API; `keys.rs:19` documents the limit and its test pins it) ely-gpui-pre · a keystroke carries its unshifted key on macOS, Windows and Linux, so `ely-terminal` reports a shifted symbol's alternate key. Found on Linux in T67a's round 2 (advisor, 2026-12-09): `gpui-pre-linux` turns Ctrl+Shift+= into key "+" with Shift cleared, and the base key is lost; today the symbol goes without its alternate, pinned by `a_symbol_whose_shift_the_platform_consumed_goes_without_its_alternate`. A layout table in Ely would be wrong on every layout but US. The proposal, not taken: an `ely-gpui-pre` commit on its three platform crates and a rev move in three projects. Files it would touch: `target/ely-gpui-pre/gpui-pre/src/platform/keystroke.rs`, `gpui-pre-{macos,windows,linux}`'s keystroke mapping, `crates/ely-terminal/src/keys.rs`.
  - The lead, 2026-12-09, by reading the source at `ely-gpui-pre` 0a828137 (no key was pressed on a real keyboard): all three platforms clear Shift and report the typed symbol. `gpui-pre-macos/src/events.rs:476-487` takes `chars_with_shift` unless the key is a lowercase letter; `gpui-pre-windows/src/keyboard.rs:145` takes `get_shifted_key` when the conversion applies (OEM and digit keys); `gpui-pre-linux/src/linux/platform.rs:1577` clears Shift on one-character keys whose case does not change. gpui's `Keystroke` and `KeyDownEvent` have no field for the unshifted key, so the fix is a new public field set on three platforms: an API ely-gpui-pre would hold apart from upstream `gpui-pre`. `Keystroke` literals that would name it: 12 of 13 in ely-gpui-pre (one takes `..` from another), 2 of 3 here (`forms/hotkey.rs:107` takes `..stroke.clone()`), and ELYTerminal's and ElyOffice's. It needed a change to gpui's public input API shared by three projects; the owner left the choice to the lead on 2026-12-10, who keeps gpui's API, so the symbol goes without its alternate, as the test pins; `keys.rs`'s comments now say every platform. Still unchecked: a live keypress on each platform.
- [x] T67e (round 1 PASS at 5d83c244; `cargo verify` exit 0; modified releases stay suppressed by kitty's protocol note, while its encoder sends Shift-Enter's release under flags 3) T67a's round-3 finding, on `main`: under `CSI > 3 u` (disambiguation and event types, without all keys as escapes) an unmodified Enter, Tab or Backspace sends its legacy byte on press and repeat and nothing on release, as kitty's `key_encoding.c` does. Done when a test holds the three keys under flags 3 for press, repeat and release and fails on 4b679de7; `cargo verify` exits 0. Files: `crates/ely-terminal/src/keys.rs`.
- [x] T68a PR #21's 20 commits, written against `src/` before the workspace split, listed. Done when the report holds a table, one row a commit: on `main` already, with the path and commit (`c360498e`, `01ddf87e` and `0da6c594` hold its shell changes), or missing, with the files a port would touch. No file changes. Files: none.
- [x] T68b (nothing to port: T68a found all 20 commits on `main`, review round 2 PASS; #21 answered and closed 2026-12-07) What T68a found missing lands, each with a test, or is named with why not. Done when `cargo verify` exits 0 and each row marked missing shows its commit or its reason. Then a reply on #21 and the PR closed. Depends: T68a; T64a if it touches `shell/`; T65a if it touches `forms/tests/mod.rs`. Files: those T68a's table names.
- [x] T69a (review rounds 1 and 2 FAIL, advisor (b) moved the snapped measurement to T69b; round 3 PASS on the working tree over 34668edd; 44 shell tests; `cargo verify` exit 0 on Windows) Issue #24: the gallery opens a `ResizeBorder::glass()` window under `WindowDecorations::Client` and `Blurred`, and on Windows its content reaches the window's edge. Done when a test of `ResizeBorder`'s insets and of its resize hit zones fails before and passes after; the report holds, from Windows, `GetWindowRect` against `GetClientRect` of that window and a capture of its left, right and bottom edges, floating; `cargo verify` exits 0. The snapped measurement moved to T69b, 2026-12-09, by advisor (b): gpui reports `Server` on Windows at this pin, so this item changes nothing there and a snapped capture measures gpui's frame alone. Depends: T64a, T68b (`frame.rs`). Files: `crates/ely-core/src/shell/frame.rs`, `theme/tokens.rs`, tests, `crates/ely-gallery/src/`, `CHANGELOG.md`.
  - The lead, 2026-12-09, on this Windows 11 host at 150%. `gpui-pre-windows` at 95b1ddd has no `window_decorations`, so `Window::window_decorations` is `Server` on Windows and `ResizeBorder` draws a plain box there: Ely adds no inset on Windows. The gallery's Frosted window (`Client`, `Blurred`, `appears_transparent`, `ResizeBorder::glass()`), floating: `GetWindowRect` 862 x 521, `GetClientRect` 840 x 510 at (2140, 784), so the non-client frame is 11 px left, right and bottom, 0 top (8 px at 100%, as #24 measured); DWM's visible frame is 844 x 512, 2 px outside the client, and the capture shows the content at the drawn edge, no band. Maximized: the client is the work area, 5120 x 2088 at (0, 0). The frame is `handle_calc_client_size` (`gpui-pre-windows/src/events.rs:810`), which runs `DefWindowProcW` and restores only the top; Windows 11's backdrop leaves it out, Windows 10's accent blur, #24's host, covers it: T69b holds. Snapped: 信息不足, moved to T69b. Snapping needs a real Win+arrow or a drag; this host has no computer-use driver, installing one writes outside the project, and shell-synthesized input is refused. By the code only: `handle_calc_client_size` changes the frame only when `is_maximized` (`events.rs:812`), so a snapped window, not maximized, keeps the floating 11 px frame. #24 names both inset sources on Windows 10. On this pin Ely's 10 px `window_inset()` never reaches Windows, which reports `Server`; it applies where gpui reports `Client`, and `glass()` now drops it there, while an opaque frame keeps it.
- [!] T69b (review rounds 1, 2 and 3 FAIL; advisor (b) after round 2; `ely-gpui-pre` 744f50fa, ff4ee938, b219c592; `cargo verify` exit 0 at b219c592) Only if T69a shows the 8 px non-client band is gpui's: the fix is a commit with its test on `ely-gpui-pre`'s `0.3.16` branch, the ELYTerminal lead told, and the rev moves here everywhere it is written. Done when T69a's capture shows no band at the new rev and `cargo verify` exits 0. Then a reply on #24, closed. Without T69b, the reply and the close follow T69a. Depends: T69a, T71a.
  - The lead, 2026-12-09, on this Windows 11 host at 150%. `ely-gpui-pre` 744f50fa, then ff4ee938 after review round 1, on `0.3.16`: with a hidden title bar and a `Transparent` or `Blurred` backdrop, `handle_calc_client_size` leaves the client the whole window unless maximized; `handle_hit_test_msg` returns the eight resize edges within a frame's thickness of the client's edges (`edge_hit`); a left press on one of those edges goes to `DefWindowProc` before gpui sees a `MouseDown`, so content under the band cannot swallow the resize (`resizes`); `set_background_appearance` refits the frame through `refit_frame`, keeping the client in place (`reframe`), on the restore placement, on a hidden window's initial placement, and on the bounds saved for leaving fullscreen (`StyleAndBounds::reframed`). Unit tests: `a_see_through_window_resizes_from_every_edge_of_its_client`, `reframing_keeps_the_client_where_it_was`, `only_the_eight_resize_edges_resize`, `the_bounds_saved_for_fullscreen_follow_a_refit`. The gallery's Frosted window at ff4ee938: `GetWindowRect` 840 x 510 = `GetClientRect` 840 x 510 at (2140, 784), the client where it was at 95b1ddd (the window 862 x 521 then); non-client 0 on every side; `WM_NCHITTEST` gives `HTLEFT`, `HTRIGHT`, `HTBOTTOM`, `HTBOTTOMRIGHT` 2 px inside the edges and `HTCLIENT` at the centre, hit codes only, no press; `target/rh/t69b-r2-float.png`, taken with Frosted topmost, shows the sidebar's blur and the pane to the left, right and bottom edges (round 1's `t69b-rev.png` had caught another window over it). At 744f50fa, maximized through `ShowWindow`: the client is the work area, 5120 x 2088 at (0, 0); restored, 840 x 510 at (2140, 784) again. The gallery's opaque main window keeps 11 px left, right and bottom. The rev moves in `Cargo.toml`, `Cargo.lock` (the five sources alone), `README.md`, `frontend/src/docs/installation.md`, ADR 0067 and CHANGELOG. Not done here, for want of desktop input (no input driver on this host; installing one writes outside the project): the snapped rects and edge captures before and after, a real edge drag, and the fullscreen toggle; Windows 10 has no host.
  - The lead, 2026-12-09, after review round 2 and the advisor's judgment (b): `ely-gpui-pre` b219c592 on `0.3.16`. `refit_frame` measured `border_offset` in whatever state the window was in, fullscreen or maximized, while `calculate_window_bounds` applies it to the restored rectangle. It now sets the restored frame by the same arithmetic as the rectangle (`frame_offsets`: none when see-through, twice the side frame and the bottom frame otherwise); unit test `the_frame_offsets_follow_the_size_a_refit_gains_or_loses`. A window without `WS_THICKFRAME` (not resizable) has another frame thickness, so the see-through branches of `handle_calc_client_size` and `handle_hit_test_msg` and the refit apply to resizable windows alone. The Frosted window at b219c592: the log reads `frame refit, see-through true, frame offsets 0x0`; 840 x 510 window = client at (2140, 784), non-client 0, hit codes `HTLEFT`, `HTRIGHT`, `HTBOTTOM`, `HTBOTTOMRIGHT`, `HTCLIENT` at the centre; maximized through `ShowWindow` the client is 5120 x 2088 at (0, 0), restored 840 x 510 at (2140, 784) again; `target/rh/t69b-r3-float.png`. The fullscreen and maximized backdrop flips are held by the arithmetic test alone, not driven on a real window. `WM_DPICHANGED` and the settings handler still measure the cache in any state, as upstream did before 744f50fa; not changed here.
  - Moved from T69a, the reviewer's round-2 blocker, verbatim: "The snapped-window measurement and capture remain an explicit completion requirement. … The GPUI source shows that it adds no snap-specific adjustment, while `DefWindowProcW` still computes the non-client edges. The code reading cannot establish the snapped measurements or replace the capture." Done also needs, from Windows, `GetWindowRect` against `GetClientRect` and a capture of the left, right and bottom edges, snapped to an edge, before and after the fix. Snapping needs a real Win+arrow or drag: no host here has a computer-use driver and synthesized input is refused, so this waits for a person at a Windows desktop. No Windows 10 host exists, and Windows 11 hides the band; the reply on #24 asks the reporter for the snapped capture at the new rev, and #24 stays open until T69b.
  - Unresolved after round 3, the reviewer's blocker, verbatim: "The new resize guard checks the requested option, which does not guarantee a native sizing frame. WindowKind::PopUp is created without WS_THICKFRAME (:549–555), but it retains the requested is_resizable (:589), true by default (gpui-pre/src/platform.rs:2989). Open a PopUp with titlebar: None and window_background: Blurred, leaving is_resizable at its default. … The new guard admits that popup, and refit_frame subtracts the standard sizing-frame thickness from its placement even though that style was never applied. This changes the popup's initial bounds at the new rev. The same mismatch admits the popup to the synthetic resize bands in events.rs:1046." Also unresolved: the snapped before-and-after measurement and capture, a real edge drag, the fullscreen toggle and the backdrop flip while fullscreen or maximized on a real window (no input driver here), and Windows 10 (no host). The reply on #24 is posted at this commit and #24 stays open. The ELYTerminal lead is told at T69c's rev, not at b219c592, as b219c592 holds the popup fault.
- [x] T69c T69b's round-3 blocker: on `ely-gpui-pre`'s `0.3.16` branch, the see-through branches of `handle_calc_client_size` and `handle_hit_test_msg` and the refit in `set_background_appearance` apply only to a window whose style has `WS_THICKFRAME`, so a `WindowKind::PopUp` or a non-resizable window keeps gpui's behaviour before 744f50fa. Done when a unit test holds that rule, the Frosted window measures as at b219c592, the rev moves here everywhere it is written, `cargo verify` exits 0, and the ELYTerminal lead is told the rev through an ELYTerminal issue in the writer's words. Depends: T69b.
  - The lead, 2026-12-09: `ely-gpui-pre` d6f05102, then 21d46076 on `0.3.16`. `window_style` holds the style computation moved out of `WindowsWindow::new` unchanged; the window keeps `sizing_frame` = its created style has `WS_THICKFRAME`; the see-through branches of `handle_calc_client_size`, `handle_hit_test_msg` and `handle_nc_mouse_down_msg` and the refit in `set_background_appearance` read `sizing_frame` instead of `is_resizable`, so a `PopUp` (style 0) or a non-resizable window keeps the behaviour before 744f50fa. d6f05102 put `window_style` between `StyleAndBounds` and its `Copy` derive and did not build; 21d46076 moves the derive back. Found here: `cargo test -p gpui-pre-windows` inside `target/ely-gpui-pre` has no manifest of its own, so it ran in this workspace and tested the rev pinned here, not the clone; the T69b runs ("37 passed" at b219c592, told to the reviewer in round 3) tested ff4ee938, and b219c592's test first ran now. Run with the five patches pointed at the clone: `cargo test -p gpui-pre-windows --lib` runs 39 tests; `only_a_resizable_window_that_is_no_popup_has_a_sizing_frame`, `the_frame_offsets_follow_the_size_a_refit_gains_or_loses` and T69b's four pass; clippy and rustfmt clean. Upstream's `platform::tests::test_clipboard` failed 2 of 5 runs here (read back `None`): it reads the system clipboard, which other programs on this desktop use; not touched. The Frosted window built on the clone at 21d46076's source: log `frame refit, see-through true, frame offsets 0x0`; 840 x 510 window = client at (2140, 784), non-client 0, hit codes `HTLEFT`, `HTRIGHT`, `HTBOTTOM`, `HTBOTTOMRIGHT`, `HTCLIENT` at the centre; maximized 5120 x 2088 at (0, 0), restored 840 x 510 at (2140, 784); `target/rh/t69c-float.png`. A blurred `PopUp` is held by the unit test alone, not opened on a real window.
  - The lead, 2026-12-09, after review round 1 (FAIL: the test held `window_style` alone, so creation or a guard reading `is_resizable` again would pass it): `ely-gpui-pre` f26a6486. Creation stores `sizing_frame(&kind, is_resizable, is_minimizable)`; `handle_calc_client_size`, `handle_hit_test_msg`, `handle_nc_mouse_down_msg` and `set_background_appearance` ask `sheds_frame(sizing_frame, appearance)`; the test `a_see_through_backdrop_sheds_the_frame_of_a_resizable_window_that_is_no_popup` runs both: a default-resizable `PopUp` with `Transparent` or `Blurred` sheds nothing, `Normal`, `Floating` and `Dialog` resizable shed, non-resizable ones and `Opaque`, `MicaBackdrop`, `MicaAltBackdrop` do not. On the clone: 39 tests, the six T69 tests pass, `test_clipboard` failed again (system clipboard); clippy and rustfmt clean. Frosted built on the clone: log `frame offsets 0x0`, 840 x 510 window = client at (2140, 784), non-client 0, the same hit codes; `target/rh/t69c-r2-float.png`.
  - The lead, 2026-12-09, after review round 2 (FAIL: the test built its own eligibility, so creation's hand-assigned `sizing_frame: params.is_resizable` would pass it) and the advisor's judgment (b): the flag was a second derivation beside the style, set by a line no window-less test sees; remove the line. `ely-gpui-pre` 0a828137: the inner keeps `created_style`, the `CREATESTRUCTW` style `WM_NCCREATE` hands to `WindowsWindowInner::new`, which is by the API's contract the style `CreateWindowExW` was given; fullscreen's style strip does not touch it. `sheds_frame(style, appearance)` tests `WS_THICKFRAME` alone and `see_through`; the four guards ask it of `created_style`; `sizing_frame` and its field go. The test runs `sheds_frame(window_style(kind, resizable, _).1, appearance)`, the style creation computes. No test opens a real popup. On the clone: 39 tests pass, clippy and rustfmt clean. Frosted built on the clone: log `frame offsets 0x0` (the refit runs, so its created style has `WS_THICKFRAME`), 840 x 510 window = client at (2140, 784), non-client 0, the same hit codes; `target/rh/t69c-r3-float.png`.
  - Done 2026-12-09 at `ely-gpui-pre` 0a828137: review round 3 PASS; `cargo verify` exit 0; the ELYTerminal lead is told the rev in ELY-Open-Source/ELYTerminal#152, the writer's text. Unverified: a real blurred popup (unit test only), and the T69b gaps (snapped, edge drag, fullscreen toggle, Windows 10).
- [!] T70a Issue #25, the layout: `CodeEditor` takes a soft-wrap option, off by default. Done when lib tests hold a long line's rows at a width, a tab, a wide-character line and one very long line, and that off draws as before with its horizontal scroll; `api/` follows; `cargo verify` exits 0. Files: `crates/ely-editor/src/`, `api/`.
  - The lead, 2026-12-09. Assumption, from the code: `CodeEditor` has no horizontal scroll today; a row's code is `overflow_hidden`, so a long line runs past the view's edge and is clipped. "Off draws as before" means that. `CodeEditor::set_soft_wrap(bool)` turns it on at run time, as `set_typewriter` does; a builder form is not added. Rows wrap at the rows' width less the gutter, the text's one-column inset and one column for the caret, without indent: after a row's last whitespace, else at its last glyph that fits; whitespace may hang past the width, a glyph too wide alone keeps its row. A further row is `Row::Wrap(line, column)`, drawn with a blank gutter, no indent guides, the fold mark on the last row. Input over these rows is T70b's.
  - The lead, 2026-12-09, after review round 2 and advisor (b). Root cause: one line was laid out three times (`LineWrapper`'s per-character widths, the whole line, each cut piece), and each placed a column on its own; DirectWrite's tab stops count from each layout's start, so a caret missed its glyph. The rule now: the whole line's one layout gives break points, glyphs, carets, washes and dots; each row draws that layout shifted to its piece's start and clipped at its ends. Breaks come only at glyph starts. The test platform gives a tab one advance, so the Windows fault cannot fail a lib test; a capture of a wrapped tab on Windows comes with T70c's gallery story. Known limit, not fixed: a right-to-left run across a wrap. The whitespace dots stay their own layout (`→` for a tab), as with wrap off.
  - Unresolved after review round 3 (FAIL on 7b6cafea). `Measured` (`measure.rs:25`) lays the line out with the family's default weight and style, while the drawn `StyledText` (`line.rs:364`) inherits the window's text style; under an italic parent, or any inherited style that changes advances, breaks, clips and carets follow a layout other than the drawn one. The wrap cache (`view.rs:350`) keys on shown text and the matched pair alone, so a note whose font changes with the same words (an inlay replaced by ghost text, `ime.rs:24`) keeps stale breaks and clips text. Both need the drawn text's font, from the inherited style, to be `Measured`'s and the cache's key.
- [!] T70b Issue #25, input over wrapped rows. Done when lib tests hold the caret's vertical and line-end moves, a press mapped to its offset, a selection across a wrap, the IME's bounds on a wrapped row and a find match's place. Depends: T70a. Files: `crates/ely-editor/src/`.
  - The lead, 2026-12-09. Assumption, from the code: a `Selection` carries no side of a wrap, and adding one changes its public fields; so a caret at a row's boundary column draws at the next row's start, and a row that wraps on holds the caret up to the column before its boundary. Up, Down and Page move by drawn rows when wrap is on, keeping the column within the row; End goes to the row's last column, then the line's end; Home goes to a further row's start, then the line's start as before. A press past a wrapping row's end lands on its last column. T70a's `[!]` stands; this item builds on its rows as they are.
  - The advisor, 2026-12-09, moment (b) after round 2: with a note in a row, a row's carets are a set of offsets, not a column range; a caret sits before a note set in at its offset, the character after it. So row edges compare offsets with the row's first and last carets, and a range shows by the row its last character's glyph draws on.
  - Unresolved after review round 3 on c2609586: rows come from the last drawn frame, while text and notes are current. After `set_text` or an edit before the next draw, `select`'s reveal (`moves.rs:270` via `edit.rs:474`) finds a row in stale wrap starts, so a match on a new wrapped line scrolls to the wrong row; the gallery's Find calls `select` from its parent's render (`crates/ely-gallery/src/pages/editor/search.rs:41`, `:77`) before the editor lays out. `bounds_for_range` (`ime.rs:251`) likewise mixes a grown composition's measured text with the previous frame's row starts, so its caret box sits on the old row, past the wrap width. Fix: compute wrap starts for the current text on demand, not from `frame.rows`, or defer reveal and IME bounds to the next layout.
- [x] T70c Issue #25, the gutter, folding and the gallery. Done when lib tests hold logical line numbers beside wrapped rows and a fold over a wrapped line; a gallery story with `stories.json`; `CHANGELOG.md`; `cargo verify` exits 0. Then a reply on #25, closed. Depends: T70b. Files: `crates/ely-editor/src/`, `crates/ely-gallery/src/`, `CHANGELOG.md`.
  - Done 2026-12-09 at c418fb47: review round 2 PASS; `cargo verify` exit 0. The number cell's debug selector carries the drawn number, and `numbers_count_lines_and_a_fold_hides_a_wrapped_line` asserts line + 1 on each first row and none on further rows; the gallery's CodeEditor (Soft wrap) story; CHANGELOG. The #25 reply states T70a's and T70b's open limits.
- [x] T71a (dev-5; review rounds 1 to 3 FAIL, the third with two 待修 alone, so merged as c55c3fd0 by the lead order's step 4, `cargo verify` exit 0 on the remote host, and T71b holds what is left. Rounds 1 and 2 failed on the same kind, a parser of our own, for TOML then for Markdown; REVIEW.md point 6 already names it, so no new line) The rev check. Done when a test of the check fails one rev changed in `README.md` and, apart, one changed in `frontend/src/docs/installation.md`, `cargo verify` exits 0 unchanged, and `AGENTS.md` loses no line. Files: `scripts/verify/src/`, `scripts/AGENTS.md`.
- [>] T75a (dev-1) `pixels (macos-latest)`, run 48111298967 on `7bb9d71d` against `a9244916`: `primitives-light.png` and `-1` to `-9` each 0.067% changed, past the 0.05% line, with no component code between the two commits; the same job passed on `c406cdef`. Found by the merge check of 2026-12-08. Done when the report's pictures name what moved (the run's artifact), the cause is fixed at its root (a shot that is not still when taken, or a base and head built unlike, as `bench` was), a test or the capture's own check holds it, the 0.05% line and the 8-step channel line unchanged, `cargo verify` exits 0, and `pixels (macos-latest)` passes twice in a row on a draft PR. Files: those the cause names; `scripts/pixels.sh`, `crates/ely-gallery/src/` likely.
  - The lead, 2026-12-09. The ten pictures mark the sidebar's "Typography" glyphs alone: `nav.rs:119` is a plain `.hover`, so gpui's pointer sat on that row through the first page's light shots on one side, a real event after the first park (advisor (c)). The diagnostic run d6d57b37 (48136804326) logged the head's pointer at its rest in every shot and failed instead on `misc-light-7`/`-8`, 20%: T75b. A local repro on the Mac (cursor warped onto the row as the window opened, old park, new check) passed 3 of 3; a HID-level move is not run, since this host refuses shell-made input. The fix is the one consistent with the evidence, not a confirmed cause: on macOS `park` warps the real cursor to the rest as Windows does, and every shot fails, named, when gpui's pointer is outside the rest. The base side runs its own `park`, so the two runs on #31 prove the fix only for the head until it is on `main`. Depends: T75b.
  - Review round 1 FAIL (the check ran once before `steady`; AGENTS.md named the cursor move for Windows alone), round 2 PASS: every page shot goes through the check inside `steady`; `cargo verify` exit 0 on Windows; the Mac gallery shot primitives and misc, 36 shots, exit 0. Left: two `pixels (macos-latest)` passes in a row on #31.
  - The lead, 2026-12-09: 信息不足. CI on `main`, run 48240027301 (4a60d86f against 0835bf31, both with 34668edd, identical gallery code), failed `pixels (macos-latest)` again: the same ten `primitives-light` shots, 0.067%, the "Typography" glyphs alone, row background and number unchanged; no pointer check fired on either side. So the warp is not the fix. gpui applies `hover` to text from a flag (`div.rs` `compute_style`) that only a `MouseMoveEvent` reaching the row's listener changes, while the background reads the live hit test, so a stale flag fits; which side and which move set it is unknown, and a sub-pixel shift is not excluded. Advisor (c): `park` runs right after `select`, `fresh`, `choose`, before the frame for them is drawn (a local Windows capture logs each park before `render of <page>`), so its move is hit-tested against the old frame; add logs and name the event before any fix. Logged now in capture mode: every move the window takes, each park with gpui's pointer before and the system cursor after, both before each shot, the first render after each page and mode; `scripts/pixels.py` keeps base's shot beside every failing shot's picture. Both sides log once the base holds this commit.
  - The lead, 2026-12-09, 16:50Z: no recurrence since the logs. `pixels (macos-latest)` ran 18 times on `main` from 2873c71f (the logging commit) to 40130186: 16 passed, and c418fb47 and e63fbbf0 failed on the `editor` shots alone (T70c's Soft wrap story, meant); no `primitives-light` row in any. The last such row is 4a60d86f, run 48240027301. Three runs since were cancelled, GitHub's macOS runner not acquired. Still 信息不足: a cause is not named, so the item stays open and the logs wait for the next failing run.
- [x] T74a (dev-5's f20049fc, merged by the lead as b05f7b1e; review round 1 FAIL, three counted paths a known regression could leave; round 2 FAIL, `Parser::new_with_broken_link_callback` outside the lint; the advisor's (b): close the claim with evidence; round 3 PASS at a6d35168, each round-1 regression put back fails its test at about 16 times the steps; `cargo verify` exit 0 on the remote Windows host, `ely-documents` tests and clippy clean on Omarchy and the Mac. Every pulldown-cmark parse counts through `work::parser`, and `crates/ely-documents/clippy.toml` refuses `Parser`'s three constructors. Seven places in eleven tests still read the wall clock against a fixed ceiling, named in `crates/ely-core/AGENTS.md`) (widened 2026-12-08 to every test that asserts one timing against another: `tree::tests::inline::a_close_rebuilds_at_most_three_alike` failed dev-3's gate, "51.84757ms then 415.15879ms", and `document::tests::format::many_paragraphs_format_in_linear_time` failed the lead's merge gate for T71b, "6.2951ms then 74.25138ms"; three in one day on the shared host, so it goes first) `markdown::build::tests::cells_past_the_head_keep_their_text_as_written` (`crates/ely-documents/src/markdown/build/tests.rs:22`) asserts one timing against another and failed once in T65a's gate on the loaded remote host ("16.3997ms then 131.71504ms"), passing 3 of 3 alone. AGENTS.md: a test never depends on the host. Done when the test holds what it means without a clock (work counted, not timed) or is named with its reason in `crates/ely-core/AGENTS.md`'s list, and `cargo verify` exits 0. Files: `crates/ely-documents/src/markdown/build/tests.rs`.
- [x] T75b The gallery's `IframeEmbed` loads https://example.com in a capture, so `pixels` compares the network: run 48136804326 on d6d57b37, `misc-light-7` and `-8` 20.2% and 21.4%, the frame's area. Found by the lead reading T75a's diagnostic, 2026-12-09. Done when under `--still` the section draws its header alone, as the terminal's shell does, `crates/ely-gallery/AGENTS.md` names it, and `cargo verify` exits 0; the push carries a `Pixels-accepted:` line for the misc shots it changes. Files: `crates/ely-gallery/src/pages/misc/web.rs`, `crates/ely-gallery/AGENTS.md`.
- [x] T75c (review round 1 PASS at 080676f9; the band takes the window's width; `shell::tests` reads it) `gallery --page <slug> --story <slug> --capture <dir>` fails every shot: "the pointer left its rest Bounds { origin: (0, 0), size: 0 × 32 }". The story's rest band (`shell.rs:352`, `probe(REST, div().w_full().h(px(32.0)))`) lays out zero wide, and the rest check `capture.rs:124`, added in 34668edd, finds the parked pointer outside it. Found by the lead on 2026-12-09 while checking T70c's story; a whole-page capture works. Done when a story capture writes its shots and `cargo verify` exits 0. Files: `crates/ely-gallery/src/`.
  - Review round 1 PASS on the working tree over 23142859; `cargo verify` exit 0 on Windows; the Mac gallery shot primitives and misc, 36 shots, exit 0.
- [x] T73a (dev-2; merged as c085147a, review rounds 1 and 2 FAIL, round 3 PASS at 5c8e02f9; `bench` on cc1dca00, run 48187272736, passed three attempts in a row: jobs 147905553701, 147946761026, 147965086050) `bench`'s regression check holds on unchanged code; dispatched first, to the next developer free (three build at once). Found by the scan of 2026-12-08: run 47965047352 measured `terminal_scrollback_10k_lines` at 0.902 ms for the base `aef8cfad` and 1.103 ms for the head `dec98c32` on one runner, +22.8%, and the two differ in `TASKS.md` alone; run on `bf3e73cf`, again `TASKS.md` alone, `editor_typing_10k_lines` +10.2%; the base always runs first, the head second. T61a's +24% is the same two numbers, so that rise was this check's order, not the gpui source. Done when the job measures base and head so that order cannot decide (interleaved or alternating, the 10% line and the budgets unchanged), a test of `scripts/bench.py` holds it, and three `bench` runs in a row on one unchanged commit pass, shown by `gh run list`. Files: `scripts/bench.py`, `.github/workflows/ci.yml`, `scripts/AGENTS.md`.
- [x] T77a (the lead; review round 1 PASS: the two tracked locks change serde's versions and checksums alone; `cargo deny check` ok, `cargo verify` exit 0 on Windows with 1.100.1) `deny` in run 48183757204 on `5c8e02f9` failed: `serde`, `serde_core` and `serde_derive` 1.0.229 are yanked on crates.io; 1.0.230 is the newest. Found by the lead watching T73a's run, 2026-12-08. Done when `Cargo.lock` and `scripts/verify/Cargo.lock` lock 1.0.230, `cargo deny check` reports ok, `cargo verify` exits 0, and `deny` passes on the pushed commit. Files: `Cargo.lock`, `scripts/verify/Cargo.lock`.
- Decided 2026-12-10, 380 ms (T78): `markdown_read_2mib`'s budget was 330 ms, an absolute time on a shared runner. Run 47964358883 read 334.98 ms with the base on the same runner at +0.9%, on a runner twice as slow as the next (`table_scroll_100k_rows` 2.43 ms against 1.21 ms). Raising the budget or scaling it to the runner loosened a check, so it waited on the owner.
- [x] T71b (dev-5; review round 1 FAIL, round 2 PASS at af95dc7b; merged as d3261e80; the merge gate's first run failed on `many_paragraphs_format_in_linear_time`, T74a's kind, its second exit 0 on the remote host) The rev check's own tests, after T71a's round 3. Done when: the tests read `README.md` and the installation guide at run time, not through `include_str!` (huacnlee cargo keys a workspace crate by its own files' content, so a test binary built in another worktree from another README was reused: the lead's merge gate failed twice on a README that was right, until the host built per worktree with `CARGO_SHARE_WORKSPACE_UNITS=0`); they change a rev through the parsed entry, so quoted TOML keys in the live document and the right rev written once more in a document's prose both leave them passing; `cargo verify` exits 0. Files: `scripts/verify/src/revs.rs`.
- Decided 2026-12-10, all MIT: `ely-verify` and `ely-kit-compat` carry `license = "MIT"` and CI's `deny` checks `scripts/verify/Cargo.toml` too. Was: the gate crate `ely-verify` has no `license` field, so `cargo deny --manifest-path scripts/verify/Cargo.toml check` fails on it alone, and CI's `deny` does not reach that manifest at all; either add the field and a CI line, or leave the gate crate outside deny.
- [!] T72a (2026-12-09: the table is in `tasks/acceptance.md`; advisor (d) found CI not met then; run 48366167411 on `80f1f658` is success since; review rounds 1, 2 and 3 FAIL; advisor (b): the text was written from memory, not from the records; the done line's host clause restated 2026-12-09; pushed by the three-round rule) Acceptance. Done when `tasks/acceptance.md` holds this round's table against the target above: `gh pr list --state open` and `gh issue list --state open`, each number's state and reply link; the five revs against `git ls-remote`'s `0.3.16` head and `cargo search gpui-pre`; T63a's lines from the Mac and Omarchy and `cargo verify` on Windows, all at `main`'s head, or at a commit C where `git diff --name-only C <head>` names only `TASKS.md` and files under `tasks/` (restated 2026-12-09 after review round 1: a table cannot hold its own head's run); CI at the head itself; and `gh run list --workflow ci.yml --commit <that head>` showing success. Depends: all above.
  - Unresolved after review round 3 on the working tree over 80f1f658: the restated host clause admits any change under `tasks/`, but verify reads `tasks/ch*.md` (`scripts/stories.py:171`), `tasks/stability.md` and `tasks/signoffs/` (`scripts/stability.py:10-11`), and those checks can fail. The three files changed since `323f5f7c` are outside them, so this round's host runs hold. The table's justification now names the three files; that correction came after round 3 and is unreviewed. The done line still needs the clause narrowed to files no verify check reads.

## T57–T60 detail

Round of 2026-11-18: open PR #19, open issue #18, and the owner's showcase request. Each item ends with a review by Pi on `magpie/remote-magpie/kimi/k3.1-pro` (thinking `high`), five rounds at most; the advisor is `magpie` on `remote-magpie/claude/claude-fable-5-2[1m]` (effort `medium`). Order is the advisor's (a): the PR first, since every later item adds a CHANGELOG line; the catalog early, since its deploy runs on a 30-minute schedule.

Assumptions, unconfirmed:

- The plan review of 2026-12-07 (reviewer, 14 lines) is taken whole: tests run with `--features test-support`; #28 is reviewed in three passes and #25 built in three, each on one branch; #21 is listed before anything is ported; #24 names who fixes a gpui cause.
- T49 and T56 stay open: this round's goal does not name them.
- "The showcase" is the catalog `ELY-Open-Source/Ely-GPUI-Showcases` that the site builds from; Colab Playground's own repo is read only.
- No branch: PR #19 takes a merge of `main` on its own branch (`maintainerCanModify`), runs CI, and merges through `gh pr merge --merge`; the catalog change goes to the catalog's unprotected `main`, whose CI validates every push.
- Each test host gets a clean clone at the commit under test: Windows `~/Documents/Github/Ely-GPUI-Components`, macOS `~/Documents/GitHub/Ely-GPUI-Components-verify`; the Mac's `~/Documents/GitHub/Ely-GPUI-Components` holds another remote's commits and stays untouched. The Mac's Rust 1.98 lacked `wasm32-unknown-unknown`, which check.sh needs; it was added.
- The three hosts run check.sh before PR #19 merges and at T60; each other item runs its crate's tests and check.sh on Linux.
- An item whose own work is done and which waits only on GitHub (CI, a deploy) stays open while the next item starts; it is ticked once GitHub answers. T58a and T59a started while PR #19's pixels jobs ran.

- [x] T57a PR #19 read whole against AGENTS.md; `main` merged into its branch, CHANGELOG resolved, `api/` snapshot held; check.sh on the three hosts; CI green; merged, the PR shows merged
- [x] T58a Catalog: `apps/colab-playground/` with manifest, README and the repo's MIT PNG previews, credited; `pnpm test` and `pnpm validate`; pushed to `main`, its CI green; the author told
- [x] T59a `motion::PageTransition`: one page under a key; on a new key the leaving page draws under the arriving one, behind a layer that takes the pointer, by `Entrance`, timed by `motion::duration`; a key back mid-switch reverses; a gallery story, `stories.json`, CHANGELOG, `api/`; lib tests
- [x] T59b Shared elements: a child under one key on both pages glides from its old bounds toward its latest new ones; the gallery story shows one; CHANGELOG, `api/`; lib tests
- [x] T59c Sidebar: the gallery's rail fades its labels in a `motion::Transition` over the width's 200 ms, unwrapped, the icon fixed; `Sidebar`'s rustdoc says so. Clipping alone left 12 px of label in the 56 px rail. `NavItem`'s folded form stays icon and tooltip
- [x] T59d Issue #18: `tasks/ch11-20.md` lines; a reply naming what ships and what does not (no scale, no back or forward direction); closed
- [x] T58b Site: the Showcase workflow deploys the new pin; `/showcase/colab-playground/` answers on elygpui.com
- [ ] T60a `cargo verify` on the three hosts at the last commit; `tasks/acceptance.md` gains this round's table

## T61 detail

Round of 2026-12-07, at the owner's word. ELYTerminal, ElyOffice and this repository each patched its own copy of `gpui-pre`; `https://github.com/ELY-Open-Source/ely-gpui-pre` now holds one: a folder per crate, a branch per upstream version, its first commit as crates.io publishes them, one commit per change after. The item runs by `AGENTS.md` and ends with a review by `REVIEW.md`.

It began against the `0.3.15` branch and stopped the same day: GPUI Kit 0.13.0 pins `gpui-pre =0.3.16`, so the gate's Kit step fails beside `=0.3.15`, as it is meant to, and the owner chose 0.3.16 for the three projects over holding the Kit check to 0.12.0. It now stands on PR #29 (`gpui-0.3.16`, ADR 0066), which moves the pins and replays `vendor/`'s two fixes, and on the gate's move to `cargo verify`.

The branch was rewritten twice while it was reviewed in ELYTerminal and settled at 95b1ddd314480b73d5e002a3918aef30c941d9cd, to move only forward from there; it gained a fifth crate, `gpui-pre-d3d11`, where upstream 0.3.16 moved the Windows renderer and ElyOffice's Basic Render Driver patch with it, and the owner chose five entries over four, as the two applications patch. The lead's check, made at e1251682 and holding at 95b1ddd, where `gpui-pre/src/window.rs` and `gpui-pre-windows/src/events.rs` are the same files: its first commit holds `gpui-pre` and `gpui-pre-windows` as `vendor/` took them (51e84fab); the layer hit order is there line for line; the Windows pointer exit is merged with ELYTerminal's still-move filter (`move_moved_nothing`), which lets a move pass by only when `vendor/`'s test did and the device pixel is also the last one, so every move `vendor/` passed still passes, a re-entry at the pixel it left among them, and `MouseExited` carries the last client position.

- [x] T61a `Cargo.toml` patches `gpui-pre`, `gpui-pre-windows`, `gpui-pre-macos`, `gpui-pre-linux` and `gpui-pre-d3d11` to one full rev of the `0.3.16` branch; the `=0.3.16` pins stay; `vendor/gpui-pre` and `vendor/gpui-pre-windows` go, `vendor/pulldown-cmark` stays; `AGENTS.md`, `deny.toml` (that one git source), an ADR, CHANGELOG, README, docs, scripts and CI follow, in the same commit. Done when:
  - `grep -c 'ely-gpui-pre.git' Cargo.toml` prints 5, and the five revs are one, 95b1ddd314480b73d5e002a3918aef30c941d9cd;
  - `ls vendor` names no `gpui-pre*`;
  - `git diff lead/gate -- Cargo.lock` shows the five packages' source changed and no package's version;
  - `git grep -n 'vendor/gpui-pre'` finds nothing outside `tasks/`, `TASKS.md`, `docs/adr/` and `CHANGELOG.md`'s released entries;
  - `cargo verify` passes on Windows; on `main`, CI is green on Linux, Windows and macOS.

Landed on `main` at 21f58596, the rev 95b1ddd314480b73d5e002a3918aef30c941d9cd. CI run 47929293960: 14 of 15 jobs green, the gate, `pixels` and `msrv` on Linux, Windows and macOS among them; `bench` red, twice: `terminal_scrollback_10k_lines` 1.10 ms against the base's 0.88 ms, +24%, budget 16 ms. It showed on GitHub's Linux runner alone: Omarchy, the three binaries pinned to one core for five rounds, gave 0.86 to 0.96 ms before the switch and 0.81 to 0.94 ms after, Windows no rise either, and none of the ten commits `ely-gpui-pre` lays on gpui itself adds work to a frame. The cause is not found. The owner accepted the result on 2026-12-07 as that runner's measurement; the check stands unchanged, and the next push measures against 21f58596.

## T00 detail

- [x] git, `.gitignore`, `LICENSE-MIT`, `LICENSE-APACHE`
- [x] `Cargo.toml`: gpui 0.2.2 with `runtime_shaders`, lints
- [x] Theme: light and dark palettes, high contrast, tokens, `ActiveTheme`, animated switch
- [x] Motion: durations, easings, spring
- [x] Assets: Lucide icons, Inter, JetBrains Mono, `AssetSource`
- [x] Icon, Button, IconButton
- [x] Gallery shell: chapter nav, theme toggle, self-capture
- [x] `AGENTS.md`, `README.md`

## Review log

Every round's verdict lives in `tasks/reviews.md`.
