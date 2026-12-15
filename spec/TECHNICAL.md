# blog-based: technical specification

How blog-based realises `FUNCTIONAL.md` as a watane mod: a logic part in WebAssembly, a page, and
the host's state and agent tools. Sections cite requirement ids in their `Realises:` lines; code
cites these sections as `TECHNICAL <n>`. This index holds what spans the capabilities; each
capability's TECHNICAL holds the rest under the same section numbers (2).

Watane's rules cited in blog-based's TECHNICAL documents are watane's `spec/TECHNICAL.md` (W2, W13, W26, W30, W34, the grants of section 3 and the network grant
of host 6.8), watane's `dist/TECHNICAL.md` 4.1 to 4.3, `host/TECHNICAL.md` 6.2 (limits),
`dev/TECHNICAL.md` 6.3 (the build copy) and 10.4.1 (`publish --push`), and `pkg/TECHNICAL.md` 6.1
and 6.3 (what a package holds, and its size).

## 1. Constraints

Realises: – (the product is a watane mod; VB1, VB2)

- blog-based is one watane mod, slug `blog-based`. The package version in `wit/world.wit` is the
  mod's version.
- The logic part is Rust compiled to `wasm32-wasip3`, with only the crates `AGENTS.md` allows
  (serde, serde_json, wit-bindgen). It has no files, clock or randomness; its only network is
  HTTPS to `raw.githubusercontent.com`, on a follower's request (5.8). Each call runs in a fresh
  instance, and its writes become visible only when the call succeeds.
  The P3 standard library brings in `wasi:cli`, `wasi:clocks` and `wasi:filesystem@0.3.0`
  interfaces; blog-based does not call them or request a filesystem, clock or CLI grant.
- blog-based never holds an account, password or token: it never writes to a backend itself
  (F-PUB-5, watane W30).
- The page is static files in `ui/`, with no inline script and nothing from another site.
- A post is stored as the text the writer gave, byte for byte; blog-based never parses its markdown.

## 2. Parts

Realises: – (1, the shape of a watane mod)

| Part | Reason to exist | Depends on |
|---|---|---|
| logic (`logic/`) | keeps posts and versions, names titles, computes differences | the host's `watane:host/state` |
| page (`ui/`) | lets the person write, read and compare | the host's `/watane.js` calls and event stream |
| host (watane) | runs the logic, serves the page, offers the calls to the person's agent as MCP tools, keeps the state | — |
| post pack (`blog-based-posts`, one mod per writer) | carries a writer's published versions in their own watane channel and answers them to followers (5.7) | the follower's blog-based, through the collect `published` |
| GitHub repository of a writer | holds a writer's published versions; GitHub Pages serves them to people, `raw.githubusercontent.com` to followers' blog-based (5.8) | the writer's own git login |
| the writer's tools | put the files that `publish.site` answers on the backend: `watane-dev publish` with the confirmation in the watane app, or `git push` | the writer's own git login and watane identity |

The page and the agent reach the logic only through the calls of section 3; neither reads the state.
All rules about posts live in the logic, so the page and the agent get the same results (F-AGENT-1,
F-AGENT-4).


The parts above are cut into two capabilities, each with its own VISION, FUNCTIONAL and TECHNICAL in
its folder. Each section number lives in exactly one TECHNICAL of blog-based, so `TECHNICAL n.m`
resolves without a file name.

| Capability | Sections | Code | Depends on |
|---|---|---|---|
| [posts](posts/TECHNICAL.md) | 3, 3.1, 4, 5, 5.1 to 5.4 | `logic/src/lib.rs`; the editor, list and difference parts of `ui/app.js` | — |
| [sharing](sharing/TECHNICAL.md) | 3.2, 4.1, 4.2, 5.5 to 5.11 | `logic/src/publish.rs`, `follow.rs`, `format.rs`, `codec.rs`, `recorded_site.rs`; the Publish and Following parts of `ui/app.js`; `tests/delivery/` | posts (versions and titles, 4 and 5.2) |

`logic/src/kv.rs` (private state and the capped HTTPS read) is shared. Sharing reads posts' versions
and titles; posts never reads sharing's state. This index keeps the constraints (1), the parts (2),
the security model (6) and the decisions that span both (7).

## 6. Security

Realises: – (V7; the person's machine holds the posts)

- Assets: the posts and their versions, in the mod's private state; the versions kept from followed
  writers; the writer's unpublished versions, which never leave the machine through blog-based.
- Callers: the page, the person's agent through the host's MCP tools, and post packs, which only
  answer blog-based's collect. blog-based asks no other mod to call it; a mod that the participant
  grants a call into it is a caller like the page (Not protected, below).
- The page shows post text as text, so a post cannot run script in the page; this holds for followed
  posts and names too.

Boundaries (`factory/config.toml` `boundaries` names this section; a slice whose diff touches a file
named here gets the adversary):

| Id | Boundary | Attacker | Holds it | Files |
|---|---|---|---|---|
| B1 | untrusted network content into state: what a GitHub repository (or GitHub) answers becomes kept versions only through 4.2's reader rules, the 1 MiB body cap, the SHA-256 of each text, and keep-first | a followed writer, anyone who can push to her repository, or GitHub | the awaited HTTP reader caps each body at 1 MiB; `refresh` writes nothing of an index that fails the rules; `keep` writes a version once; `state.commit` records accepted versions before another await; a kept `error` is capped at 300 characters, quotes no index text and holds no control, direction, separator or listed invisible character (not every Unicode Cf), and `writers` caps and filters it again when it shows it | `logic/src/follow.rs`, `logic/src/format.rs`, `logic/src/kv.rs` |
| B2 | followed text, names and titles into the page: shown as text, never as HTML | the same | `textContent` only; a writer shown by address, the name apart as her claim; shown error text is capped at 300 characters per item with control, format, and line and paragraph separators removed | `ui/app.js`, `ui/index.html` |
| B3 | what leaves the machine: `site` and `archive` hold only published versions (F-PUB-3); requests go only to `raw.githubusercontent.com` (the grant), at URLs built from a parsed address and ids and versions that passed 4.2's rules | a caller of the mod, a hostile index (ids and versions in URLs) | `collect` reads versions 1 to `published/<id>`; `raw_url` from a parsed `Repo`; the host refuses other hosts | `logic/src/publish.rs`, `logic/src/format.rs`, `logic/src/follow.rs`, `mod.toml`, `wit/world.wit` |
| B4 | the steps run on the writer's machine with her rights: they write only `blog-based/` files that pass both checks, and nothing else | a changed archive between `site` and the fetch, or a hostile build's archive | the listing, path and `SHA256SUMS` checks of 5.11, and no link or path of another kind where step 2 writes, before any write; scripts quoted for any shell | `logic/src/publish.rs`, `logic/src/codec.rs`, `tests/delivery/` |

Grants, each approved by the participant in watane (watane section 3):

| Mod | Grant | Why |
|---|---|---|
| blog-based | `storage` | posts, settings and kept versions (4, 4.1) |
| blog-based | `http raw.githubusercontent.com` | reading GitHub writers (5.8); HTTPS only, that host only (host 6.8) |
| blog-based | none for `published` | the interface is defined for packs but not imported (3.2) |
| post pack | `subscribe mods:blog-based/published from blog-based` | answering followers' collects (5.7); the pack has no storage and no network |

No grant writes to a backend: a channel release is signed by watane's `dist` after the writer's
confirmation (W13), and a GitHub push uses the writer's own git login (W30). The channel's steps
(5.7) publish with `--no-source`: `publish --push` then pushes only the channel's site folder, whose
packages hold the published versions and nothing else; without it, it would also push the pack's
source, the same published texts, to a repository `<owner>/blog-based-posts` (dev 10.4.1). No new
watane grant kind and no watane change is needed.

Not protected:
- an error kept by an older build of blog-based may quote index text until that writer's next read
  (`writers` caps and filters it, but cannot tell quoted text).
- any caller that can call the mod can write a new version of any post, publish any version and
  choose the backend (the page and the person's agent are the person's own). Nothing is ever
  overwritten or deleted, so an unwanted version leaves every earlier one readable; an unwanted
  publish only reaches a backend when the writer's own tools push the files. Two such callers are
  named: followed text can carry prompt injection that drives the person's agent to publish and push
  unpublished versions, and another mod granted `call mods:blog-based/publish` can do the same.
- the network grant reaches every path of `raw.githubusercontent.com`, so blog-based can read any
  public repository there, and a changed build of it could send data out in request paths. This
  build builds URLs only from a followed address and ids and versions that passed 4.2's rules.
- a branch with `.` or `..` segments (`github:o/r@./x`) is normalised away by the URL parser, so a
  read can reach another path of the same repository than the address names; the host and the
  repository stay the same, and nothing leaves the machine.
- a GitHub writer's published versions are not signed: whoever can push to the repository, or
  GitHub itself, can change or remove them. A follower keeps the first text and is told of a change
  (F-FOLLOW-7); a follower who first reads after the change sees only the changed text.
- a GitHub text edited on the backend without its index (for example in GitHub's web view) is not
  seen as changed: a follower who kept the version keeps the first text and is told of a change only
  if the index later gives another SHA-256 (F-FOLLOW-7); a follower who has not kept it is told that
  it does not match its index (4.2).
- a post pack's writer key is its own claim: a pack from any channel can answer as any writer, and
  blog-based cannot see which pack answered a collect (W34). The watane app shows the pack's real
  publisher at install. So a pack can block or spoof every channel writer, for all channel writers:
  duplicate keys with conflicting entries, a spinning or oversized answer that fails `refresh` for
  all channel writers, or answering first for a version not yet kept: a first answer is kept. A
  second pack that claims a kept version only marks it changed.
- `site`'s steps and `archive` run on the writer's machine with her rights; a blog-based build is
  trusted as any program she runs. A hostile build's archive could write unlisted members (a git
  hook, setuid files or device nodes); the steps' listing refuses anything but regular files under
  the expected paths, and `SHA256SUMS` must list exactly the extracted files.
- the archive's SHA-256 comes from the same mod (`site`): the first check proves transport
  integrity and that no publish came in between, not that the archive is authentic.
- a post pack, or a GitHub repository, can answer much or slowly; the 1 MiB body cap bounds
  bytes, but a slow read may delay Check and the next writer. The HTTP path has no
  explicit per-read timeout; cancellation or the host's call limits may end it.
- GitHub Pages renders a published text that starts with front matter (`---`): people who read it on
  Pages see it rendered; followers read the raw bytes (4.2).
- a cancelled or interrupted read can leave already committed versions, and a later `refresh`
  retries the missing ones. It leaves no body chunks or read marker in state.
- a followed writer, or a pack claiming one, can fill the follower's 256 MiB `quota_bytes` (host
  6.2) with about 256 versions of 1 MiB. After that, the follower's own `posts.write` fails, and there
  is no unfollow (FUNCTIONAL Later). This needs a writer the follower chose to follow; its fix
  (unfollow, a per-writer cap) is Later work.
- after many index generations, one followed writer's state value (`posts` and `changed`
  never shrink) can exceed the host's 4 MiB `value_bytes` limit. Every refresh of that writer then
  traps. Only a writer the follower chose can cause this; unfollow or a per-writer cap is Later work.
- a follower's reads tell GitHub which writers the follower follows, and when.

## 7. Decisions

Realises: – (sections 1, 2 and 6, and what spans the capabilities)

| Rule in force | Reason | Cost to undo |
|---|---|---|
| No events to other mods | nobody subscribes to them | low: add a `changes` interface |
| The page uses Drift as a copy of watane-dev's `drift.css` and fonts, with `style.css` only on top | the human chose one house style for watane and every mod; a copy keeps the page's files static and same-origin (1) | low: the page's look only |

## Not designed yet

Nothing here: each capability lists its own.
