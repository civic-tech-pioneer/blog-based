# blog-based: technical specification

How blog-based realises `FUNCTIONAL.md` as a watane mod: a logic part in WebAssembly, a page, and
the host's state and agent tools. Sections cite requirement ids in their `Realises:` lines; code
cites these sections as `TECHNICAL <n>`.

Publishing and following (3.2, 4.1, 4.2, 5.5 to 5.10, and their rows in 6 and 7) are designed and
not built yet; the build slice that builds them follows this design. Watane's rules cited here are
watane's `spec/TECHNICAL.md` (W2, W13, W26, W30, W34, the grants of section 3 and the network grant
of host 6.8) and watane's `dist/TECHNICAL.md` 4.1 to 4.3.

## 1. Constraints

Realises: – (the product is a watane mod; VB1, VB2)

- blog-based is one watane mod, slug `blog-based`. The package version in `wit/world.wit` is the
  mod's version.
- The logic part is Rust compiled to `wasm32-wasip2`, with only the crates `AGENTS.md` allows
  (serde, serde_json, wit-bindgen). It has no files, clock or randomness; its only network is
  HTTPS to `raw.githubusercontent.com`, on a follower's request (5.8). Each call runs in a fresh
  instance, and its writes become visible only when the call succeeds.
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

## 3. Interface

Realises: F-WRITE-*, F-VER-*, F-AGENT-1

The mod exports one interface, `posts`, and imports only `watane:host/state`:

```wit
interface posts {
  record summary { id: string, title: string, version: u32 }
  record post { id: string, version: u32, latest: u32, title: string, text: string }
  enum change { same, added, removed }
  record line { change: change, text: string }

  %list: func() -> list<summary>;
  read: func(id: string, version: option<u32>) -> result<post, string>;
  write: func(id: option<string>, text: string) -> result<summary, string>;
  diff: func(id: string, %from: u32, to: u32) -> result<list<line>, string>;
}
```

- `list`: every post, oldest first, each with its latest version's title and number (F-VER-1).
- `read`: one version; `version` none means the latest. `latest` lets a caller offer versions
  1 to `latest` (F-VER-2).
- `write`: `id` none saves version 1 of a new post (F-WRITE-1); an id saves the next version of that
  post (F-WRITE-2). It answers the summary of the version that now is the latest.
- `diff`: the lines of version `from` against version `to` (F-VER-3); either order is allowed.
- A refusal is the `err` string, one of (F-WRITE-4, F-VER-4): `a post needs text`, `no post <id>`,
  `post <id> has no version <n>`.

The host gives agents these four calls as MCP tools named `blog-based_posts_list`,
`blog-based_posts_read`, `blog-based_posts_write` and `blog-based_posts_diff`; a tool answers the
`ok` value as its text, and an `err` as an error. The page calls them as
`watane.call("posts.<fn>", args)` and gets `{"ok": ...}` or `{"err": ...}`.

### 3.2 Publishing and following

Realises: F-PUB-*, F-FOLLOW-*, F-AGENT-4

The package version becomes `0.2.0`. The mod adds two exports, `publish` and `following`, and two
imports: its own interface `published` (a collect, watane W34: no grant) and
`wasi:http/outgoing-handler@0.2.x` with `mod.toml` `[http] hosts = ["raw.githubusercontent.com"]`
(the grant `http raw.githubusercontent.com`). The world:

```wit
world blog-based {
  import watane:host/state@0.1.0;
  import wasi:http/outgoing-handler@0.2.x;   // the version watane-dev's wit/deps holds
  import published;
  export posts;
  export publish;
  export following;
}

/// What the writer publishes, and where.
interface publish {
  use posts.{summary};
  /// A GitHub repository whose branch GitHub Pages serves.
  record repository { owner: string, repo: string, branch: string }
  variant backend {
    /// The writer's own watane channel, by its link `watane:<key>@<base>`.
    channel(string),
    github(repository),
  }
  /// `address` is the writer's address (4.2), none until a backend is chosen.
  record settings { backend: option<backend>, name: string, address: option<string> }
  /// One file to put on the backend: a path relative to the folder the writer's tools push.
  record file { path: string, text: string }

  settings: func() -> settings;
  /// Chooses the backend and the name followers see.
  choose: func(backend: backend, name: string) -> result<settings, string>;
  /// Publishes versions 1 to `version` of post `id`; answers the post's highest published version.
  publish: func(id: string, version: u32) -> result<summary, string>;
  /// Every post with a published version, oldest first, at its highest published version.
  published-posts: func() -> list<summary>;
  /// The files for the chosen backend (5.7, 5.8).
  site: func() -> result<list<file>, string>;
}

/// The writers this person follows, and their posts as kept.
interface following {
  use posts.{summary, post};
  /// `id` is the writer id (4.2); `waiting`: a channel writer whose post pack has not answered;
  /// `error`: why the last read of the backend failed, none after a read that succeeded.
  record writer { id: string, address: string, name: string, posts: list<summary>,
                  waiting: bool, error: option<string> }
  /// A kept version; `changed`: the backend has since given other text for it (F-FOLLOW-7).
  record followed { post: post, changed: bool }
  /// `kept`: versions kept by this call; `remaining`: versions still to read;
  /// `error`: why the backend could not be read (also kept in `writer.error`).
  record progress { kept: u32, remaining: u32, error: option<string> }

  follow: func(address: string) -> result<writer, string>;
  writers: func() -> list<writer>;
  /// Reads the writer's backend and keeps up to 8 new versions; call again while `remaining` > 0.
  refresh: func(writer: string) -> result<progress, string>;
  read: func(writer: string, id: string, version: option<u32>) -> result<followed, string>;
}

/// The collect that post packs answer (5.7). blog-based imports it; each pack exports it.
interface published {
  /// One published version that a pack holds. `writer` is `watane:<key>`; `sha256` is lowercase hex.
  record entry { writer: string, name: string, id: string, version: u32, title: string,
                 sha256: string }
  /// Every published version of every pack.
  index: func() -> list<entry>;
  /// The text of one version: one text from the pack that holds it; an empty list from the others.
  text: func(writer: string, id: string, version: u32) -> list<string>;
}
```

Refusals, as the `err` string: `a backend is needed` (F-PUB-7), `no post <id>`,
`post <id> has no version <n>`, `nothing is published yet`, `a name needs 1 to 64 characters`,
`not a channel link: <why>`, `not a GitHub repository: <why>`, `blog-based follows watane:<key>@<base>#blog-based-posts, github:<owner>/<repo>[@<branch>] or https://github.com/<owner>/<repo>`
(F-FOLLOW-2), `not following <writer>`, `<writer> has no post <id>`,
`<writer>'s post <id> has no version <n>`. A backend that cannot be read is not a refusal:
`refresh` answers `ok` with the cause in `progress.error` and keeps it in `writer.error`, so the
cause is kept with the call's other writes (F-FOLLOW-8).

The MCP tools follow the rule above: `blog-based_publish_<fn>` and `blog-based_following_<fn>`.

## 4. Formats

Realises: F-KEEP-1, F-WRITE-6

The logic keeps everything in the mod's private state (`watane:host/state`), which the host keeps
across restarts of the host. A preview's state lives in the preview's home: a restart of the
preview host keeps it, while `watane-dev serve --stop` deletes that home, state included.

| Key | Value |
|---|---|
| `next` | JSON number: the number of the next post id; absent means 1 |
| `posts` | JSON array of post ids, oldest first |
| `post/<id>` | JSON object `{"latest": <n>, "title": "<title of version n>"}` |
| `post/<id>/<n>` | the UTF-8 text of version n, as saved |

- A post id is `p<number>`, from `next`, which only grows: an id is never given twice (F-WRITE-6).
- Version n of a post is written once and never rewritten or deleted.
- Later slices record sources by post id and version number, so both stay as they are; a followed
  post is named by its writer id (4.2) and its post id.

### 4.1 State of publishing and following

Realises: F-PUB-1, F-PUB-2, F-FOLLOW-4, F-FOLLOW-7, F-KEEP-1

| Key | Value |
|---|---|
| `publish/settings` | JSON `{"backend": {"channel": "<link>"} \| {"github": {"owner", "repo", "branch"}}, "name": "<name>"}`; absent: no backend |
| `published/<id>` | JSON number: the highest published version of post `<id>`; it only grows |
| `writers` | JSON array of writer ids (4.2), in the order followed |
| `writer/<k>` | JSON `{"address", "name", "posts": [{"id", "latest", "title"}], "error": <text or null>, "changed": [["<id>", <n>], ...]}` for the k-th writer of `writers`, from 1 |
| `writer/<k>/index` | the last index read from the backend that passed 4.2's reader rules, as JSON |
| `writer/<k>/<id>/<n>` | the UTF-8 text of version n of the writer's post, as first kept; never rewritten |
| `writer/<k>/<id>/<n>/sha256` | the lowercase hex SHA-256 of that text |

### 4.2 The published format and addresses

Realises: F-PUB-2, F-PUB-3, F-PUB-4, F-PUB-6, F-FOLLOW-1, F-FOLLOW-2

Both backends carry the same files, format 1, in a folder `blog-based/`: at the root of the
published branch on GitHub, under `logic/site/` in a post pack.

```text
blog-based/
  index.json            the writer's published posts and versions
  posts/<id>/<n>.txt    the text of version n of post <id>, byte for byte as saved
```

`index.json`, UTF-8 JSON:

```json
{"format": 1,
 "writer": "<the writer's address>",
 "name": "<the writer's name>",
 "posts": [{"id": "p1", "versions": [{"version": 1, "title": "Leases", "sha256": "<64 hex>"}]}]}
```

- Posts in the writer's order (oldest first); versions 1 to the highest published, each once, in
  order. `sha256` is the lowercase hex SHA-256 of the text file's bytes; the logic computes it in
  pure Rust, unit-tested against the FIPS 180-4 examples.
- The text files end in `.txt` so that GitHub Pages serves them as they are: it renders `.md`
  files even without front matter.
- A reader ignores fields it does not know; a later format that changes a meaning has another
  `format` number. A reader refuses: a `format` other than 1 (`<writer> publishes format <n>`), an id
  that is not `p<number>`, versions that are not 1 to n in order, a `sha256` that is not 64
  lowercase hex, a name of 0 or more than 64 characters, an `index.json` or a text above 4 MiB, a text
  whose SHA-256 is not its index's (that version stays to be read), and more than 10 000 posts.
- `writer` is the publisher's own claim; a follower of GitHub uses the address it followed instead.

Addresses (F-PUB-6, F-FOLLOW-1):

```abnf
address = channel / github / github-url
channel = "watane:" key "@" base "#blog-based-posts"   ; watane dist 4.2: a link to the writer's post pack
github  = "github:" owner "/" repo [ "@" branch ]      ; branch defaults to "main"
github-url = "https://github.com/" owner "/" repo ["/"]   ; read as github: with branch "main"
owner   = 1*39( ALPHA / DIGIT / "-" )                  ; not starting or ending with "-"
repo    = 1*100( ALPHA / DIGIT / "-" / "_" / "." )      ; not "." or ".."
branch  = 1*100( ALPHA / DIGIT / "-" / "_" / "." / "/" ) ; no "..", no "//", no "/" at an end
key     = 52 z-base-32 characters                      ; watane's publisher key text
```

- The writer id: `github:<owner>/<repo>@<branch>` with owner and repo in lowercase (GitHub names
  ignore case), or `watane:<key>`; the base of a channel link is where to read, not who (watane dist
  4.2), so it is not part of the id. Following an address whose writer id is followed already
  answers that writer.
- A writer's address: for GitHub, `github:<owner>/<repo>@<branch>`; for a channel, the writer's
  channel link with `#blog-based-posts`.
- URLs are built only from a parsed address and ids and versions that passed the reader rules:
  `https://raw.githubusercontent.com/<owner>/<repo>/<branch>/blog-based/index.json` and
  `.../blog-based/posts/<id>/<n>.txt`.

## 5. Behaviour

Realises: F-WRITE-*, F-VER-*

### 5.1 Saving

Realises: F-WRITE-1, F-WRITE-2, F-WRITE-3, F-WRITE-4

Text that is empty or only white space is refused. Text equal to the latest version makes no new
version and answers that version. Otherwise version `latest + 1` is written, then `post/<id>` with
its number and title; a new post also takes `p<next>`, grows `next` and appends to `posts`. One call
writes all of it or nothing (section 1).

### 5.2 Titles

Realises: F-WRITE-5

The title is the first line that is not empty once leading `#` characters and surrounding white
space are removed, with those removed; `Untitled` when there is none. It is computed when a version
is saved and kept in `post/<id>` for the latest version.

### 5.3 Differences

Realises: F-VER-3

Pure Rust in the logic, unit-tested. The texts are split into lines (`str::lines`, so a final newline
and `\r` do not count). The common prefix and suffix are `same`. The middle is aligned by a longest
common subsequence table; when the middle's two line counts multiplied exceed 1 000 000, the middle
is all its old lines `removed` and then all its new lines `added`, which is correct but not minimal.
Within each change, removed lines come before added lines.

### 5.4 The page

Realises: F-WRITE-*, F-VER-*, F-AGENT-2, F-AGENT-3

The page lists posts, edits the open post's latest version, reads any version read-only, and shows a
difference with added and removed lines marked. It sets every text from a post as text, never as
HTML. On each `changed` message of the event stream it reads the list and the open post again; when
the editor holds unsaved edits, it keeps them and says that a newer version exists.

### 5.5 Backends

Realises: F-PUB-1, F-FOLLOW-1

A backend is a Rust trait inside the logic, with one implementation per backend; everything else
(state, the format of 4.2, the reader rules, keeping) is shared and does not know which backend
it serves:

```rust
trait Backend {
    /// The files that put the writer's published versions on this backend (writer side).
    fn site(&self, published: &Published) -> Vec<File>;
    /// The published index of one writer, after 4.2's reader rules (follower side).
    fn index(&self, writer: &WriterId) -> Result<Index, String>;
    /// The text of one published version, checked against its index's sha256.
    fn text(&self, writer: &WriterId, id: &str, version: u32) -> Result<String, String>;
}
```

A new backend is a new implementation, a new `backend` case and a new address form; a backend never
writes anywhere itself (F-PUB-5). The writer id says which backend a followed writer uses: a follower
finds it from the address alone.

### 5.6 Publishing

Realises: F-PUB-1, F-PUB-2, F-PUB-3, F-PUB-4, F-PUB-6, F-PUB-7

- `choose` checks the backend (a channel link of 4.2 without the `#` part, or a repository of 4.2's
  grammar) and the name, and writes `publish/settings`. Changing the backend keeps every
  `published/<id>`: the next `site` carries all of them to the new backend.
- `publish(id, n)` refuses with no backend, an unknown post or version; else it sets
  `published/<id>` to the larger of n and its value. It never lowers it (F-PUB-4).
- `site` refuses with no backend or nothing published; else it answers the files of the chosen
  backend (5.7, 5.8), built only from versions 1 to `published/<id>` of each post (F-PUB-3). Equal
  state gives equal files.

### 5.7 The own channel backend

Realises: F-PUB-1, F-PUB-5, F-FOLLOW-3, F-FOLLOW-4

Watane's channel holds only signed statements about releases and listings (watane dist 4.1, 4.3),
and only `dist` signs, after the participant's confirmation (W13). So the writer's published
versions go into their channel as releases of a **post pack**: a mod of their own, slug
`blog-based-posts`, whose logic answers the collect `published` from files built into it.

- Writer side: `site` answers the pack's whole folder: `mod.toml` (name `<name>'s posts`),
  `wit/world.wit` (`package mods:blog-based-posts@1.0.<t>;` and `world blog-based-posts { export
  mods:blog-based/published@0.2.0; }`, where t is the number of published versions in all, which
  only grows), `logic/Cargo.toml`, `logic/src/lib.rs` (fixed code plus one `include_str!` line per
  file), `logic/site/blog-based/` (4.2) and one contract test. The writer's agent writes them to an
  empty folder, runs `watane-dev add --release <the blog-based release the writer runs>` (which
  writes `deps.json`), `watane-dev test --json` and `watane-dev publish --json`; the writer confirms
  the release in the watane app. A `site` with no new version gives the same t, and the publish
  refuses it as an existing version, so nothing changes.
- Follower side: the follower installs the pack in watane from the writer's address and approves its
  grant (6); watane follows and verifies the writer's channel and updates the pack. blog-based
  never installs it: it answers `waiting` until a pack answers `index` for that writer key.
  `refresh` collects `index`, keeps the entries of that writer, and collects `text` for up to 8
  versions not kept yet; a pack answers only for its own writer key.
- A pack is a subscriber of blog-based's package: its `deps.json` pins the blog-based release it was
  built against; a follower's blog-based of another publisher binds after the follower picks it in
  watane's consent view (W26).

### 5.8 The GitHub Pages backend

Realises: F-PUB-1, F-PUB-5, F-FOLLOW-4, F-FOLLOW-8

- Writer side: `site` answers the files of 4.2 under `blog-based/`. The writer's agent, or the
  writer, writes them into a clone of the repository at the branch GitHub Pages serves and pushes with
  their own `git` or `gh` (watane W30). blog-based never runs git and holds no token.
- Follower side: `refresh` GETs the index, then up to 8 texts not kept yet, from
  `raw.githubusercontent.com` (4.2), the one host of the mod's network grant. A status other than 200,
  a body above 4 MiB or a reader rule that fails ends the read with the cause (`<writer>: <status or
  rule>`). A writer's Pages host (`<owner>.github.io` or their own domain) is never reached: watane
  grants hosts only from `mod.toml`, per release, by exact name (W2; host 6.8), so a host per writer
  cannot be granted; the raw host reads the same branch.
- `raw.githubusercontent.com` caches for some minutes: a new version reaches followers within
  minutes of the push (FUNCTIONAL, Quality).

### 5.9 Following

Realises: F-FOLLOW-*

- `follow` parses the address (4.2), refuses one of no form (F-FOLLOW-2), appends the writer id to
  `writers` once, and answers the writer; it reads nothing from the network.
- `refresh` reads the backend's index. For each published version that is not kept, it reads the
  text, checks its SHA-256 against the index, and keeps it with its hash; at most 8 texts in one call,
  so the call stays within watane's 10 s time limit; `remaining` says how many are left. The page
  and the agent call it until `remaining` is 0.
- A kept version is never rewritten. When an index's `sha256` for a kept version differs from the
  kept hash, the version is added to `changed` and its kept text stays (F-FOLLOW-7).
- A read that fails records the cause in `error` and changes nothing else (F-FOLLOW-8); a read that
  succeeds clears it. `writers` lists each writer's kept posts from `writer/<k>` (F-FOLLOW-5).
- `read` answers a kept version with its title (5.2) and `changed`; there is no call that writes a
  followed post (F-FOLLOW-9).

### 5.10 The page: publishing and following

Realises: F-PUB-6, F-FOLLOW-3, F-FOLLOW-5, F-FOLLOW-6, F-FOLLOW-7, F-FOLLOW-8

The page shows the chosen backend and the address, a Publish action on a version, and the files of
`site` with what to do with them. A Following view takes an address, lists the writers with their
posts, reads a followed version read-only, shows `waiting`, `error` and `changed` in words, and calls
`refresh` until `remaining` is 0 when the follower asks for new posts. Every followed text and name
is set as text, never as HTML.

## 6. Security

Realises: – (V7; the person's machine holds the posts)

- Assets: the posts and their versions, in the mod's private state; the versions kept from followed
  writers; the writer's unpublished versions, which never leave the machine through blog-based.
- Callers: the page, the person's agent through the host's MCP tools, and post packs, which only
  answer blog-based's collect: no other mod is granted a call into blog-based.
- The page shows post text as text, so a post cannot run script in the page; this holds for followed
  posts and names too.
- This document names no security boundary yet (`factory/config.toml` `boundaries` is empty).

Grants, each approved by the participant in watane (watane section 3):

| Mod | Grant | Why |
|---|---|---|
| blog-based | `storage` | posts, settings and kept versions (4, 4.1) |
| blog-based | `http raw.githubusercontent.com` (new in 0.2.0) | reading GitHub writers (5.8); HTTPS only, that host only (host 6.8) |
| blog-based | none for `published` | an import of its own package is a collect it sends (W34) |
| post pack | `subscribe mods:blog-based/published from blog-based` | answering followers' collects (5.7); the pack has no storage and no network |

No grant writes to a backend: a channel release is signed by watane's `dist` after the writer's
confirmation (W13), and a GitHub push uses the writer's own git login (W30). No new watane grant kind
and no watane change is needed.

Not protected:
- any caller that can call the mod can write a new version of any post, publish any version and
  choose the backend (the page and the person's agent are the person's own). Nothing is ever
  overwritten or deleted, so an unwanted version leaves every earlier one readable; an unwanted
  publish only reaches a backend when the writer's own tools push the files.
- the network grant reaches every path of `raw.githubusercontent.com`, so blog-based can read any
  public repository there, and a changed build of it could send data out in request paths. This
  build builds URLs only from a followed address and ids and versions that passed 4.2's rules.
- a GitHub writer's published versions are not signed: whoever can push to the repository, or
  GitHub itself, can change or remove them. A follower keeps the first text and is told of a change
  (F-FOLLOW-7); a follower who first reads after the change sees only the changed text.
- a post pack's writer key is its own claim: a pack from any channel can answer as any writer, and
  blog-based cannot see which pack answered a collect (W34). The watane app shows the pack's real
  publisher at install; blog-based keeps the first text per version, so a second pack that claims a
  kept version only marks it changed.
- a post pack, or a GitHub repository, can answer much or slowly; the read then fails within the
  fuel and time limits and keeps what was kept.
- a follower's reads tell GitHub which writers the follower follows, and when.

## 7. Decisions

Realises: – (sections 3 to 5)

| Rule in force | Reason | Cost to undo |
|---|---|---|
| The title comes from the text; a post has no separate title field | a post has no schema (VB1) | low: a field can be added beside the text |
| Ids are `p<number>` from a counter in state | the logic has no randomness; local ids suffice until publishing | medium: published ids may need a writer qualifier, added beside it |
| The difference is computed in the logic, not the page | the agent gets the same difference as the page (F-AGENT-1) | low |
| Saving unchanged text makes no version | a version marks a change (V3) | low |
| No events to other mods yet | nobody subscribes until following exists | low: add a `changes` interface |
| A backend is a trait in the logic; the published format (4.2) is shared | the human asked for an abstraction over either backend; one format keeps followers' rules one | high: the format is public once a writer publishes |
| The own channel carries posts as releases of a post pack that answers a collect | watane's channel holds only release and listing statements and only `dist` signs (dist 4.1, W13); a collect needs no new grant kind (W34) | high: followers install packs; a watane statement for data would be a watane change |
| GitHub writers are read from `raw.githubusercontent.com`, not from their Pages host | watane grants hosts only from `mod.toml`, per release, by exact name (W2; host 6.8), so a host per writer cannot be granted; the raw URL is watane's own default base (W30) | medium: a writer on another host needs a host granted at run time, a watane change |
| The index carries each version's SHA-256 | a follower can tell a changed version without reading it again, and checks each text it reads | high: part of the format |
| Texts are `.txt` files | GitHub Pages renders `.md` files even without front matter | high: part of the format |
| A refresh keeps at most 8 texts per call | a call has 10 s for its HTTP too (watane host 6.2) | low |
| blog-based never installs a post pack; the follower does, in watane | an install from a mod needs the `Manage` grant, far more authority than reading posts | low: a request through `watane:host/manage` later |
| No unfollow yet | not needed to read; kept versions are what derived work cites (V4) | low |

## Not designed yet

Nothing in Requirements: every requirement above is designed. The items of FUNCTIONAL `## Later` are
designed by the slices that build them.
