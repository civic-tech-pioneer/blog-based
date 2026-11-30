# blog-based: technical specification

How blog-based realises `FUNCTIONAL.md` as a watane mod: a logic part in WebAssembly, a page, and
the host's state and agent tools. Sections cite requirement ids in their `Realises:` lines; code
cites these sections as `TECHNICAL <n>`.

Publishing and following (3.2, 4.1, 4.2, 5.5 to 5.10, and their rows in 6 and 7) are designed and
not built yet; the build slice that builds them follows this design. Watane's rules cited here are
watane's `spec/TECHNICAL.md` (W2, W13, W26, W30, W34, the grants of section 3 and the network grant
of host 6.8), watane's `dist/TECHNICAL.md` 4.1 to 4.3, `host/TECHNICAL.md` 6.2 (limits),
`dev/TECHNICAL.md` 6.3 (the build copy) and 10.4.1 (`publish --push`), and `pkg/TECHNICAL.md` 6.1
and 6.3 (what a package holds, and its size).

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

### 3.1 Posts

Realises: F-WRITE-*, F-VER-*, F-AGENT-1

In 0.1.0 the mod exports one interface, `posts`, and imports only `watane:host/state`; 3.2 adds to
it in 0.2.0:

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
  import wasi:http/outgoing-handler@0.2.x;   // version and WIT source: S220's spike (below)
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
    /// The writer's own watane channel, by its link `watane:<key>@<base>`; none before the
    /// channel's first release, which gives the key and the base (5.7).
    channel(option<string>),
    github(repository),
  }
  /// `address` is the writer's address (4.2), none until a backend is chosen and, for a
  /// channel, until its link is given.
  record settings { backend: option<backend>, name: string, address: option<string> }
  /// What `site` answers (5.11): the number of files that `archive` holds, the lowercase hex
  /// SHA-256 and the byte size of the archive it decodes to, and the steps that put the files on
  /// the backend, in order (5.7, 5.8). It carries no file content, so it stays small.
  record delivery { files: u32, archive-sha256: string, archive-bytes: u32, steps: list<string> }

  current: func() -> settings;
  /// Chooses the backend and the name followers see.
  choose: func(backend: backend, name: string) -> result<settings, string>;
  /// Publishes versions 1 to `version` of post `id`; answers the post's highest published version.
  publish: func(id: string, version: u32) -> result<summary, string>;
  /// What to do with the files for the chosen backend (5.7, 5.8, 5.11).
  site: func() -> result<delivery, string>;
  /// The same files as one archive (5.11), for a command or a download to write to disk; never
  /// meant for an agent's context.
  archive: func() -> result<string, string>;
}

/// The writers this person follows, and their posts as kept.
interface following {
  use posts.{summary, post};
  /// `id` is the writer id (4.2); `waiting`: a channel writer with no `writer/<k>/index` kept;
  /// `error`: why the last read of the backend failed, none after a read that succeeded.
  record writer { id: string, address: string, name: string, posts: list<summary>,
                  waiting: bool, error: option<string> }
  /// A kept version; `changed`: the backend's index has since given another SHA-256 for it
  /// (F-FOLLOW-7).
  record followed { post: post, changed: bool }
  /// `kept`: versions kept by this call; `remaining`: versions still to read;
  /// `error`: why the backend could not be read (also kept in `writer.error`).
  record progress { kept: u32, remaining: u32, error: option<string> }

  follow: func(address: string) -> result<writer, string>;
  writers: func() -> list<writer>;
  /// Reads the writer's backend and keeps a batch of new versions (5.9); call again while
  /// `remaining` > 0, `kept` > 0 and `error` is none.
  refresh: func(writer: string) -> result<progress, string>;
  read: func(writer: string, id: string, version: option<u32>) -> result<followed, string>;
}

/// The collect that post packs answer (5.7). blog-based imports it; each pack exports it.
interface published {
  /// One published version that a pack holds. `writer` is `watane:<key>`; `sha256` is lowercase hex.
  record entry { writer: string, name: string, id: string, version: u32, title: string,
                 sha256: string }
  /// The published versions of writer `writer` (`watane:<key>`): its pack's entries; an empty
  /// list from the others.
  index: func(writer: string) -> list<entry>;
  /// The writer key of each pack (`watane:<key>`): one from each pack.
  writers: func() -> list<string>;
  /// The text of one version: one text from the pack that holds it; an empty list from the others.
  text: func(writer: string, id: string, version: u32) -> list<string>;
}
```

Where the `wasi:http` WIT comes from is S220's wasi:http spike: watane-dev writes only
`wit/deps/watane-host/host.wit`, and AGENTS.md marks `wit/deps/` as watane-dev's, while pkg 4.1 packs
`wit/deps/<name>/*.wit` as checked in. The spike also settles whether a pack's `add --release R`
copies it; a pack imports no `wasi:http` itself.

Refusals, as the `err` string: `a backend is needed` (F-PUB-7), `no post <id>`,
`post <id> has no version <n>`, `nothing is published yet`, `a name needs 1 to 56 characters`,
`a name breaks watane's text rules: <rule>`, `the title of <id> version <n> breaks watane's text
rules: <rule>`, `<id> version <n> is above 4 MiB, which readers refuse`, `the index would be above
4 MiB or hold more than 10 000 posts, which readers refuse`, `the published files would be above
<C> bytes` (5.11),
`not a channel link: <why>`, `not a GitHub repository: <why>`, `blog-based follows watane:<key>@<base>#blog-based-posts, github:<owner>/<repo>[@<branch>] or https://github.com/<owner>/<repo>`
(F-FOLLOW-2), `not following <writer>`, `<writer> has no post <id>`,
`<writer>'s post <id> has no version <n>`. A backend that cannot be read is not a refusal:
`refresh` answers `ok` with the cause in `progress.error` and keeps it in `writer.error`, so the
cause is kept with the call's other writes (F-FOLLOW-8).

The MCP tools follow the rule above: `blog-based_publish_<fn>` (`blog-based_publish_current`,
`_choose`, `_publish`, `_site`, `_archive`) and `blog-based_following_<fn>`. An agent reads
`_site`; it never calls `_archive` through MCP, since its answer is the files themselves (5.11).

Names and titles follow watane's text rules (dist 4.1, the table "Text rules"), with no rule of
blog-based's own: a writer's name is checked by the `name` row, except that `choose` allows at most
56 characters so that the pack's mod name `<name>'s posts` stays within pkg 4.2's 64; a title by the
`reason` row (1 to 280 characters, the same refused characters). `publish` checks the title (5.2) of
each version it publishes; a reader checks the name and the titles of an index (4.2).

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
  The number is a u32 (at most 4 294 967 295), the bound that readers of 4.2 check.
- Version n of a post is written once and never rewritten or deleted.
- Later slices record sources by post id and version number, so both stay as they are; a followed
  post is named by its writer id (4.2) and its post id.

### 4.1 State of publishing and following

Realises: F-PUB-1, F-PUB-2, F-FOLLOW-4, F-FOLLOW-7, F-KEEP-1

| Key | Value |
|---|---|
| `publish/settings` | JSON `{"backend": {"channel": "<link>" \| null} \| {"github": {"owner", "repo", "branch"}}, "name": "<name>"}`; absent: no backend |
| `published/<id>` | JSON number: the highest published version of post `<id>`; it only grows |
| `writers` | JSON array of writer ids (4.2), in the order followed |
| `writer/<k>` | JSON `{"address", "name", "posts": [{"id", "latest", "title"}], "error": <text or null>, "changed": [["<id>", <n>], ...]}` for the k-th writer of `writers`, from 1; `title` is that of the latest kept version as kept; `error` names at most the first 10 skipped versions and counts the rest |
| `writer/<k>/index` | the last index read from the backend that passed 4.2's reader rules, as JSON; written only when it differs from the one kept |
| `writer/<k>/<id>/<n>` | the UTF-8 text of version n of the writer's post, as first kept; never rewritten |
| `writer/<k>/<id>/<n>/sha256` | the lowercase hex SHA-256 of that text |
| `writer/<k>/<id>/<n>/title` | the title the index gave that version when its text was first kept; never rewritten |

### 4.2 The published format and addresses

Realises: F-PUB-2, F-PUB-3, F-PUB-4, F-PUB-6, F-FOLLOW-1, F-FOLLOW-2

Both backends carry the same content, format 1. On GitHub it is the files below, in a folder
`blog-based/` at the root of the published branch. A post pack carries the same index and texts as
Rust data in `logic/src/site.rs` (5.7), because watane-dev's build copies only `wit/**`,
`logic/Cargo.toml` and `logic/src/**/*.rs` (dev 6.3).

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
- The text files end in `.txt` so that GitHub Pages serves them as they are: they have no front
  matter, so Jekyll copies them unchanged, while it renders `.md` files even without front matter.
- A reader ignores files it does not know. The GitHub `site` also writes `blog-based/.gitattributes`
  (`* -text -ident -filter -working-tree-encoding`), so that git never changes a text's bytes (5.8).
  Nothing is written outside `blog-based/`.
- A reader ignores fields it does not know; a later format that changes a meaning has another
  `format` number. A reader refuses: a `format` other than 1 (`<writer> publishes format <n>`), an
  id that is not `p` and a number from 1 to 4 294 967 295 (u32) without leading zeros, versions that
  are not 1 to n in order, a `sha256` that is not 64 lowercase hex, a name or a title that breaks
  watane's text rules (3.2), an `index.json` or a text above 4 MiB, and more than 10 000 posts. A
  writer never publishes what these rules refuse: `publish` refuses a text above 4 MiB, and
  `publish` and `site` refuse an index above 4 MiB or with more than 10 000 posts (5.6).
- A text whose SHA-256 is not its index's is not kept: the read skips it, names it in the error
  (`<writer>: <id> version <n> does not match its index`) and goes on to the next version; the
  version stays to be read.
- `writer` is the publisher's own claim; a follower of GitHub uses the address it followed instead.

Addresses (F-PUB-6, F-FOLLOW-1):

```abnf
address = channel / github / github-url
channel = "watane:" key "@" base "#blog-based-posts"   ; watane dist 4.2: a link to the writer's post pack
base    = <dist 4.2 base>                              ; the channel's base URL, as dist 4.2 defines it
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

- `choose` checks the backend (none, or a channel link of 4.2 without the `#` part, for a channel;
  a repository of 4.2's grammar for GitHub) and the name (3.2), and writes `publish/settings`.
  Changing the backend keeps every `published/<id>`: the next `site` carries all of them to the new
  backend.
- `publish(id, n)` refuses with no backend, an unknown post or version, a title of versions 1 to n
  that breaks watane's text rules (3.2), a text of versions 1 to n above 4 MiB, an index that would
  then be above 4 MiB or hold more than 10 000 posts (4.2), or published files that would then be
  above the cap C for the chosen backend (5.11); else it sets `published/<id>` to the larger of n
  and its value. It never lowers it (F-PUB-4).
- `site` refuses with no backend, with nothing published (except for a channel with no link yet,
  5.7), or when the index or the files break the bounds above (a changed backend or name can do
  that); else it answers the steps that put the files of the chosen backend there (5.7, 5.8), and
  `archive` the files (5.11), built only from versions 1 to `published/<id>` of each post
  (F-PUB-3). Equal state gives equal files and an equal archive.

### 5.7 The own channel backend

Realises: F-PUB-1, F-PUB-5, F-FOLLOW-3, F-FOLLOW-4

Watane's channel holds only signed statements about releases and listings (watane dist 4.1, 4.3),
and only `dist` signs, after the participant's confirmation (W13). So the writer's published
versions go into their channel as releases of a **post pack**: a mod of their own, slug
`blog-based-posts`, whose logic answers the collect `published` from data built into it.

A channel needs, besides blog-based: a coding agent with watane-dev, a web host for the channel's
site folder (by default a GitHub repository of the writer's, pushed with their own `gh` login by
`watane-dev publish --push`, dev 10.4.1), and the writer's confirmation of each release in the
watane app (F-PUB-5).

The pack's files, as `archive` holds them (5.11); every one is ASCII:
- `mod.toml`: `name = "<name>'s posts"` and `summary = "Published posts of <name>"`, each written as
  a TOML basic string with TOML's own escapes: `\"` for `"`, `\\` for `\`, `\uXXXX` for every
  control character (U+0000 to U+001F, U+007F) and every other non-ASCII character of the BMP, and
  `\UXXXXXXXX` above it; every other character as it is (so `O'Brien` stays `O'Brien`). The file
  holds only these two keys whatever the name. Not `escape_debug`: its `\'` and `\u{..}` are not
  TOML.
- `wit/world.wit`: `package mods:blog-based-posts@1.0.<t>;` and `world blog-based-posts { export
  mods:blog-based/published@0.2.0; }`, where t is the number of published versions in all, which
  only grows (0 for the first pack).
- `logic/Cargo.toml`, `logic/src/lib.rs` (fixed code that answers `index` and `text` from
  `site.rs`), and `logic/src/site.rs`: the writer key, the name and, per published version, its id,
  number, title, SHA-256 and text, each string written as a Rust string literal `"<s>"` of
  `str::escape_default`, so the file is ASCII only (non-ASCII becomes `\u{..}`, which no
  normalisation of any tool can touch), every text comes back byte for byte (`"#`, `"###`, `\r`
  and any other character included), and the build reads no file outside `logic/src/` (dev 6.3).
  `index(writer)` answers the entries for its own key and `[]` for any other; `writers` answers
  `["watane:<key>"]`, or `[]` before the key is known.
- `tests/published.json`, written with serde_json: one contract test with a step
  `{"deliver": "published.index", "args": {"writer": "watane:<key>"}, "returns": [<the entries>]}`
  (`"returns": []` for 1.0.0, whose `writer` may hold any value, since the key is not known yet). In a pack `published` is a subscription, and a contract test's `call`
  reaches only the mod's own exports (dev 8.1), so it delivers.

The writer's steps, in order; `site` answers them as `steps`, with the ReleaseRef, the archive's
SHA-256 and the commands filled in; the agent chooses the folder:
1. `choose(channel(none), <name>)`. `site` then answers the first pack: version `1.0.0`, with no
   versions in it, since the writer key is not known yet; it needs nothing published.
2. The writer's agent writes the files to an empty folder of its choice by the commands of 5.11
   (never by retyping them), which check every file's SHA-256, and runs there
   `watane-dev add --release <R> --json` (which writes `deps.json`), `watane-dev test --json` and
   `watane-dev publish --push --no-source --json`; the writer confirms the release in the watane
   app. `R` is the ReleaseRef of the blog-based release that first defines `published@0.2.0`: a mod
   cannot read its own release, so it is a constant of the logic, set when that release is
   published (S220). `--no-source` pushes no source repository: the pack's only source is the
   published texts, which its package already holds.
3. The publish result gives the writer key, in `release` (`<key>/blog-based-posts@1.0.0`), and the
   base: from `link` when it is not null, else from `push.site.raw`, so that a web host other than
   GitHub works too. When `link` is null, the writer sets the site URL in the watane app to
   `raw` and the agent runs the publish again (dev 10.4.1). That rerun ends with
   `publish.version_exists`, as expected; the agent reads `result.link` from it and never raises
   the version, whatever its `next` says: a pack's version is always `site`'s. The agent then calls
   `choose(channel(some("watane:<key>@<base>")), <name>)`; now blog-based shows the address
   (F-PUB-6).
4. After each later `publish`, `site` answers the pack at version `1.0.<t>` with every published
   version, and the agent writes the files over the earlier ones in the same folder, by the same
   commands, and runs the same `test` and `publish` commands. A `site` with no new version gives the same t, and the
   publish refuses it as an existing version, so nothing changes. A name change alone gives the
   same t, so followers see it only with the next published version.

Limits: with `--no-source` the package holds only `mod.toml`, `deps.json`, the WIT files and
`logic.wasm` (pkg 6.1), far from pkg 6.3's 4096 files. The texts live in `logic.wasm`, which is at
most 64 MiB (pkg 4.9), and in the pack's memory, which is at most 64 MiB (host 6.2). The cap C of
5.11 on blog-based's own answer is far below both, so it bounds the pack too; a pack's answers to
`index(writer)` are bounded by 4.2's 4 MiB index. A writer with more publishes on GitHub Pages.

Each `publish --push` adds a whole pack, every published text included, to the channel's site
repository (dist 4.3 keeps each `packages/<id>`), so that repository grows with the number of
publishes times the published texts. GitHub recommends repositories below 1 GB and refuses files
above 100 MiB; a writer who publishes often publishes several versions at once.

- Follower side: the follower installs the pack in watane from the writer's address and approves its
  grant (6); watane follows and verifies the writer's channel and updates the pack. It reads a
  followed channel at start, every 10 minutes and on request, and updates the pack without a
  question when the update asks no new grant (watane dist and app), so a new version reaches a
  follower within about 10 minutes of the confirmed release. blog-based never installs the pack: it
  answers `waiting` until a pack answers `index` for that writer key. While none does, `refresh`
  collects `writers` and answers the cause in `progress.error`: `no post pack answers for
  watane:<key>; install it in watane from <address> (installed packs answer for: <keys, or none>)`,
  so a wrong key is named.
- `refresh` collects `index(writer)` and keeps the entries of that writer key; the argument means
  one refresh holds one writer's entries, not every installed pack's index. Entries are merged per
  (id, version); two entries of one version with different `sha256` are a conflict: that version is
  not kept and is named in the error, the read goes on. The merged entries then pass 4.2's reader
  rules as one index (its JSON at most 4 MiB, at most 10 000 posts, versions 1 to n, ids, hashes,
  name and titles), or the read ends with the cause, as on GitHub. It then collects `text` for the
  versions of its batch (5.9) not kept yet and keeps, of the answers, the first whose SHA-256
  matches the entry; a pack answers only for its own writer key.
- A pack is a subscriber of blog-based's package: its `deps.json` pins the blog-based release it was
  built against; a follower's blog-based of another publisher binds after the follower picks it in
  watane's consent view (W26).

### 5.8 The GitHub Pages backend

Realises: F-PUB-1, F-PUB-5, F-FOLLOW-4, F-FOLLOW-8

- Writer side: `archive` holds the files of 4.2 under `blog-based/` and `blog-based/.gitattributes`
  (`* -text -ident -filter -working-tree-encoding`), and nothing outside `blog-based/`; `site` answers as `steps`: write them by the commands of 5.11 into a
  clone of `<owner>/<repo>` at branch `<branch>`, with `blog-based/` at the branch's root whatever
  folder GitHub Pages serves, commit, and push with your own `git` or `gh` (watane W30); the
  repository must be public. The writer's agent, or the writer, does it. blog-based never runs git
  and holds no token. The `.gitattributes` keeps `core.autocrlf`, `ident`, filters and encodings
  from changing a text on commit. After the commit, the steps compare each committed blob with
  `SHA256SUMS`, which catches every other cause (`.git/info/attributes`, `core.attributesFile`):
  ```sh
  mkdir "$t/c" && cut -c67- "$t/blog-based/SHA256SUMS" | while read -r p; do mkdir -p "$t/c/${p%/*}" \
    && git cat-file -p "HEAD:$p" > "$t/c/$p" || exit 1; done && (cd "$t/c" && $sum -c --quiet ../blog-based/SHA256SUMS)
  ```
- Follower side: `refresh` GETs the index, then the texts of its batch (5.9) not kept yet, from
  `raw.githubusercontent.com` (4.2), the one host of the mod's network grant. A status other than 200
  for the index, an index above 4 MiB or a reader rule of the index that fails ends the read with the
  cause (`<writer>: <status or rule>`); a 404 for the index reads `<writer>: no blog-based/index.json
  on branch <branch> (is the repository public and pushed?)`. A text that fails is skipped and named,
  as in 4.2. A writer's Pages host (`<owner>.github.io` or their own domain) is never reached: watane
  grants hosts only from `mod.toml`, per release, by exact name (W2; host 6.8), so a host per writer
  cannot be granted; the raw host reads the same branch.
- `raw.githubusercontent.com` caches for some minutes: a new version reaches a follower who asks
  within minutes of the push (FUNCTIONAL, Quality).

### 5.9 Following

Realises: F-FOLLOW-*

- `follow` parses the address (4.2), refuses one of no form (F-FOLLOW-2), appends the writer id to
  `writers` once, and answers the writer; it reads nothing from the network. Until the first read,
  the writer's `name` is its address.
- `refresh` reads the backend's index. For each published version that is not kept, in the index's
  order, it reads the text, checks its SHA-256 against the index, and keeps it with its hash. One
  call keeps a batch: at most 8 texts, so the call stays within watane's 10 s time limit, and at
  most 14 MiB written in all, counted: the index when it changed (at most 4 MiB), `writer/<k>` (at
  most 5 MiB: its posts and titles come from the index, and `changed` and the bounded `error` add at
  most 1 MiB), and the texts with their hashes and titles; so it stays under watane's 16 MiB
  `call_write_bytes` (host 6.2) with a margin. The first text is always kept, since one text, the
  index and `writer/<k>` are at most 13 MiB. Four texts of 4 MiB thus take at least two calls. A text that does not match its index is skipped and named in `error`, and the
  batch goes on with the next version (4.2). `remaining` counts the versions not kept and not
  tried in this call. The page and the agent call `refresh` while `remaining` > 0, `kept` > 0 and
  `error` is none; so a bad text stops the loop with its cause instead of repeating it.
- A kept version is never rewritten. When an index's `sha256` for a kept version differs from the
  kept hash, the version is added to `changed` and its kept text stays (F-FOLLOW-7). A text changed
  on the backend while its index still gives the kept hash is not seen (6, Not protected).
- A read that fails records the cause in `error` and changes nothing else (F-FOLLOW-8); a read that
  succeeds with nothing skipped clears it. `writers` lists each writer's kept posts from
  `writer/<k>` (F-FOLLOW-5), each with the kept title of its latest kept version.
- `read` answers a kept version with its kept title (`writer/<k>/<id>/<n>/title`, the index's
  title when the text was first kept) and `changed`. A later index cannot retitle a kept version;
  there is no call that writes a followed post (F-FOLLOW-9).

### 5.10 The page: publishing and following

Realises: F-PUB-6, F-FOLLOW-3, F-FOLLOW-5, F-FOLLOW-6, F-FOLLOW-7, F-FOLLOW-8

The page shows the chosen backend and the address (`publish.current`), and a Publish action on a
version. From `site` it shows the `steps` in order as one instruction to give the writer's coding
agent; the instruction holds no file content, only the commands of 5.11 that fetch and check the
files. A Download action saves `archive`, decoded, as `blog-based-site.tar`, the name the steps check, for a writer who pushes by hand or whose agent cannot reach the host; the steps
then start from that file. No file content is offered to copy: a clipboard can change line ends. A
Following view takes an address, lists the writers with their posts, reads a followed version
read-only, shows `waiting`, `error` and `changed` in words, and, when the follower asks for new
posts, calls `refresh` while `remaining` > 0, `kept` > 0 and `error` is none (5.9). Every followed
text, name and title is set as text, never as HTML.

### 5.11 Delivering the files

Realises: F-PUB-4, F-PUB-5, F-AGENT-4

The published files reach the writer's folder byte for byte at any size up to the cap, without their
content passing through an agent's context or a clipboard: an agent's tool results are truncated,
an agent that retypes a file can change white space or Unicode normalisation, and a clipboard can
change line ends. Any of these would make a follower skip the version for good (5.9).

- `archive` answers `blog-based-archive:` and then, in base64 (RFC 4648, with padding), one POSIX
  ustar archive of regular files only (no directory entries): the files of the chosen backend (5.7,
  5.8) in a fixed order, then `blog-based/SHA256SUMS`, one line `<lowercase hex SHA-256>  <path>`
  per file in the `shasum -a 256 -c` format, listing exactly the other files. The prefix and
  the base64 alphabet contain no character that JSON escapes, so the archive can be cut out of any
  JSON answer by its prefix alone.
- `site` answers the number of files, the SHA-256 and the byte size of the decoded archive, and the
  steps. The steps fetch and write the files by commands, in this shape (S220 fixes the endpoint, by
  a spike on both the preview and the installed app: the host's MCP endpoint with the agent's own
  token, or the page's `/call`):
  ```sh
  { command -v shasum >/dev/null && sum="shasum -a 256" || sum=sha256sum; } &&
  curl -s <endpoint and the call of publish.archive> \
    | grep -o 'blog-based-archive:[A-Za-z0-9+/=]*' | cut -d: -f2 | base64 -d > blog-based-site.tar &&
  echo "<archive-sha256>  blog-based-site.tar" | $sum -c --quiet &&
  test -z "$(tar -tvf blog-based-site.tar | grep -v '^-')" &&
  test -z "$(tar -tf blog-based-site.tar | grep -vxE '<the backend's expected paths>')" &&
  t=$(mktemp -d) && tar -xf blog-based-site.tar -C "$t" &&
  (cd "$t" && $sum -c --quiet blog-based/SHA256SUMS && test "$(cut -c67- blog-based/SHA256SUMS | sort)" \
    = "$(find . -type f ! -path ./blog-based/SHA256SUMS | cut -c3- | sort)" \
    && cut -c67- blog-based/SHA256SUMS | tar -cf - -T -) | tar -xf - -C <absolute folder>
  ```
  The commands are joined with `&&`, so a failed check stops them; the archive is listed first and
  refused unless it holds only regular files under the backend's expected paths, then extracted into
  a fresh temporary folder, and only the files `SHA256SUMS` lists, exactly the extracted ones, move
  into place after both checks pass. A failed check names the file that does not match; the writer
  runs the steps again (a `publish` between `site` and `archive` also fails the first check).
  `sha256sum` stands in where `shasum` is missing (minimal Fedora, RHEL, Alpine); S220's CI runs
  the steps on macOS and Linux.
- The writer who pushes by hand starts from the page's Download (5.10) with the same two checks.
- C, the cap on what `site` delivers, is one byte size of `archive`'s answer, for both backends; a
  channel's `site.rs` grows by escaping (up to 5 times for control characters, 1 to 3 times for
  prose), and the archive's base64 by a third. S220 sets C as a constant of the logic by measuring
  `archive` under host 6.2's memory, fuel and time limits, at the largest answer that holds with a
  margin; it is likely 8 to 16 MiB. `publish` and `site` refuse above it (5.6).
- Red tests for S220: `regress_S219_site_rs_ascii` (unit test of the channel `site`: every byte of
  the generated `site.rs` is ASCII for a text with `é`, U+0301 and U+202E, and it reads back as the
  same bytes), and `regress_S219_archive_roundtrip` (acceptance: a `site` of 200 KB of texts, written
  by its steps on the preview, gives files whose SHA-256 each match `SHA256SUMS` and the index, and
  the GitHub `.gitattributes` keeps a CRLF text unchanged through a commit with
  `core.autocrlf=true`, and a text through a commit with `*.txt ident` in the root `.gitattributes`).

## 6. Security

Realises: – (V7; the person's machine holds the posts)

- Assets: the posts and their versions, in the mod's private state; the versions kept from followed
  writers; the writer's unpublished versions, which never leave the machine through blog-based.
- Callers: the page, the person's agent through the host's MCP tools, and post packs, which only
  answer blog-based's collect. blog-based asks no other mod to call it; a mod that the participant
  grants a call into it is a caller like the page (Not protected, below).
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
confirmation (W13), and a GitHub push uses the writer's own git login (W30). The channel's steps
(5.7) publish with `--no-source`: `publish --push` then pushes only the channel's site folder, whose
packages hold the published versions and nothing else; without it, it would also push the pack's
source, the same published texts, to a repository `<owner>/blog-based-posts` (dev 10.4.1). No new
watane grant kind and no watane change is needed.

Not protected:
- any caller that can call the mod can write a new version of any post, publish any version and
  choose the backend (the page and the person's agent are the person's own). Nothing is ever
  overwritten or deleted, so an unwanted version leaves every earlier one readable; an unwanted
  publish only reaches a backend when the writer's own tools push the files. Two such callers are
  named: followed text can carry prompt injection that drives the person's agent to publish and push
  unpublished versions, and another mod granted `call mods:blog-based/publish` can do the same.
- the network grant reaches every path of `raw.githubusercontent.com`, so blog-based can read any
  public repository there, and a changed build of it could send data out in request paths. This
  build builds URLs only from a followed address and ids and versions that passed 4.2's rules.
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
  the expected paths, and `SHA256SUMS` must list exactly the extracted files (review S219 R3.1).
- the archive's SHA-256 comes from the same mod (`site`): the first check proves transport
  integrity and that no publish came in between, not that the archive is authentic (review S219
  R3.2).
- a post pack, or a GitHub repository, can answer much or slowly; the read then fails within the
  fuel and time limits and keeps what was kept.
- a followed writer, or a pack claiming one, can fill the follower's 256 MiB `quota_bytes` (host
  6.2) with about 64 versions of 4 MiB. After that, the follower's own `posts.write` fails, and there
  is no unfollow (FUNCTIONAL Later). This needs a writer the follower chose to follow; its fix
  (unfollow, a per-writer cap) is Later work.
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
| A refresh keeps at most 8 texts and 14 MiB of writes per call, the index and `writer/<k>` counted, at least one text | a call has 10 s for its HTTP too, and writes at most 16 MiB (`call_write_bytes`, watane host 6.2) | low |
| A post pack carries its texts as ASCII Rust string data (`escape_default`) in `logic/src/site.rs`, published with `--no-source` | watane-dev builds only `wit/**`, `logic/Cargo.toml` and `logic/src/**/*.rs` (dev 6.3); ASCII cannot be renormalised on its way to disk | medium: a data file in packages would be a watane change (dev 6.3, pkg 6.1) |
| The files reach disk as one base64 ustar archive with `SHA256SUMS`, by commands, never through an agent's context or a clipboard; `site` answers only the steps and the archive's SHA-256 | MCP results are truncated, an agent can rewrite text, a clipboard can change line ends; a mismatched text is skipped by followers for good (review S219 F2.1) | low: the delivery is not part of the published format |
| One cap C on `archive`'s answer in bytes, for both backends, measured by S220 | `site` runs in 64 MiB of memory and within the fuel and time limits (host 6.2), and escaping grows a channel's texts | low |
| The writer refuses what readers refuse (a text or index above 4 MiB, more than 10 000 posts) | a published version that readers refuse is never seen, and the format is public from the first pack | high: part of the format |
| `published.index` takes the writer key, and `writers` lists the packs' keys | one refresh then holds one writer's entries, not every installed pack's whole index within one call's memory and fuel | high: the collect is public once packs export it |
| A kept version keeps the index's title of its first keep | a later index cannot retitle a version whose hash, and so `changed`, stays the same | low |
| Followed names and titles use watane's text rules (dist 4.1) | the follower's page shows text another person wrote; one rule with watane's own | low |
| blog-based never installs a post pack; the follower does, in watane | an install from a mod needs the `Manage` grant, far more authority than reading posts | low: a request through `watane:host/manage` later |
| No unfollow yet | not needed to read; kept versions are what derived work cites (V4) | low |

## Not designed yet

Nothing in Requirements: every requirement above is designed. The items of FUNCTIONAL `## Later` are
designed by the slices that build them.
