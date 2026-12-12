# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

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

## Done

In `factory/DONE.md`.

## Deputy decisions

- 2026-12-12 (Rock), S335 r1 F1.2: the followed-read body cap is the host's 1 MiB end to end (watane host TECHNICAL bounds every 0.2.0 `wasi:http` body to 1 MiB; blog-based's 4 MiB was its own TECHNICAL only). A writer can no longer publish an index or text over 1 MiB. undo: raise both if watane offers a larger per-grant bound.
- 2026-12-12 (Rock), S335 r1 P1.7: confirmed the build's TECHNICAL changes: package 0.3.0, `import published` dropped, the channel collect deferred (0.2.0 refuses an own collect in an async mod; the channel backend was unbuilt).
- 2026-12-12 (Rock), S335 r2: accepted R2.1 (a followed writer can grow one writer state value past the host 4 MiB value limit; only that follow breaks; same class as the Not protected quota item; to record, #69). security: no live data, no new reach (the follower chose the writer), undo by a per-writer cap.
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
