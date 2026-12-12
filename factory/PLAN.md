# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

### Initiative part: async-first / M5 (ready 2026-12-11)
Ledger: https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/async-first.md (commit ce3917b). Builds on: A4, A5. Status: ready 2026-12-11 (watane A4 ed5538d2, A5 09b99536 done).
Part, verbatim: "M5: the follower's reads of other writers' posts through the standard HTTP client to the hosts its grant names, the answer awaited; its caps and reading rules kept; its tests on a fake of awaited reads; no host streams, `https-stream` or `stream-sink`"
Story AF4, verbatim: "Alice follows another writer and sees which of her posts have fallen behind their sources". Demo: "blog-based's page on a real install".
Contract C-host2 (provider watane), verbatim: "`watane:host@0.2.0`, S434 section 1.3: host streams, `stream-sink`, `stream-producer` and `https-stream` removed; `wasi:http@0.3` to the exact hosts of a mod's grants and account-bound HTTPS for an account the host holds; sessions and toolsets as host resources with today's owner checks; `state.commit`; `timers` kept, `timer-sink.fired` async; collect and subscription functions stay sync. The memory limit only". Contract tests: "watane-dev's Harness fakes and contract tests for async functions (A5); A1's record for the concurrency, cancellation and grant-check facts of D-AF1 and D-AF4".
Hold (ledger Decisions): "**the hold** binds every mod part of this initiative. Until its own migration part starts, a project builds no new work on host streams, `https-stream`, host durable requests, or timers used to poll for an answer. Work in flight may finish; timers for other uses stay. Reason: under the clean break the human accepted (C1, watane#528), each such use is rewritten in that project's part; this carries watane's own hold (watane PLAN, 2026-12-08) to the mods. No consult found work in flight that it stops." M5 is this project's migration part and has started with this sketch. blog-based provides no contract of this initiative.

### S335 blog-based: following a writer through awaited reads on watane 0.2.0 (async-first M5)
Sketched 2026-12-11 by Deputy Paper, placed 2026-12-12 by Deputy Rock. Main line. Builder Codex, reviewer Claude. Initiative part: async-first / M5.
1. Alice enters a writer's GitHub address, asks for new posts, and when the answer comes back her list shows each of the writer's published posts with the title and number of its latest version; a version she already kept is not kept twice (F-FOLLOW-1, F-FOLLOW-4, F-FOLLOW-5).
2. The writer later publishes version 4 and changes the text of version 2 on the backend: Alice asks again, sees version 4, still reads version 2 as first kept, and the page says that the writer's version changed (F-FOLLOW-6, F-FOLLOW-7).
3. A backend that cannot be read (no index, a status other than 200, a text that does not match its SHA-256, an index or text above the 4 MiB cap) leaves what Alice kept and says why, and a read of another host than `raw.githubusercontent.com` is refused (F-FOLLOW-8, F-FOLLOW-9, F-FOLLOW-2).
4. Alice closes the page and reopens it, or watane restarts, mid-read: the page shows a read that ended, never one that hangs, and asking again finishes it (F-FOLLOW-4, F-KEEP-1).
- Touches: `logic/` (`follow.rs`, `kv.rs`, `lib.rs`), `wit/world.wit` and `wit/deps/`, `mod.toml`, `ui/`, `tests/following.json`, `tests/journey/bob.sh`, `spec/TECHNICAL.md` 3.2, 4.1, 5.8, 5.9.
- Interfaces: none of the ledger's contracts. The mod's own `following` WIT keeps its shape except `refresh` answers when the read ends (`reading` and the read/stream rows of 4.1 go); the mod version moves up. Contract tests: `tests/following.json` on A5's fakes of awaited reads (a body in parts, a failed read), plus A1's grant-check record.
- Constraints: built on `watane:host@0.2.0` as merged (S448, S449); reads through the standard HTTP client to `raw.githubusercontent.com`, the one host of the grant, with the 4 MiB, 10 000 post and reader rules kept; no host streams, `https-stream` or `stream-sink`; fakes for every network read in cloud tests (the live read stays `tests/journey/bob.sh` on a Mac); leaves "derived work that shows when it is behind" to a later slice (see the notes).
- Size: medium (about 1,200 lines with tests; most is deleting the stream state machine of 5.9).
- First task: bring `spec/TECHNICAL.md` to 0.2.0 (lines 94-109 `https-stream`, `streams`, `stream-sink`; 4.1's `read/<k>` and `stream/<s>` rows; 5.8 and 5.9) before code depends on it, and give FUNCTIONAL ids where an outcome leans on an id that does not say it (the awaited answer, the page after a restart mid-read).
- Pins: move `factory-ci.yml` `WATANE_TAG` and `delivery.yml`'s `gh release download` from v0.1.1 to v0.1.5-rc.5, the first watane release carrying A4 and A5 (`watane:host@0.2.0`).
- Story scope: AF4 says Alice "sees which of her posts have fallen behind their sources"; that is FUNCTIONAL Later (V4, O-2, BB-SOURCES, the human's). M5 is the migration of the follower's reads only, and proves F-FOLLOW-7 (a writer's version changed); it does not claim AF4 whole. Recorded for the async-first ledger.


## Sketched

## Done

In `factory/DONE.md`.

## Deputy decisions

- 2026-12-12 (Rock), S335 r1 F1.2: the followed-read body cap is the host's 1 MiB end to end (watane host TECHNICAL bounds every 0.2.0 `wasi:http` body to 1 MiB; blog-based's 4 MiB was its own TECHNICAL only). A writer can no longer publish an index or text over 1 MiB. undo: raise both if watane offers a larger per-grant bound.
- 2026-12-12 (Rock), S335 r1 P1.7: confirmed the build's TECHNICAL changes: package 0.3.0, `import published` dropped, the channel collect deferred (0.2.0 refuses an own collect in an async mod; the channel backend was unbuilt).
- 2026-12-12 (Rock), S335 r1: accepted risks R1.1 to R1.5 (overlapping refreshes, "Checked." after two failures, no read timeout, no version limit per post, dot segments in a branch), each recorded in TECHNICAL.

- 2026-12-12 (Rock): `codex_env = "watane"` set in factory/config.toml. The collection's `watane` Codex environment holds every collection repository (watane-mods factory/codex-envs.toml, picked 2026-12-09), so Codex builds and Claude reviews here as in the other projects.
- 2026-12-12 (Rock): M5 placed as S335 although AF4's "fallen behind" half waits on O-2: the part's own text is the migration of reads, which A4 and A5 (v0.1.5-rc.5) now allow.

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
