# blog-based: spec log

Append-only, newest first. A record: it explains why the documents say what they say, and is never
cited as a rule.

## 2026-11-30: publish design, review round 1 (S219 r1)

Review round 1 of civic-tech-pioneer/blog-based#15 and the deputy's rulings on it.

- F-PUB-5 changed: the own channel needs a coding agent with watane-dev, a web host and the
  writer's own login there, besides the app's confirmation (review F1.4)
- F-FOLLOW-7 narrowed to "if the index later gives another SHA-256"; a text edited without its index
  is recorded in TECHNICAL 6 Not protected (review F1.5, the deputy's ruling)
- Quality: the time to reach a follower is given per backend (review P1.3)
- TECHNICAL 3.2, 4.2, 5.6 to 5.10, 6 and 7 changed: `current` replaces the function `settings`,
  `site` answers files and steps, the pack carries its texts in `logic/src/site.rs`, a refresh batch
  is bound by bytes, a mismatched text is skipped and named; A1.1 to A1.3 recorded as accepted risks
  (the deputy's ruling); followed names and titles use watane dist 4.1's text rules (A1.4)

## 2026-11-30: publish backends designed; O-1 closed (S219)

The human (BB-PUBLISH, relayed by the sync session): "I would say a configurable back-end, including
GitHub pages or our own channel, but we need an abstraction to cover either."

- F-PUB-1 to F-PUB-7 added (2.5 Publishing; F-PUB-1 said, the rest inferred from it and from V6)
- F-FOLLOW-1 to F-FOLLOW-9 added (2.6 Following; inferred: "a follower reads either")
- F-AGENT-4 added (inferred from F-AGENT-1: the tools reach what the page reaches)
- Quality: "nothing in this version sends them elsewhere" replaced: posts leave only when their writer
  publishes them, through the writer's own tools; GitHub reads are the only network use
- Later: publishing and following writers moved into Requirements; a third backend, unfollow, a
  difference of followed versions and a readable Pages site added to Later
- retired: O-1 (answered: BB-PUBLISH, a configurable backend)
- TECHNICAL 3.2, 4.1, 4.2, 5.5 to 5.10 added; 1, 2, 6 and 7 extended (S219 design; built by S220)
- decided by the build team inside the sketch: GitHub writers are read from
  raw.githubusercontent.com, since watane grants network hosts per release by exact name only; the
  own channel carries posts as releases of a post pack answering a collect, since watane's channel
  holds only release and listing statements

## 2026-11-30: adopted by spec-adopt

The documents were drafted from the post `posts/blog-based-development.md` (draft 2, 2026-11-19) in
slice S213 (civic-tech-pioneer/blog-based#3); the post stays the source of the vision.

- V1 to V7, VB1, VB2 added (from the post; the short names and the Success lines are proposals in
  the S213 pull request)
- F-WRITE-1 to F-WRITE-6, F-VER-1 to F-VER-4, F-AGENT-1 to F-AGENT-3, F-KEEP-1 added (S213)
- O-1, O-2 added (the post's two open questions, unchanged)
