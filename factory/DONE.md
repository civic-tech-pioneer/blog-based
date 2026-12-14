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

### S222: Alice publishes to GitHub, Bob follows her (main line, build)

Sketched 2026-11-30 by Deputy Paper from S219's design (PR #15, "S220: outcomes, ready to sketch"; that list is the acceptance input, named S220 there). Builder claude, reviewer claude (no codex_env). This slice is the GitHub half: the channel half (post packs, S219 list items 4 and 5) is the next sketch, since it needs blog-based's first published release (Waiting on the human). spec-check: S219 r4 ran spec-lint and check-docs at dc8bb5b (pass); no other spec change since.

Story: Alice picks GitHub as her backend in blog-based, publishes a version, and her own tools (her agent with her git login) push the site files; Bob follows her by the address she shares, sees her posts, and is told when a version he kept changed.

Outcomes (user-sim, on the real preview):
1. WIT 0.2.0 (`publish`, `following`, `published`; TECHNICAL 3.2) with `[http] hosts = ["raw.githubusercontent.com"]`; contract tests cover every F-PUB and F-FOLLOW refusal and keep-first/`changed` (S219 list items 1, 2, 8).
2. Alice publishes: the page shows backend, address and Publish; `site` and `archive` give the files; the delivery steps of TECHNICAL 5.11/5.8 run green in CI on macOS (zsh too) and Linux (S219 list items 3, 6, 9, 10, and #17: P4.1 to P4.6).
3. Bob follows Alice's address and sees her published posts as text; a version edited with its index is shown as changed and the first text is kept (F-FOLLOW-7).
4. The journey "Alice publishes, Bob follows" holds on the real preview against a GitHub test location this repository already allows (a branch or fixture folder of civic-tech-pioneer/blog-based read through raw.githubusercontent.com): no new account, repository or token.
5. Regression tests named by S219's reviews (S219 list items 8 and 9) are in and green.

Touches: `wit/`, `mod.toml`, `logic/`, `ui/`, `tests/`, `spec/TECHNICAL.md` (section 6 and fixes), `factory/config.toml` (`boundaries`), `.github/workflows/factory-ci.yml` (the steps job).
Constraints:
- First task: name TECHNICAL 6's security boundaries (untrusted network content into state and page: the GitHub reader and index rules; followed text in the page) with the files that hold each, and set `boundaries = "spec/TECHNICAL.md section 6"`, so the adversary runs on this slice.
- Spikes first, as tasks, before code depends on them: `wasi:http` with only wit-bindgen and how to test it offline (unit tests behind `Backend`); the endpoint the delivery steps fetch `publish.archive` from (preview and installed app). Their answers go into TECHNICAL 5.
- Out: the channel backend and post packs, unfollow, writers on their own domains.
- Mac checks: the delivery steps under zsh and bsdtar run in `factory-ci.yml` on macOS.
Fixes #17.

  Merged 2026-11-30 23:05 UTC by Deputy Scissors (PR #20, rebase e888ec2e; builder claude, reviewer claude (no codex_env); r1 3/8, r2 0/6 approve; ~2 h 15 min in flight). Digest: Alice publishes her posts to GitHub with her own tools (or from the Download), checked before anything is written, and Bob follows her by address and is told when a kept version changed (#17 closed). User-sim ACCEPTED; adversary HELD at r2 (r1 BREACHED B4 by a committed symlink, fixed). A1.1 accepted (branch `.` segments, same repository; TECHNICAL 6). Polish #21 to #29.

### S224: upkeep, S222's follow-ups and the macOS gate hang (#16, #21 to #29, #14)

Sketched 2026-11-30 23:10 UTC by Deputy Scissors. Builder claude, reviewer claude (no `codex_env`; rule 3 would give Codex). Exempt from size (upkeep). The main line (the channel half, post packs) waits on blog-based's first published release (Waiting on the human). Gate scan: the channel half needs that release; the derived-work slice needs BB-SOURCES (both under Waiting). spec-check not run: upkeep, issue-scoped spec lines only (#28, #26).

Issues, guard first: #16 (factory gate on macOS hangs and is cancelled), #21 (the symlink adversary test must fail when step 2 never ran), then #22 to #29 and #14.

Outcomes: each issue's check holds in CI on macOS and Linux and on the real preview; the PR body lists `Fixes #n` for each, or closes one already fixed on `main` with its commit; the B4 link checks run on macOS too (#26); CI green.

Touches: `logic/src/publish.rs` (steps), `ui/app.js`, `tests/delivery/`, `tests/ui/`, `.github/workflows/`, `spec/TECHNICAL.md` (5.8, 5.11, 6 B1). Constraints: no change to the published format or WIT; step changes re-record `tests/delivery/recorded/site.json`. Protects: #16 *guard*, the rest *polish*. Boundary: TECHNICAL 6 B4 (step 2) and followed text (#29): the adversary runs.

  Merged 2026-12-01 ~04:30 UTC by Deputy Paper (PR #31, rebase; builder claude, reviewer claude (no codex_env); r1 3/7, r2 0/4 approve; ~5 h in flight). Digest: Alice's publish steps now refuse an uncommitted listed file, a stale Download and an unset DIR, and say what to do; a hostile index can no longer flood the page with an error (capped), and the $Id$ check catches a missing -ident. User-sim ACCEPTED; adversary HELD. A1.1 in TECHNICAL 6 Not protected (#32). Polish #33, #34.

### S231: upkeep, the hostile index's error text and S224's page polish (#32, #33, #34)

Sketched 2026-12-01 04:35 UTC by Deputy Paper. Builder claude by rule 3 (last two: watane S229 codex, S230 codex), reviewer claude (no codex_env). Exempt from size: upkeep lane. Nothing else in flight here. spec-check not run: the spec edits are the two lines the issues name (TECHNICAL 6 Not protected A1.1 removed when #32 is fixed; 5.11 wording from P2.3).

Issues, guards first: #32 (a writer's kept error quotes a hostile index's raw text: U+202E, newlines, a fake address line), #34 (S224 r2 polish P2.1 to P2.4), #33 (S224 page polish: Check note, default name, debug text).

Outcomes:
1. A hostile index whose post id or fields carry direction characters, newlines or a fake address line leaves its writer an error that shows none of them (the review's red test `adv_S224_error_carries_direction_chars_and_a_spoofed_address` passes); TECHNICAL 6 no longer lists A1.1.
2. Removing `capped` at any call site in `logic/src/follow.rs` fails a test; step 2's `${DIR:?}` is pinned; 5.11 says what CI runs, as P2.3 words it.
3. On the real page: when every read fails the Check note says it could not check; it stays until the last read ends; a writer with no name yet shows no "calls themselves <address>"; a failed read shows words, not Rust debug text.
4. The PR body lists `Fixes #32`, `Fixes #33`, `Fixes #34`; CI green (gate, linux, macos, page).

Touches: `logic/src/` (format, follow), `ui/`, the publish steps' script and `tests/delivery/`, `spec/TECHNICAL.md` 5.11 and 6. Protects: *guard* (#32, display of a hostile index's text), *polish* (#33, #34). Boundary: TECHNICAL 6 (B2 display): the adversary runs on outcome 1.

  Merged 2026-12-01 ~07:55 UTC by Deputy Rock (PR #36, rebase; builder claude, reviewer claude (no codex_env); r1 2/4, r2 1/2, r3 1/2 cut by Scissors, r4 0/1 approve; ~3.4 h in flight). Digest: a hostile or failing index shows bounded, worded errors on the follow page; fixes #32 #33 #34. Polish: #37.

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

**Done 2026-12-02 (PR #41, d34517ee):** blog-based's page is in Drift, light and dark, with drift.css and fonts copied from watane cb28f194 and a page test for contrast over each aurora colour, 32 px controls, focus rings and the +/- marks. Builder claude, reviewer claude; 2 rounds (r1 1/2, r2 0/3 approve). Page tests 16 s. About 5 h in flight (06:38 to 11:40 UTC), 3.5 h of it lost because the watcher looked for DELIVERED in a commit subject while the team wrote it in the PR body. Polish left: #42. Outside the look: #40 (discard confirm vs undo).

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
Digest: leaving a post with unsaved edits applies at once and offers Undo instead of asking; the alert line and notes wrap on a solid Drift surface down to 360 px. Builder Claude, reviewer Claude (no codex_env); r1 0/5 approve; deputy compare passed (ids in the note -> #50); merged 2026-12-03 02:12 UTC (05ca8e9c), ~1.3 h in flight. Polish #47-#51. Accepted: R1.1 a save of another post ends the offer for set-aside edits (TECHNICAL 5.4, one latest offer).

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
Digest: the editor heading and the Undo note name a post by its title (ids behind Technical details); a failed switch with unsaved edits keeps them with a note; the Save-ends-undo rule and the wrap check are pinned by tests. Builder Claude, reviewer Claude (no codex_env); r1 0/4 approve; deputy compare passed; merged 2026-12-03 05:18 UTC (PR #53, add35df0), ~0.9 h in flight. Accepted: A1.1 a writer-chosen title can read misleadingly (text only, B2 holds). Polish -> #54; factory: watane-mods#27 (cloud-setup pin).

### S334 blog-based upkeep: every requirement id pinned to the test that checks it; the shown version drives heading and pin
Sketched 2026-12-04 05:20 UTC by Deputy Rock. Upkeep lane, exempt from the size rule. Builder Claude (rule 3: S332 and S333 are Codex; no codex_env here), reviewer Claude (config, as S305). spec-check: not rerun (no spec rule changes).
Issues: #56 (core), #54 (polish).
1. #56: each id in spec/FUNCTIONAL.md that a test checks is named in that test (`// F-XXX-n` beside the assertion); each id with no behaviour behind it is listed in the PR body for the deputy to place. `.claude/factory/spec-trace.sh --open` shows no `claimed` id. Fixes #56.
2. #54 P1.1: a test shows the editor heading and #post-version follow the version shown, not the newest (the mutant 'v' + state.latest in renderEditor fails it). P1.3: a failed Undo has a test of its own. Fixes #54.
Touches: `tests/`, `tests/ui/`, `factory/tasks/`; `ui/` only if a test finds a defect. Interfaces: none.
Constraints: no edits outside blog-based. No `deputy compares` unless `ui/` changes.
Digest: every spec id a test checks is named in that test; the editor heading and #post-version follow the shown version; a failed Undo has its own test. Builder Claude, reviewer Claude (no codex_env); merged 2026-12-04 07:18 UTC (PR #59, rebase to 7d5f0dcf), ~2 h in flight. Recorded late (2026-12-05 by Rock: the move was missed at merge).

### Initiative part: async-first / M5 (ready 2026-12-11)
Ledger: https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/async-first.md (commit ce3917b). Builds on: A4, A5. Status: done 2026-12-12 (S335, #67 8ff13021); was ready 2026-12-11 (watane A4 ed5538d2, A5 09b99536 done).
Part, verbatim: "M5: the follower's reads of other writers' posts through the standard HTTP client to the hosts its grant names, the answer awaited; its caps and reading rules kept; its tests on a fake of awaited reads; no host streams, `https-stream` or `stream-sink`"
Story AF4, verbatim: "Alice follows another writer and sees which of her posts have fallen behind their sources". Demo: "blog-based's page on a real install".
Contract C-host2 (provider watane), verbatim: "`watane:host@0.2.0`, S434 section 1.3: host streams, `stream-sink`, `stream-producer` and `https-stream` removed; `wasi:http@0.3` to the exact hosts of a mod's grants and account-bound HTTPS for an account the host holds; sessions and toolsets as host resources with today's owner checks; `state.commit`; `timers` kept, `timer-sink.fired` async; collect and subscription functions stay sync. The memory limit only". Contract tests: "watane-dev's Harness fakes and contract tests for async functions (A5); A1's record for the concurrency, cancellation and grant-check facts of D-AF1 and D-AF4".
Hold (ledger Decisions): "**the hold** binds every mod part of this initiative. Until its own migration part starts, a project builds no new work on host streams, `https-stream`, host durable requests, or timers used to poll for an answer. Work in flight may finish; timers for other uses stay. Reason: under the clean break the human accepted (C1, watane#528), each such use is rewritten in that project's part; this carries watane's own hold (watane PLAN, 2026-12-08) to the mods. No consult found work in flight that it stops." M5 is this project's migration part and has started with this sketch. blog-based provides no contract of this initiative.

### S335 blog-based: following a writer through awaited reads on watane 0.2.0 (async-first M5)
Sketched 2026-12-11 by Deputy Paper, placed 2026-12-12 by Deputy Rock. Main line. Builder Codex, reviewer Claude. Initiative part: async-first / M5.
1. Alice enters a writer's GitHub address, asks for new posts, and when the answer comes back her list shows each of the writer's published posts with the title and number of its latest version; a version she already kept is not kept twice (F-FOLLOW-1, F-FOLLOW-4, F-FOLLOW-5).
2. The writer later publishes version 4 and changes the text of version 2 on the backend: Alice asks again, sees version 4, still reads version 2 as first kept, and the page says that the writer's version changed (F-FOLLOW-6, F-FOLLOW-7).
3. A backend that cannot be read (no index, a status other than 200, a text that does not match its SHA-256, an index or text above the 1 MiB cap (host bound, deputy ruling r1 F1.2)) leaves what Alice kept and says why, and a read of another host than `raw.githubusercontent.com` is refused (F-FOLLOW-8, F-FOLLOW-9, F-FOLLOW-2).
4. Alice closes the page and reopens it, or watane restarts, mid-read: the page shows a read that ended, never one that hangs, and asking again finishes it (F-FOLLOW-4, F-KEEP-1).
- Touches: `logic/` (`follow.rs`, `kv.rs`, `lib.rs`), `wit/world.wit` and `wit/deps/`, `mod.toml`, `ui/`, `tests/following.json`, `tests/journey/bob.sh`, `spec/TECHNICAL.md` 3.2, 4.1, 5.8, 5.9.
- Interfaces: none of the ledger's contracts. The mod's own `following` WIT keeps its shape except `refresh` answers when the read ends (`reading` and the read/stream rows of 4.1 go); the mod version moves up. Contract tests: `tests/following.json` on A5's fakes of awaited reads (a body in parts, a failed read), plus A1's grant-check record.
- Constraints: built on `watane:host@0.2.0` as merged (S448, S449); reads through the standard HTTP client to `raw.githubusercontent.com`, the one host of the grant, with the 1 MiB (was 4 MiB; ruling r1 F1.2), 10 000 post and reader rules kept; no host streams, `https-stream` or `stream-sink`; fakes for every network read in cloud tests (the live read stays `tests/journey/bob.sh` on a Mac); leaves "derived work that shows when it is behind" to a later slice (see the notes).
- Size: medium (about 1,200 lines with tests; most is deleting the stream state machine of 5.9).
- First task: bring `spec/TECHNICAL.md` to 0.2.0 (lines 94-109 `https-stream`, `streams`, `stream-sink`; 4.1's `read/<k>` and `stream/<s>` rows; 5.8 and 5.9) before code depends on it, and give FUNCTIONAL ids where an outcome leans on an id that does not say it (the awaited answer, the page after a restart mid-read).
- Pins: move `factory-ci.yml` `WATANE_TAG` and `delivery.yml`'s `gh release download` from v0.1.1 to v0.1.5-rc.5, the first watane release carrying A4 and A5 (`watane:host@0.2.0`).
- Story scope: AF4 says Alice "sees which of her posts have fallen behind their sources"; that is FUNCTIONAL Later (V4, O-2, BB-SOURCES, the human's). M5 is the migration of the follower's reads only, and proves F-FOLLOW-7 (a writer's version changed); it does not claim AF4 whole. Recorded for the async-first ledger.

Done 2026-12-12 (PR #67, 8ff13021 rebase): Alice follows a writer on watane 0.2.0 through awaited reads to raw.githubusercontent.com: new posts and versions arrive when the read ends, a changed version is named, a read that fails says why in words, and a reload or host restart mid-read never leaves a hanging check. async-first M5 done. Followed reads and published indexes and texts are capped at the host's 1 MiB (was 4 MiB). Builder Codex, reviewer Claude; 2 rounds (3/7, 0/6 approve), plus one CI fix before review (WASI P2 and P3 targets). Adversary HELD, user-sim ACCEPTED. Accepted risks R1.1 to R1.5, R2.1 (to record, #69). Follow-ups: #68 (cloud-setup), #69. About 3 h in flight.

### S461: blog-based upkeep (#68, #69)

Upkeep (exempt from the size rule). Guards first: #68 makes cloud build and review sessions install no
`watane-dev`, which every later slice's teams need.

1. A fresh cloud session runs `.claude/factory/cloud-setup.sh` and then has `watane-dev --version` at
   the pin `.github/workflows/factory-ci.yml` uses, from one source of the pin (#68, *guard*).
2. Each item of #69 holds: R2.1 recorded in spec/TECHNICAL.md section 6 (Not protected); removing the
   index-commit pin or the mod's cap check fails a test (cap at 1 MiB and 1 MiB + 1, one constant); the
   reload check of `regress_S335_reopen_mid_read.js` can fail; the page caps or filters refresh error
   text; the page lines the S335 validator named have tests; warm test time is back near 18 s (#69,
   *polish*).

Touches: `.claude/factory/cloud-setup.sh`, `.github/workflows/`, `logic/src/` (follow, kv, publish),
`ui/app.js`, `tests/ui/`, `spec/TECHNICAL.md` section 6. Constraints: no new reach and no change to the
1 MiB cap; the PR body says `Fixes #68` and `Fixes #69` (or `Refs` with what is left).

Done 2026-12-12 (PR #71, 3c2dcca9 rebase; Fixes #68 #69). Digest: a fresh cloud session sets up watane-dev from the CI-pinned, SHA-256-checked release archive, even on an old stable toolchain, and doctor is ok in about 30 s. Builder Codex, reviewer Claude; r1 2/8, r2 0/6 approve; user-sim ACCEPTED, adversary HELD. Accepted risks R2.1 to R2.4 (setup toolchain, not a section 6 boundary), recorded through #73. Polish and robustness: #72, #73. P1.4 (cloud-setup source in watane-mods factory/) stays a proposed factory change (watane-mods#27). In flight about 1 h 25 m.

### S483 blog-based upkeep: cloud setup robustness and S461 polish (#72 core, #73 polish)
Sketched 2026-12-12 by Deputy Scissors. Upkeep lane (exempt from the size rule). Builder Codex, reviewer Claude.
1. `.claude/factory/cloud-setup.sh` pins `rustup default stable` with a test (the review's red test `tests/regress_S461_pinned_default_toolchain.sh`), recovers from a partial earlier install (an existing `$DEST` without `bin/watane-dev`: removed before the move; only `watane` and `watane-dev` linked), and prints no raw rustup error on a setup that succeeds (#72: P2.1, P2.3, P2.6).
2. The CI header in `.github/workflows/factory-ci.yml` says what CI and cloud setup actually install; the "at most three, then ; and N more" limit of `ui/app.js` has a test; `cloud-setup.sh`'s header records accepted risks R2.1 to R2.3 and the non-x86_64 limit, one line each (#73: P2.4, P2.5, risks).
- Touches: `.claude/factory/cloud-setup.sh`, `.github/workflows/factory-ci.yml` (header only), `tests/`, `tests/ui/`. Interfaces: none.
- Constraints: the PR body says `Fixes #72` and `Fixes #73` only for what it does in full, else `Refs`. `.claude/factory/` is the synced factory copy: if the fix belongs in the template (watane-mods `factory/`), say so in the PR body instead of diverging silently.

Done 2026-12-13 (PR #82, bd3f79ed rebase). Digest: upkeep: cloud setup pins the stable toolchain, recovers a partial install and is quiet on success; CI header corrected; the UI three-error limit tested (Fixes #72, #73). Builder Codex, reviewer Claude: r1 0/6 approve. Polish #83. Accepted: R1.1 the synced copy reverts on the next sync (friction, factory change proposed).

### S518 blog-based: upkeep (S483 r1 polish, #83)
Sketched 2026-12-14 by Deputy Scissors. Upkeep lane (exempt from the size rule). Builder Codex, reviewer Claude.
1. The cloud-setup hook's warm path refuses a `$DEST` without `bin/watane` instead of linking a dangling `watane` (P1.2, guard), and its test pins the hook's own failure message, not the stub's stderr (P1.1).
2. The page-safety test covers a 5-error case ending "; and 2 more" (P1.3).
3. P1.4 workflow header wording, P1.5 quiet `sha256sum -c`, P1.6 TECHNICAL 721 "line and paragraph separators". Fixes #83.
- Touches: `.claude/factory/cloud-setup.sh`, `tests/`, `.github/workflows/factory-ci.yml`, `spec/TECHNICAL.md`.
- Constraints: P1.2's fix in `.claude/factory/cloud-setup.sh` is a synced factory file: also note it on the PR so the factory copy gets it. Protects: guard (P1.2), polish (rest).
Done 2026-12-14: blog-based#85 merged a912ad0f. A cloud session now repairs a half-cached watane install and says when its rustup update fails; B2 wording matches the page. Builder Codex, reviewer Claude, 1 round (0/4). Polish: #86.
