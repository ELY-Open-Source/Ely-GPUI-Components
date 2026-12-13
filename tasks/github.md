# GitHub round, 2026-10-03

- [x] G1 PR #1: build on Windows with `escape_args`; review, verify, merge, answer CodeRabbit
- [x] G2 Issue #2: tree guides line up under the chevron and run unbroken across rows
- [x] G3 Issue #3: Checkbox, Switch, Radio, Slider and Select name their role, label and state
- [x] G4 Push, comment on #2 and #3, close #2
- [x] G5 PR #4: `Icon::from_path` draws an app's SVG; a path the asset source lacks fails at render

# GitHub round, 2026-10-05

- [x] G6 Issue #7: an IME composition restarts the caret's blink, as every edit does; its ranges are logged; tested
- [x] G7 Issue #6: `shell::ColumnShell`, a sidebar that runs to the window's top with the traffic lights, beside one or two panes that bring their own headers; tested
- [x] G8 Issue #6: a Layout story, `stories.json`, AGENTS.md and the PRD line; the story runs live on the site
- [x] G9 Push, deploy, reply on #6 and #7, close #6

# GitHub round, 2026-10-08

- [x] G10 CI: `cargo fmt` on the files the last commits left unformatted; then the narrow-layout commits: fmt, and `Theme::hairline` for their raw px
- [x] G11 Issue #7: a caret is a whole number of device pixels wide at a device pixel, so it never shows thin then thick; tested
- [x] G12 Issue #7: an IME asks for its candidate box past the laid-out text; the box clamps to the last layout, as `bounds_for` does; tested
- [x] G13 Issue #12: a floating option list occludes, so the wheel scrolls the list and not the page under it; tested
- [x] G14 Issue #7: BlockEditor scrolls in its own `ScrollArea` with its scrollbar and keeps the caret in view as blocks are added; tested
- [x] G15 Issue #7: BlockEditor turns into Markdown and back; tested. Six reviews: the fifth finding (a slash ended an unquoted HTML value) fixed and tested; the sixth, at the owner's word, passed
- [x] G16 Issue #7: a selection across blocks: drag or Shift-press selects, copy, cut, delete and typing act on it, undo restores; tested
- [x] G17 Push, reply on #7 and #12

# GitHub round, 2026-11-14

A PR lands by merging its head into `main`, so GitHub marks it merged; fixes follow as commits.

- [x] G18 Pin: `scripts/check.sh` fails to resolve GPUI Kit 0.9.1, which pins `gpui-pre =0.3.12` (zed@d2a4fb6); Ely's three gpui pins follow, with an ADR, the docs that name the pin and a CHANGELOG line; two two-line comments on `main` become one line, so the gate passes again
- [x] G19 Issue #7: the date, range, time, date-time, week and period pickers' popups occlude, so a click on the calendar reaches nothing below; the issue's test lands
- [x] G20 Issue #15: gpui-pre 0.3.12 has no disabled setter but hands an element its own AccessKit node through `a11y_synthetic_children`; every disabled control sets the flag there, so UIA reports `IsEnabled=false`; the Windows audit checks a disabled `Button`
- [x] G21 PR #5: Enter and Space tests for `Button` and `IconButton` merged over 111 commits of `main`, the import conflict resolved
- [x] G22 PR #6: `as_chunks` already on `main`, its first commit is PR #5's; `NetworkGraph::on_node_click` lands with the drag log kept, API snapshot and CHANGELOG line
- [x] G23 PR #17: MenuBar shows a checked action's mark and honours its disabled flag, tested; its sync-then-deferred double dispatch replaced by one dispatch at the root cause; zh-TW gets a gallery catalog and the i18n docs; `EditorTabs::on_empty` and the 32px title bar land with API snapshot and CHANGELOG lines
- [x] G24 Push; a short reply with thanks on #7, #15, #5, #6 and #17; close #7 and #15
- [x] G25 CI: `deny` fails on RUSTSEC-2026-0486, unsound xattr functions in rustix 1.1.5; `Cargo.lock` takes rustix 1.1.6, the fixed release
- [x] G26 Pin: `scripts/check.sh` fails to resolve GPUI Kit 0.11.0, which pins `gpui-pre =0.3.14` (zed@f126950); Ely's three gpui pins follow, `vendor/gpui-pre-macos` is 0.3.14 with the frame link changes replayed, `Path` loses its parameter and the identity `IntoElement` impls go, with ADR 0064, the docs that name the pin and the CHANGELOG line

# Scans, every 12 hours (T62)

One line a run: open issues and PRs seen, what is new, crates.io's newest `gpui-pre`, the branch head against `Cargo.toml`'s rev, the last CI runs on `main`.

- 2026-12-08T05:00Z · issues #22 #24 #25 and PRs #23 #26 #27 #28 open, none new, no new reply since the round of 2026-12-07 (T64 to T70 hold them); #21 closed by T68 · crates.io `gpui-pre` 0.3.16, the pin's version · `0.3.16` head `95b1ddd3`, the five revs' · CI on `main`: `c406cdef` green, `aef8cfad` and `dec98c32` red in `bench` alone, on commits that change only `TASKS.md`; T73a opened
- 2026-12-08T17:00Z · issues #24 #25 and PRs #27 #28 open, none new, no new reply; #30 is T73a's own draft · since the last scan: #26 merged (T65), #23 merged and #22 closed (T64), the rev check merged (T71) · crates.io `gpui-pre` 0.3.16, the pin's version · `0.3.16` head `95b1ddd3`, the five revs' · CI on `main`: `06a3491b` and `a9244916` red in `bench` alone (T73a, with dev-2), their macOS jobs cancelled by the next push; `7bb9d71d` queued. The lead holds task-list pushes until a run on a head with the three merges ends
- 2026-12-09T07:50Z · issues #24 #25 and PRs #28 #31 open, none new; no reply from an author since the last scan · #24: fix at ely-gpui-pre 0a828137 (T69a to T69c, d13871b2), the author asked for Windows 10 data, open · crates.io `gpui-pre` 0.3.16, the pin's version · `0.3.16` head `0a828137`, the five revs here; ELYTerminal pins `744f50fa` (told in ELYTerminal#152), ElyOffice `95b1ddd3` (told in ElyOffice#215) · CI on `main`: `4a60d86f` red in `pixels (macos-latest)` alone, the ten `primitives-light` shots again (T75a, 信息不足, logging at 2873c71f); `d13871b2` and `2873c71f` running
- 2026-12-09T17:31Z · issue #24 and PR #31 open, none new; no reply on either since the last scan · since the last scan: #25 closed (T70), #28 merged (T67), #32 #33 #34 merged (T80 to T82) · crates.io `gpui-pre` 0.3.16, the pin's version · `0.3.16` head `0a828137`, the five revs here; ELYTerminal moved to `0a828137` at 2cf76316 and closed ELYTerminal#152; ElyOffice `0a828137`: all three share it · CI on `main`: `a447c75e` run 48351864557 green but `pixels (macos-latest)` and `msrv (macos-latest)`, cancelled for GitHub's macOS capacity, rerun queued; `323f5f7c` run 48340607349: `gate (macos-latest)` and `pixels (macos-latest)` cancelled the same way, `msrv (macos-latest)` passed; T75a no recurrence in 18 macOS `pixels` runs since its logging
- 2026-12-10T05:00Z · issue #24 and PR #31 open, none new; no reply on either since the last scan · since the last scan: T72a marked [!], T78 and T83 and T67d decided by the owner (2537efd4) · crates.io `gpui-pre` 0.3.16, the pin's version · `0.3.16` head `0a828137`, the five revs here, ELYTerminal's and ElyOffice's · CI on `main`: `685bcba8` run 48452959014 green, every job; T75a no recurrence in the 5 macOS `pixels` runs since the last scan
- 2026-12-10T17:00Z · issue #24 and PR #31 open, no reply on either since the last scan · new: PRs #35 #36 #37 (icefery), merged in number order (T84 to T86); T86 failed review round 1 (a wrapped wide glyph's leading spacer ran a link one column on), fixed in a7469760, round 2 PASS; replies on all three · crates.io `gpui-pre` 0.3.16, the pin's version · `0.3.16` head `0a828137`, the five revs here, ELYTerminal's and ElyOffice's · CI on `main`: `cc77c2e4` green; `8a62e189` run 48608905961 green on attempt 4, every job, after `pixels (macos-latest)` and `msrv (macos-latest)` were cancelled for GitHub's macOS capacity; T75a no recurrence
- 2026-12-11T05:00Z · issue #24 and PR #31 open, no reply on either since the last scan · new: issue #38 (owner, from ElyOffice#218), typewriter mode centres while the left button is held: T87, three review rounds, marked [!] (a press after typing in another block still centres; a text over 128 KiB opens the pressed block without the hold); T87a found (22 px offset after a multi-block drag field closes, older than T87); status comment on #38, left open · crates.io `gpui-pre` 0.3.16, the pin's version · `0.3.16` head `0a828137`, the five revs here, ELYTerminal's and ElyOffice's · CI on `main`: `504e21d4` run 48644843028 green after `msrv (macos-latest)` was cancelled for GitHub's macOS capacity and rerun; `a048a9e0` run 48725235623 green, every job
- 2026-12-11T17:00Z · issue #24 and PR #31 open, no reply on either since the last scan; #38 no reply since its status comment (T87 [!]) · new: issue #39 (owner, from ElyOffice#219), T88: a Visual press and a `TextInput` point land on the nearer edge of the shaped cluster under them, never inside a grapheme; review round 3 PASS after advisor (b); cause measured on the Mac (gpui's `closest_index_for_x` answers the end past the last glyph's start), T88a for the owner; replied and closed · new: PR #40 (icefery), merged (T89), replied · crates.io `gpui-pre` 0.3.16, the pin's version · `0.3.16` head `0a828137`, the five revs here, ELYTerminal's and ElyOffice's · CI on `main`: `0d9ec566` run 48851005998 red: `deny` (`owned_ttf_parser` 0.25.1 yanked) and `pixels` on three OSes (PR #40's third gallery editor); T90 moved the lock, `fa6d58d6` run 48868515535 green, every job
- 2026-12-12T05:00Z · issues #24 and #38 and PR #31 open, no reply on any since the last scan · since the last scan: ely-gpui-pre's `0.3.16` head moved to `574a5d65` (Wayland `wl_seat`, ely-gpui-pre #1, ElyOffice #220), the five revs here moved (T91, review round 2 PASS), ElyOffice moved; ELYTerminal still `0a828137`, told in ELYTerminal#157 (T92) · crates.io `gpui-pre` 0.3.16, the pin's version · CI on `main`: `28785888` run 48880441685 green on attempt 2 after `pixels (macos-latest)` and `msrv (macos-latest)` were cancelled for GitHub's macOS capacity; `526c41e9` run 48921818754 and `ebd983dd` run 48928512233 green, every job
- 2026-12-12T17:00Z · issues #24 and #38 and PR #31 open, none new; no reply on any since the last scan · since the last scan: ELYTerminal moved to `574a5d65` at `5dd6405` and closed ELYTerminal#157 (T92) · crates.io `gpui-pre` 0.3.16, the pin's version · `0.3.16` head `574a5d65`, the five revs here, ELYTerminal's and ElyOffice's · CI on `main`: `906b3861` run 48939690785 green, every job
- 2026-12-13T05:00Z · issues #24 and #38 and PR #31 open, none new; no reply on any since the last scan · `ely-gpui-pre` `0.3.16` head `574a5d65`, pinned here, in ELYTerminal and in ElyOffice · CI green on `0c63e31b`
- 2026-12-13T17:00Z · issues #24 and #38 and PR #31 open, no reply on any since the last scan · new: PRs #41, #42, #43 (icefery), merged (T93–T95), replied · new: issue #44 (owner, for ElyOffice R27.65), T96: T96a converted all of `ely-core` (324 calls) to typed log macros under a clippy ban, three review rounds; T96c–f (the other crates) remain, #44 left open · CI run 49149284358 on `2583f72b` red in the three gate jobs (the shipped-copy test read `crate::error!` lines as English): T97, three review rounds, marked [!], unreviewed fix `c76a876c` · `ely-gpui-pre` `0.3.16` head `574a5d65`, pinned here · CI on `main`: `c76a876c` run 49163375163 green, every job
