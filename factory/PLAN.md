# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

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


## Done

In `factory/DONE.md`.

## Deputy decisions

## Human answers

- 2026-11-30 (relayed by the sync session, ~17:50 UTC): **BB-PUBLISH: a configurable backend.** In the human's words: "I would say a configurable back-end, including GitHub pages or our own channel, but we need an abstraction to cover either." So neither option alone: published posts go through a publish-backend abstraction with at least two backends, the mod's own watane channel and GitHub Pages, chosen per writer by configuration. FUNCTIONAL O-1 is closed by S219's spec-change. BB-SOURCES and the VISION lines of PR #3 are still open.

## Waiting on the human

- **Ahead (needed by the channel half after S222, ~tomorrow): blog-based's first published release.** Post packs depend on a published blog-based release (`watane-dev publish`), which you approve in the watane app. Recommend: approve it when S222 merges; the deputy will send the exact command and release then.
- **Ahead (needed by the derived-work slice, ~after the publish slice): BB-SOURCES, how does derived
  code record its sources?** (a) one file in the code's repository listing posts and versions; (b) a
  line at the top of each source file. Recommend (a): one place to compare against new versions, works
  for any language; (b) can come later as finer provenance.

## Friction

## Suite time
