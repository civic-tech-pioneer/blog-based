# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

### S483 blog-based upkeep: cloud setup robustness and S461 polish (#72 core, #73 polish)
Sketched 2026-12-12 by Deputy Scissors. Upkeep lane (exempt from the size rule). Builder Codex, reviewer Claude.
1. `.claude/factory/cloud-setup.sh` pins `rustup default stable` with a test (the review's red test `tests/regress_S461_pinned_default_toolchain.sh`), recovers from a partial earlier install (an existing `$DEST` without `bin/watane-dev`: removed before the move; only `watane` and `watane-dev` linked), and prints no raw rustup error on a setup that succeeds (#72: P2.1, P2.3, P2.6).
2. The CI header in `.github/workflows/factory-ci.yml` says what CI and cloud setup actually install; the "at most three, then ; and N more" limit of `ui/app.js` has a test; `cloud-setup.sh`'s header records accepted risks R2.1 to R2.3 and the non-x86_64 limit, one line each (#73: P2.4, P2.5, risks).
- Touches: `.claude/factory/cloud-setup.sh`, `.github/workflows/factory-ci.yml` (header only), `tests/`, `tests/ui/`. Interfaces: none.
- Constraints: the PR body says `Fixes #72` and `Fixes #73` only for what it does in full, else `Refs`. `.claude/factory/` is the synced factory copy: if the fix belongs in the template (watane-mods `factory/`), say so in the PR body instead of diverging silently.

## Sketched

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
