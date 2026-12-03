# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S299: blog-based upkeep (undo instead of a question, S264 and S231 polish)

Sketched 2026-12-03 00:58 UTC by Deputy Scissors. Upkeep lane. Builder claude, reviewer claude (no codex_env). Exempt from the size rule (upkeep). spec-check: not rerun (implements FUNCTIONAL F-LOOK-4 as written; no spec text changes).
Issues: #40 (the editor asks before discarding edits; F-LOOK-4 wants undo), #42 (S264 r2 polish: #error, #check-note and #followed-heading wrapping, a pin for .writer wrapping, a screenshot of the alert line), #37 (test the start-error words, not the source text).
Outcomes (user-sim, on the real programs):
1. With unsaved edits in the editor, opening another post, choosing another version or starting a new post switches at once with no question, and the editor view offers Undo; Undo puts the unsaved text back on the post and version it was typed on (#40; core: F-LOOK-4).
2. A long unbroken error, check note or followed heading wraps inside its box at 360 px; the page does not widen; a page test pins the .writer wrap (#42).
3. The start-error words are tested per case through a pure function, and the source-text check is gone (#37).
The PR body lists `Fixes #n` per issue closed, and names any item left open.
Touches: `ui/`, `logic/src/kv.rs`, `tests/`, `factory/tasks/`. Interfaces: none created or changed.
Constraints: no edits outside blog-based; Drift's rules (`ui/drift.css` header) hold. `deputy compares`: the editor view with the Undo note and the alert line, against Drift (screenshots on the PR).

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
