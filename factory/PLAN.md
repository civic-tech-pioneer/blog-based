# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S334 blog-based upkeep: every requirement id pinned to the test that checks it; the shown version drives heading and pin
Sketched 2026-12-04 05:20 UTC by Deputy Rock. Upkeep lane, exempt from the size rule. Builder Claude (rule 3: S332 and S333 are Codex; no codex_env here), reviewer Claude (config, as S305). spec-check: not rerun (no spec rule changes).
Issues: #56 (core), #54 (polish).
1. #56: each id in spec/FUNCTIONAL.md that a test checks is named in that test (`// F-XXX-n` beside the assertion); each id with no behaviour behind it is listed in the PR body for the deputy to place. `.claude/factory/spec-trace.sh --open` shows no `claimed` id. Fixes #56.
2. #54 P1.1: a test shows the editor heading and #post-version follow the version shown, not the newest (the mutant 'v' + state.latest in renderEditor fails it). P1.3: a failed Undo has a test of its own. Fixes #54.
Touches: `tests/`, `tests/ui/`, `factory/tasks/`; `ui/` only if a test finds a defect. Interfaces: none.
Constraints: no edits outside blog-based. No `deputy compares` unless `ui/` changes.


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
