# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S215: upkeep, the post editor's polish from S213 (#4, #5, #6)

Sketched 2026-11-30 by Deputy Paper: the upkeep lane, while the main line (publish, sources) waits on BB-PUBLISH and BB-SOURCES. Polish; small by the upkeep exemption. Builder claude, reviewer claude (no codex_env). spec-check not run: no spec changes.

Outcomes (each issue's check, user-sim on the real preview): (1) #4: after an agent saves v2 and Alice undoes her edits back to v1's text, the page shows v2 (or says plainly she is behind it); the note never claims kept edits that are gone; (2) #5: after any new version (agent's or her own Save) Compare's "to" defaults to the newest; (3) #6: `tests/ui/regress_S213_stale_edits_locked.js` runs in the gate or CI, with Playwright found without an absolute path. The PR says `Fixes #4`, `Fixes #5`, `Fixes #6`.

Touches: `ui/`, `tests/ui/`, the gate script or CI workflow. Constraints: no new page state beyond what the fixes need.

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
