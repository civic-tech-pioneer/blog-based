# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S264: the page in Drift, the house style

Un-parked by the human, 2026-12-01 (relayed by the session that started this one): "Apologies. The
block-based restyle is ok. I just don't want to deal with other functional issues right now." A
restyle only: no other functional change to blog-based; a finding outside the look goes to an
`upkeep` issue, not into this slice. (Parked earlier the same evening: "Blog is a low priority
thing.")

Sketched 2026-12-01 by the deputy, on the human's 2026-12-01 decision (spec LOG; FUNCTIONAL 2.7
F-LOOK-1 to F-LOOK-4, TECHNICAL 5.4 and 7). Builder claude, reviewer claude (no `codex_env`). Small
by reason: the human asked for the house style across the app and every mod at once; sibling slices
run in agentic-harness (S261), attitudes (S262) and watane-factory (S263). Starts after
civic-tech-pioneer/watane#322 merges: Drift's source is its `dev/template/ui/drift.css` and
`dev/template/ui/fonts/` on watane `main`.

Story: Alice opens blog-based in light and in dark and sees the same Drift look as watane and its
other mods, and every view still works by keyboard and screen reader.

Outcomes:
1. `ui/drift.css` and `ui/fonts/` are byte-for-byte watane-dev's template copies; `ui/index.html`
   links `drift.css` before `style.css`; `style.css` holds only what blog-based adds (layout, the
   difference's lines) from Drift's tokens; no `@font-face`, `@import` or `url()` reaches another
   origin.
2. Every view (posts and editor, compare, publish, following) in both themes: text 4.5:1, control
   edges and focus rings 3:1; every control at least 32 px high with a visible focus ring; added and
   removed lines are marked by a sign or word, not colour alone (F-LOOK-2).
3. With reduced motion nothing moves on its own; with reduced transparency every surface is solid
   (F-LOOK-3). Each view has at most one primary action; no view takes watane's consent look (solid
   surface, ink double ring, mono consent mark) (F-LOOK-4).
4. The PR shows a light and a dark screenshot of each view, taken in the cloud on the real page
   (`watane-dev serve`); CI green (gate, linux, macos, page).

Touches: `ui/` (index.html, style.css, new drift.css and fonts/; app.js only where a marker or a
primary class needs it). No logic, WIT or format change. `deputy compares` against the design page
https://claude.ai/artifact/KfVzrKiC8cWELAt39CW1zD before merge.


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
