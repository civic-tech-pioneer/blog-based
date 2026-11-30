# Done

Merged slices, oldest first: a digest line, then the sketch as it was.

- **S213** (PR #3, merged 2026-11-30): Alice writes a post on the page and keeps its versions, reads any old one and the line diff between two; her agent does the same over MCP; posts survive a restart. Builder claude, reviewer claude (no codex_env); 2 review rounds (r1 2/7, r2 0/5); polish as #4, #5, #6. Spec chain adopted from the post (spec/); VISION lines beyond the post await the human (PR #3 body, "For the human").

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


### S215: upkeep, the post editor's polish from S213 (#4, #5, #6)

Sketched 2026-11-30 by Deputy Paper: the upkeep lane, while the main line (publish, sources) waits on BB-PUBLISH and BB-SOURCES. Polish; small by the upkeep exemption. Builder claude, reviewer claude (no codex_env). spec-check not run: no spec changes.

Outcomes (each issue's check, user-sim on the real preview): (1) #4: after an agent saves v2 and Alice undoes her edits back to v1's text, the page shows v2 (or says plainly she is behind it); the note never claims kept edits that are gone; (2) #5: after any new version (agent's or her own Save) Compare's "to" defaults to the newest; (3) #6: `tests/ui/regress_S213_stale_edits_locked.js` runs in the gate or CI, with Playwright found without an absolute path. The PR says `Fixes #4`, `Fixes #5`, `Fixes #6`.

Touches: `ui/`, `tests/ui/`, the gate script or CI workflow. Constraints: no new page state beyond what the fixes need.

  Merged 2026-11-30 17:20 UTC by Deputy Scissors (PR #8, rebase da95c193; builder claude, reviewer claude (no codex_env); r1 0/4 approve; ~50 min in flight). Digest: undoing back to the old text brings the editor to the agent's newest version, Compare's "to" follows each new version, and the page tests run in CI (#4, #5, #6 closed). User-sim ACCEPTED; adversary not run (no boundaries). R1.1 accepted (input racing one local reload after undo). Polish: #9 (guard), #10.

### S217: upkeep, S215's follow-ups (#9, #10)

Sketched 2026-11-30 by Deputy Scissors. Builder claude, reviewer claude (no `codex_env`). Exempt from size (upkeep); the main line waits on BB-PUBLISH (below). Gate scan: unchanged.

Issues, guard first: #9 (a test pins the `!dirty()` guard: typing more after an agent's newer version keeps the edits), #10 (`tests/ui/run.sh` takes a relative folder from the repo root; the Compare comment says what the code does; after undo switches to the newest version, a short note says which version she sees).

Outcomes: each issue's check holds on the real preview and in CI; dropping `!dirty()` fails the page tests (shown once in the PR); the PR body lists `Fixes #9` and `Fixes #10`; CI green.

Touches: `ui/app.js`, `tests/ui/`. Constraints: no new page state beyond the note. Protects: #9 *guard*, #10 *polish*.

  Merged 2026-11-30 ~18:30 UTC by Deputy Scissors (PR #12, rebase 6658b1d6; builder claude, reviewer claude; r1 0/3 approve; ~1 h in flight). Digest: typing more after an agent's newer version keeps her edits (pinned by a test), the page tests run from the repo root, and after undo a note says which version she sees (#9, #10 closed). User-sim ACCEPTED; adversary not run (no boundaries). R1.1 accepted. Polish #14.

### S219: publish backends, the design (main line, design slice)

Sketched 2026-11-30 by Deputy Scissors on BB-PUBLISH (Human answers). Builder claude, reviewer claude (no `codex_env`). A design slice: the published-post format and the backends' authority are costly to undo, so they are settled and merged before code depends on them; the build slice (S220) follows on it. Beside S217: no shared file (this slice edits only `spec/`).

Story: Alice chooses where her posts are published: her own watane channel, or GitHub Pages. Bob follows her the same way either way.

Outcomes (a review of the spec diff, checked against watane's specs):
1. FUNCTIONAL closes O-1 with the human's answer: a publish backend per writer, chosen in the mod, at least the own channel and GitHub Pages; a follower reads either.
2. TECHNICAL defines the abstraction: what a backend must do (publish a post version, list a writer's posts and versions, read one), the published format both share, and how a follower finds which backend a writer uses.
3. TECHNICAL defines each backend's authority within watane's rules: the own channel through the channel watane publishes (no new grant); GitHub Pages read with an `http(<host>)` grant for that host only, and written without any token in the mod (watane W30: watane holds no GitHub token; the writer's own `git`/`gh`, or her coding agent, pushes). Each grant is named, and what is not protected is written down.
4. The build slice's outcomes are listed, ready to sketch as S220.

Touches: `spec/FUNCTIONAL.md`, `spec/TECHNICAL.md` (with the spec-change skill). Interfaces: the published post format (public, costly to undo); watane's `http` grant and channel publishing as watane's specs write them; a needed watane change goes back as `BLOCKED`. Constraints: no code; no new watane grant. Protects: *core*.

  Merged 2026-11-30 ~20:50 UTC by Deputy Paper (PR #15, rebase; design slice; builder claude, reviewer claude; r1 5/11, r2 1/11, r3 2/9 stalled, CUT by Deputy Rock at r3, r4 check 0/6 approve; ~4 h in flight). Digest: the spec now says how a writer publishes posts through a configurable backend (her watane channel or GitHub Pages) and how a site archive is packed, checked and served. R3.1/R3.2 accepted (TECHNICAL 6). r4 user-sim REJECTED 3 on provisional 5.11/5.8 shell steps that fail closed: accepted by the deputy as part of the cut, carried with P4.1-P4.6 to the build slice in #17.
