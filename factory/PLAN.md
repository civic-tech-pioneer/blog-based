# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

### S305: blog-based upkeep, S299 polish (#47 to #51)

Sketched 2026-12-03 04:35 UTC by Deputy Scissors. Upkeep lane, exempt from the size rule (polish only; no story is ready on the ledger). Builder claude (rule 3: S303 and S304 are Codex; no codex_env here), reviewer claude (config). spec-check: not rerun (no spec rule changes).
Issues: #47 (a test that fails when a Save no longer ends an open undo offer, AC4), #51 (a failed `posts.read` with unsaved edits keeps a note and the version list as they were, or the edits pinned), #50 (the editor heading and the Undo note name a post by its title, ids stay behind Technical details), #49 (reset `#check-note` before the followed-heading wrap check), #48 (move the #42 rule above the alert-line comment in `ui/style.css`).
Outcomes (user-sim, on the real programs):
1. Removing the line that ends the undo offer on Save makes a test fail (#47).
2. When opening another post fails while edits are unsaved, the person sees a note saying so, the edits stay, and the version list still shows the post they were typing in (#51).
3. The editor heading and the Undo note show the post's title, not `p9` or `v2`; ids appear only under Technical details (#50; Drift's rule).
4. #48 and #49 hold as their issues say. The PR body lists `Fixes #n` per issue closed.
Touches: `ui/`, `tests/ui/`, `factory/tasks/`. Interfaces: none.
Constraints: no edits outside blog-based; Drift's rules (`ui/drift.css` header) hold. `deputy compares`: the editor heading and Undo note against Drift (screenshots on the PR).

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
