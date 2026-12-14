# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S518 blog-based: upkeep (S483 r1 polish, #83)
Sketched 2026-12-14 by Deputy Scissors. Upkeep lane (exempt from the size rule). Builder Codex, reviewer Claude.
1. The cloud-setup hook's warm path refuses a `$DEST` without `bin/watane` instead of linking a dangling `watane` (P1.2, guard), and its test pins the hook's own failure message, not the stub's stderr (P1.1).
2. The page-safety test covers a 5-error case ending "; and 2 more" (P1.3).
3. P1.4 workflow header wording, P1.5 quiet `sha256sum -c`, P1.6 TECHNICAL 721 "line and paragraph separators". Fixes #83.
- Touches: `.claude/factory/cloud-setup.sh`, `tests/`, `.github/workflows/factory-ci.yml`, `spec/TECHNICAL.md`.
- Constraints: P1.2's fix in `.claude/factory/cloud-setup.sh` is a synced factory file: also note it on the PR so the factory copy gets it. Protects: guard (P1.2), polish (rest).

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

- 2026-12-13 (S483 R1.1): blog-based keeps a project-specific `.claude/factory/cloud-setup.sh` and a line in `check-mod.sh`; the template sync (51ca287) already reverted S461's hook once and will revert S483's. Proposed factory change: the template calls an optional project-local setup hook (outside `.claude/factory/`) so a project never edits the synced copy.

## Suite time
