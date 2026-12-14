# blog-based: spec log

Append-only, newest first. A record: it explains why the documents say what they say, and is never
cited as a rule.

## 2026-12-14: split into the capabilities posts and sharing; history out

The human (Merlijn, 2026-12-14), on the rollout of the capability structure to every mod: "I would
rather have it done consistently." Form only: no requirement, section number or meaning changed.

- history out (M12): review rounds, slice ids, issue numbers and build status left TECHNICAL; the
  channel backend's follower side, which needs another design, got a Not designed yet entry.
  `[spec] records` set to slice ids.
- TECHNICAL 5.11, 7 changed: the fuel limit dropped; watane's calls have no fuel or wall-time limit.
- split: blog-based into posts (F-WRITE, F-VER, F-KEEP; TECHNICAL 3, 3.1, 4, 5, 5.1 to 5.4) and
  sharing (F-PUB, F-FOLLOW; TECHNICAL 3.2, 4.1, 4.2, 5.5 to 5.11). The index keeps F-AGENT, F-LOOK,
  Quality, the journeys, Later and Open, and TECHNICAL 1, 2, 6 and the decisions that span both (7).
  - cohesion: "sharing does posts between writers: publishing to a backend and following writers"
    covers every F-PUB and F-FOLLOW; "posts knows a person's own posts and their versions" covers
    F-WRITE, F-VER and F-KEEP.
  - coupling: sharing reaches posts only to read a post's versions and titles (TECHNICAL 4, 5.2);
    posts never reads sharing's state. Of the TECHNICAL citations, none goes from posts to sharing.
  - code: posts is `logic/src/lib.rs`; sharing is `publish.rs`, `follow.rs`, `format.rs`, `codec.rs`
    and `tests/delivery/`. The page `ui/app.js` holds both, in separate blocks (its Publish and
    Following parts), which can move to their own script file without splitting another module.
  - complexity: the sharing slices of `factory/DONE.md` (S219, S222, S224, S231, S335, S461) cite
    only sharing's sections and TECHNICAL 1 and 6 (S335 also touched `lib.rs`, for the world); the
    posts slices (S213, S215, S217, S299, S305) touched the editor and TECHNICAL 3 to 5.4 only.
- proposed for VISION: the project VISION on the template, and charters for posts and sharing
  (answer: waiting).

## 2026-12-14: name the separators filtered from page errors

S483 review P1.6, recorded in blog-based#83 and S518: B2's former phrase "separator characters"
could include ordinary spaces, but the page filters only line and paragraph separators.

- TECHNICAL 6 B2 clarified: "line and paragraph separators"; no boundary or behaviour changed.

## 2026-12-01: the house style, Drift

The human, 2026-12-01: chose a house style named Drift for watane and every mod (slick lines, soft
corners, aurora ground with glass cards, Geist and Space Mono, a peach-lilac-mint gradient), and
asked to apply it consistently across the whole app and its mods. Its source is watane-dev's mod
template (civic-tech-pioneer/watane#322).

- FUNCTIONAL 2.7 Look added: F-LOOK-1 to F-LOOK-4; term house style
- TECHNICAL 5.4 changed: the page links the copied `drift.css` and fonts, `style.css` only on top; a
  row in 7

## 2026-11-30: upkeep after S222 (S224)

The polish of S222's review (civic-tech-pioneer/blog-based#20), filed as issues #21 to #29, and #14.

- TECHNICAL 4.1, 5.9, 6 B1 changed: a writer's kept `error` holds at most 300 characters (#29);
  B1 names 5.9's per-call write limits (#28)
- TECHNICAL 5.8 changed: a Tests line for the offline reader (#28)
- TECHNICAL 5.10, 6 B2 changed: a writer is shown by address, the name apart as her claim (#29);
  the Check note's three texts (#23)
- TECHNICAL 5.11 changed: the shells named (not fish or csh), `${DIR:?}` in steps 2 and 4, step 4's
  per-path commit check, the stale Download wording, and the Tests line (#21, #22, #24 to #27)
- decided by the build team inside the sketch: the note "calls themselves “<name>”" and the 300
  character cap

## 2026-11-30: publish design, review round 3 (S219 r3)

Review round 3 of civic-tech-pioneer/blog-based#15 and the deputy's rulings on it.

- TECHNICAL 4.2, 5.8 changed: no `.nojekyll`; the archive writes nothing outside `blog-based/`,
  `.txt` files are served as they are since they have no front matter (review F3.1)
- TECHNICAL 5.7 changed: the channel rerun ends with `publish.version_exists` as expected and the
  agent never raises the version (review F3.2)
- TECHNICAL 5.7, 5.8, 5.10, 5.11 changed: the steps are joined with `&&`, list the archive, extract
  into a temporary folder and compare committed blobs; `sha256sum` fallback; one Download name
  (review P3.1, P3.2, P3.4, P3.6 to P3.8, the deputy's ruling)
- TECHNICAL 6 changed: a blog-based build is trusted, and the archive's hash is not authentication
  (review R3.1, R3.2, accepted)

## 2026-11-30: publish design, review round 2 (S219 r2)

Review round 2 of civic-tech-pioneer/blog-based#15 and the deputy's rulings on it.

- F-PUB-6 changed: for their own channel, the address comes once its first release has given the
  channel's link (review P2.1)
- TECHNICAL 5.11 added: the files reach disk byte for byte as one checked archive, by commands,
  never through an agent's context or a clipboard; `site.rs` is ASCII (`escape_default`); red tests
  named for S220 (review F2.1, the deputy's ruling)
- TECHNICAL 3.2, 4.1, 4.2, 5.6 to 5.10 and 7 changed: `archive` added and `delivery` carries no
  content; `published.index` takes the writer, `writers` added; the writer refuses what readers
  refuse; one cap C on `archive`'s bytes for both backends, measured by S220; a refresh counts the
  index and `writer/<k>`; the pack's test delivers; TOML escapes named; a kept version keeps its
  first title (review P2.2 to P2.11, the deputy's ruling)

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
