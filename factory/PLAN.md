# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S224: upkeep, S222's follow-ups and the macOS gate hang (#16, #21 to #29, #14)

Sketched 2026-11-30 23:10 UTC by Deputy Scissors. Builder claude, reviewer claude (no `codex_env`; rule 3 would give Codex). Exempt from size (upkeep). The main line (the channel half, post packs) waits on blog-based's first published release (Waiting on the human). Gate scan: the channel half needs that release; the derived-work slice needs BB-SOURCES (both under Waiting). spec-check not run: upkeep, issue-scoped spec lines only (#28, #26).

Issues, guard first: #16 (factory gate on macOS hangs and is cancelled), #21 (the symlink adversary test must fail when step 2 never ran), then #22 to #29 and #14.

Outcomes: each issue's check holds in CI on macOS and Linux and on the real preview; the PR body lists `Fixes #n` for each, or closes one already fixed on `main` with its commit; the B4 link checks run on macOS too (#26); CI green.

Touches: `logic/src/publish.rs` (steps), `ui/app.js`, `tests/delivery/`, `tests/ui/`, `.github/workflows/`, `spec/TECHNICAL.md` (5.8, 5.11, 6 B1). Constraints: no change to the published format or WIT; step changes re-record `tests/delivery/recorded/site.json`. Protects: #16 *guard*, the rest *polish*. Boundary: TECHNICAL 6 B4 (step 2) and followed text (#29): the adversary runs.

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
