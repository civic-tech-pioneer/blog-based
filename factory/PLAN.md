# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S217: upkeep, S215's follow-ups (#9, #10)

Sketched 2026-11-30 by Deputy Scissors. Builder claude, reviewer claude (no `codex_env`). Exempt from size (upkeep); the main line waits on BB-PUBLISH (below). Gate scan: unchanged.

Issues, guard first: #9 (a test pins the `!dirty()` guard: typing more after an agent's newer version keeps the edits), #10 (`tests/ui/run.sh` takes a relative folder from the repo root; the Compare comment says what the code does; after undo switches to the newest version, a short note says which version she sees).

Outcomes: each issue's check holds on the real preview and in CI; dropping `!dirty()` fails the page tests (shown once in the PR); the PR body lists `Fixes #9` and `Fixes #10`; CI green.

Touches: `ui/app.js`, `tests/ui/`. Constraints: no new page state beyond the note. Protects: #9 *guard*, #10 *polish*.

## Done

In `factory/DONE.md`.

## Deputy decisions

## Human answers

## Waiting on the human

- **Ahead (needed by the publish slice, ~after S213): BB-PUBLISH, where do published posts live?**
  (a) in the mod's own published channel, as data next to the mod; (b) a static site per writer, read
  with a network grant for that host. Recommend (a): watane's publish already does it, no new grant,
  one less service per writer.
- **Ahead (needed by the derived-work slice, ~after the publish slice): BB-SOURCES, how does derived
  code record its sources?** (a) one file in the code's repository listing posts and versions; (b) a
  line at the top of each source file. Recommend (a): one place to compare against new versions, works
  for any language; (b) can come later as finer provenance.

## Friction

## Suite time
