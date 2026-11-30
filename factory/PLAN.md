# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S219: publish backends, the design (main line, design slice)

Sketched 2026-11-30 by Deputy Scissors on BB-PUBLISH (Human answers). Builder claude, reviewer claude (no `codex_env`). A design slice: the published-post format and the backends' authority are costly to undo, so they are settled and merged before code depends on them; the build slice (S220) follows on it. Beside S217: no shared file (this slice edits only `spec/`).

Story: Alice chooses where her posts are published: her own watane channel, or GitHub Pages. Bob follows her the same way either way.

Outcomes (a review of the spec diff, checked against watane's specs):
1. FUNCTIONAL closes O-1 with the human's answer: a publish backend per writer, chosen in the mod, at least the own channel and GitHub Pages; a follower reads either.
2. TECHNICAL defines the abstraction: what a backend must do (publish a post version, list a writer's posts and versions, read one), the published format both share, and how a follower finds which backend a writer uses.
3. TECHNICAL defines each backend's authority within watane's rules: the own channel through the channel watane publishes (no new grant); GitHub Pages read with an `http(<host>)` grant for that host only, and written without any token in the mod (watane W30: watane holds no GitHub token; the writer's own `git`/`gh`, or her coding agent, pushes). Each grant is named, and what is not protected is written down.
4. The build slice's outcomes are listed, ready to sketch as S220.

Touches: `spec/FUNCTIONAL.md`, `spec/TECHNICAL.md` (with the spec-change skill). Interfaces: the published post format (public, costly to undo); watane's `http` grant and channel publishing as watane's specs write them; a needed watane change goes back as `BLOCKED`. Constraints: no code; no new watane grant. Protects: *core*.

## Done

In `factory/DONE.md`.

## Deputy decisions

## Human answers

- 2026-11-30 (relayed by the sync session, ~17:50 UTC): **BB-PUBLISH: a configurable backend.** In the human's words: "I would say a configurable back-end, including GitHub pages or our own channel, but we need an abstraction to cover either." So neither option alone: published posts go through a publish-backend abstraction with at least two backends, the mod's own watane channel and GitHub Pages, chosen per writer by configuration. FUNCTIONAL O-1 is closed by S219's spec-change. BB-SOURCES and the VISION lines of PR #3 are still open.

## Waiting on the human

- **Ahead (needed by the derived-work slice, ~after the publish slice): BB-SOURCES, how does derived
  code record its sources?** (a) one file in the code's repository listing posts and versions; (b) a
  line at the top of each source file. Recommend (a): one place to compare against new versions, works
  for any language; (b) can come later as finer provenance.

## Friction

## Suite time
