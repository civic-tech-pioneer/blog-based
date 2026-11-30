# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S213: Alice writes a post and keeps its versions (main line, first slice)

spec-check: none yet (the post is the only spec document; this slice writes the three).

**Story.** Alice opens the mod's page, writes a post in plain markdown, saves it, edits it and saves
again; both versions stay, and she can read any old one and the difference between two. Her coding
agent does the same through the mod's tools (MCP): lists posts, reads one at a version, writes a new
version. Source: `posts/blog-based-development.md`, sections "Posts are plain markdown", "Posts are
living specifications", "What this mod does".

**Outcomes** (user-sim, on `watane-dev serve`, page and MCP):
1. A post written on the page and saved is listed with its title and version 1; after an edit and a
   second save it shows version 2, and version 1 still reads back unchanged.
2. The page shows what changed between two versions of a post, line by line.
3. An agent, through MCP, lists posts, reads a post at a given version, and saves a new version; the
   page shows it on its next `changed` without a reload.
4. Posts and versions survive a restart of the preview (stored through `watane:host/state`).

**Touches.** `spec/` (new), `factory/config.toml` (`spec` to `[spec] levels`), `wit/world.wit`,
`logic/`, `ui/`, `tests/`, `mod.toml` (summary).

**Constraints.**
- First task: `spec-adopt` (the skill, `.claude/skills/` or the factory copy) drafts `spec/VISION.md`,
  `FUNCTIONAL.md`, `TECHNICAL.md` from the post, then switches `factory/config.toml` to the `[spec]`
  table. The post stays the source of the vision: VISION quotes or follows it; anything it adds or
  changes is a proposal listed in the PR body for the human, never a silent edit. Its two `Open`
  questions stay open in the specs (see Waiting on the human); this slice depends on neither.
- Out of scope: publishing, following, derived-work sources, composition, the agent chat. The data
  model keeps a post's id and version number stable, since later slices record sources by them.
- Replace the counter template entirely (`api.add/get`, `changes.counted`, `tests/counter.json`).
- The diff is computed in the logic part (pure Rust, unit-tested), not in the page.
- Team: both Claude: `codex_env` is unset for this repository.

## Done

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
