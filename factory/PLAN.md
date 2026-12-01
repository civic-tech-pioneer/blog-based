# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

### S231: upkeep, the hostile index's error text and S224's page polish (#32, #33, #34)

Sketched 2026-12-01 04:35 UTC by Deputy Paper. Builder claude by rule 3 (last two: watane S229 codex, S230 codex), reviewer claude (no codex_env). Exempt from size: upkeep lane. Nothing else in flight here. spec-check not run: the spec edits are the two lines the issues name (TECHNICAL 6 Not protected A1.1 removed when #32 is fixed; 5.11 wording from P2.3).

Issues, guards first: #32 (a writer's kept error quotes a hostile index's raw text: U+202E, newlines, a fake address line), #34 (S224 r2 polish P2.1 to P2.4), #33 (S224 page polish: Check note, default name, debug text).

Outcomes:
1. A hostile index whose post id or fields carry direction characters, newlines or a fake address line leaves its writer an error that shows none of them (the review's red test `adv_S224_error_carries_direction_chars_and_a_spoofed_address` passes); TECHNICAL 6 no longer lists A1.1.
2. Removing `capped` at any call site in `logic/src/follow.rs` fails a test; step 2's `${DIR:?}` is pinned; 5.11 says what CI runs, as P2.3 words it.
3. On the real page: when every read fails the Check note says it could not check; it stays until the last read ends; a writer with no name yet shows no "calls themselves <address>"; a failed read shows words, not Rust debug text.
4. The PR body lists `Fixes #32`, `Fixes #33`, `Fixes #34`; CI green (gate, linux, macos, page).

Touches: `logic/src/` (format, follow), `ui/`, the publish steps' script and `tests/delivery/`, `spec/TECHNICAL.md` 5.11 and 6. Protects: *guard* (#32, display of a hostile index's text), *polish* (#33, #34). Boundary: TECHNICAL 6 (B2 display): the adversary runs on outcome 1.


## Sketched

## Done

In `factory/DONE.md`.

## Deputy decisions

## Human answers

- 2026-11-30 (relayed by the sync session, ~17:50 UTC): **BB-PUBLISH: a configurable backend.** In the human's words: "I would say a configurable back-end, including GitHub pages or our own channel, but we need an abstraction to cover either." So neither option alone: published posts go through a publish-backend abstraction with at least two backends, the mod's own watane channel and GitHub Pages, chosen per writer by configuration. FUNCTIONAL O-1 is closed by S219's spec-change. BB-SOURCES and the VISION lines of PR #3 are still open.

## Waiting on the human

- **Now needed (since 2026-11-30 23:10, S222 merged): blog-based's first published release.** The channel half (post packs) depends on a published blog-based release (`watane-dev publish`), which you approve in the watane app. The deputy sends the exact command.
- **Ahead (needed by the derived-work slice, ~after the publish slice): BB-SOURCES, how does derived
  code record its sources?** (a) one file in the code's repository listing posts and versions; (b) a
  line at the top of each source file. Recommend (a): one place to compare against new versions, works
  for any language; (b) can come later as finer provenance.

## Friction

## Suite time
