# blog-based sharing: technical specification

How the sharing capability realises its FUNCTIONAL: the `publish`, `following` and `published`
interfaces, the published format, the two backends, publishing, following and delivering the files.
Its sections are numbered in blog-based's one numbering (the index, section 2).

Publishing to GitHub Pages and following GitHub writers run as described here (3.2, 4.1, 4.2, 5.5,
5.6, 5.8 to 5.11). The own channel backend (5.7: post packs and the `published` collect) is designed
but does not run: `site` and `archive` refuse a channel backend with `publishing to a watane
channel comes in a later version of blog-based`, and `refresh` of a channel writer answers
`following a watane channel comes in a later version of blog-based` in `progress.error`.

## 3.2 Publishing and following

Realises: F-PUB-*, F-FOLLOW-*, F-AGENT-4

The package version is `0.3.0`. The mod imports `watane:host/state@0.2.0`, and `wasi:http/client@0.3.0` and
`wasi:http/types@0.3.0`. `mod.toml` grants only `[http] hosts = ["raw.githubusercontent.com"]`.
`refresh` awaits each HTTP answer before returning; it leaves no background read or durable
request. The world:

```wit
world blog-based {
  import watane:host/state@0.2.0;
  import wasi:http/client@0.3.0;
  import wasi:http/types@0.3.0;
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
  /// Reads the writer's backend and answers after the read ends (5.9).
  refresh: async func(writer: string) -> result<progress, string>;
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

Watane 0.2.0 links `wasi:http@0.3` under the exact host grant. The channel collect `published` is
defined for a pack, but cannot be imported by this async mod: 0.2.0 refuses own event and collect
outlets in an async world. A pack imports no network interface.

Refusals, as the `err` string: `a backend is needed` (F-PUB-7), `no post <id>`,
`post <id> has no version <n>`, `nothing is published yet`, `a name needs 1 to 56 characters`,
`a name breaks watane's text rules: <rule>`, `the title of <id> version <n> breaks watane's text
rules: <rule>`, `<id> version <n> is above 1 MiB, which readers refuse`, `the index would be above
1 MiB or hold more than 10 000 posts, which readers refuse`, `the published files would be above
<C> bytes` (5.11),
`not a channel link: <why>`, `not a GitHub repository: <why>`, `publishing to a watane channel
comes in a later version of blog-based` (the channel backend of 5.7 does not run), `blog-based follows watane:<key>@<base>#blog-based-posts, github:<owner>/<repo>[@<branch>] or https://github.com/<owner>/<repo>`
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

## 4.1 State of publishing and following

Realises: F-PUB-1, F-PUB-2, F-FOLLOW-4, F-FOLLOW-7, F-KEEP-1

| Key | Value |
|---|---|
| `publish/settings` | JSON `{"backend": {"channel": "<link>" \| null} \| {"github": {"owner", "repo", "branch"}}, "name": "<name>"}`; absent: no backend |
| `published/<id>` | JSON number: the highest published version of post `<id>`; it only grows |
| `writers` | JSON array of writer ids (4.2), in the order followed |
| `writer/<k>` | JSON `{"address", "name", "posts": [{"id", "latest", "title"}], "error": <text or null>, "changed": [["<id>", <n>], ...]}` for the k-th writer of `writers`, from 1; `title` is that of the latest kept version as kept; `error` names at most the first 10 skipped versions and counts the rest, and holds at most 300 characters (cut with `…`) |
| `writer/<k>/index` | the last index read from the backend that passed 4.2's reader rules, as JSON; written only when it differs from the one kept |
| `writer/<k>/<id>/<n>` | the UTF-8 text of version n of the writer's post, as first kept; never rewritten |
| `writer/<k>/<id>/<n>/sha256` | the lowercase hex SHA-256 of that text |
| `writer/<k>/<id>/<n>/title` | the title the index gave that version when its text was first kept; never rewritten |

No in-flight read is stored. A cancelled call or restart ends its task and discards uncommitted
state; the next `refresh` starts a fresh read (F-KEEP-1). Keys `read/<k>` and `stream/<s>`, which
older versions wrote, are ignored and never written.

## 4.2 The published format and addresses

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
- GitHub Pages renders a `.txt` file that starts with front matter (`---` on its first line); a
  follower reads `raw.githubusercontent.com`, which serves the committed bytes, so followers get every
  text byte for byte; only the Pages view of such a text differs (6, Not protected).
- A reader ignores files it does not know. The GitHub `site` also writes `blog-based/.gitattributes`
  (`* -text -ident -filter -working-tree-encoding`), so that git never changes a text's bytes (5.8).
  Nothing is written outside `blog-based/`.
- A reader ignores fields it does not know; a later format that changes a meaning has another
  `format` number. A reader refuses: a `format` other than 1 (`<writer> publishes format <n>`), an
  id that is not `p` and a number from 1 to 4 294 967 295 (u32) without leading zeros, an id that
  appears twice (`post <id> appears twice`), versions that
  are not 1 to n in order, a `sha256` that is not 64 lowercase hex, a name or a title that breaks
  watane's text rules (3.2), an `index.json` or a text above 1 MiB, and more than 10 000 posts. A
  writer never publishes what these rules refuse: `publish` refuses a text above 1 MiB, and
  `publish` and `site` refuse an index above 1 MiB or with more than 10 000 posts (5.6).
  There is no separate per-post version count bound: the index byte cap and valid u32 versions
  are the effective limits.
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
The branch grammar accepts a dot path segment such as `a/./b`; that segment is not
canonicalized before the raw URL is made.

- The writer id: `github:<owner>/<repo>@<branch>` with owner and repo in lowercase (GitHub names
  ignore case), or `watane:<key>`; the base of a channel link is where to read, not who (watane dist
  4.2), so it is not part of the id. Following an address whose writer id is followed already
  answers that writer.
- A writer's address: for GitHub, `github:<owner>/<repo>@<branch>`; for a channel, the writer's
  channel link with `#blog-based-posts`.
- URLs are built only from a parsed address and ids and versions that passed the reader rules:
  `https://raw.githubusercontent.com/<owner>/<repo>/<branch>/blog-based/index.json` and
  `.../blog-based/posts/<id>/<n>.txt`.

## 5.5 Backends

Realises: F-PUB-1, F-FOLLOW-1

The backend is the one thing that differs between a GitHub writer and a channel writer; the format
of 4.2, the reader rules, keeping and `changed` are shared and do not know which backend they serve:

- Writer side (`publish.rs`): the stored backend (`publish/settings`) chooses the files and the
  steps of `site` and `archive`; the index and the texts come from one shared function (`collect`).
- Follower side (`follow.rs`): the writer id names the backend; only the way the bytes of the
  index and the texts arrive differs. GitHub's arrive as awaited HTTP answers (5.8); a channel's
  needs another design (5.7), because 0.2.0 refuses an own collect import in an async mod. GitHub's
  path validates the index before keeping, and `keep` writes a version once, never rewriting it.

A new backend is a new `backend` case, a new address form, its files in `publish.rs` and its way of
fetching in `follow.rs`; a backend never writes anywhere itself (F-PUB-5). The writer id says which
backend a followed writer uses: a follower finds it from the address alone. A Rust trait over the
fetching waits for the second backend: GitHub's fetch is asynchronous, while channel following
needs a compatible design (5.7), so one trait would fit only one of them today.

## 5.6 Publishing

Realises: F-PUB-1, F-PUB-2, F-PUB-3, F-PUB-4, F-PUB-6, F-PUB-7

- `choose` checks the backend (none, or a channel link of 4.2 without the `#` part, for a channel;
  a repository of 4.2's grammar for GitHub) and the name (3.2), and writes `publish/settings`.
  Changing the backend keeps every `published/<id>`: the next `site` carries all of them to the new
  backend.
- `publish(id, n)` refuses with no backend, an unknown post or version, a title of versions 1 to n
  that breaks watane's text rules (3.2), a text of versions 1 to n above 1 MiB, an index that would
  then be above 1 MiB or hold more than 10 000 posts (4.2), or published files that would then be
  above the cap C for the chosen backend (5.11); else it sets `published/<id>` to the larger of n
  and its value. It never lowers it (F-PUB-4).
- `site` refuses with no backend, with nothing published (except for a channel with no link yet,
  5.7), or when the index or the files break the bounds above (a changed backend or name can do
  that); else it answers the steps that put the files of the chosen backend there (5.7, 5.8), and
  `archive` the files (5.11), built only from versions 1 to `published/<id>` of each post
  (F-PUB-3). Equal state gives equal files and an equal archive.

## 5.7 The own channel backend

Realises: F-PUB-1, F-PUB-5, F-FOLLOW-3, F-FOLLOW-4

This backend does not run: blog-based refuses it (3.2). The follower side of the design below,
based on a collect, does not fit an async mod: watane 0.2.0 refuses an own collect import in an
async mod (3.2), so blog-based keeps the `published` interface definition for packs but does not
import or call it. The follower side needs another design (Not designed yet).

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
  mods:blog-based/published@0.3.0; }`, where t is the number of published versions in all, which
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
   app. `R` is the ReleaseRef of the blog-based release that first defines `published@0.3.0`: a mod
   cannot read its own release, so it is a constant of the logic, set when that release is
   published. `--no-source` pushes no source repository: the pack's only source is the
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
`index(writer)` are bounded by 4.2's 1 MiB index. A writer with more publishes on GitHub Pages.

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
  rules as one index (its JSON at most 1 MiB, at most 10 000 posts, versions 1 to n, ids, hashes,
  name and titles), or the read ends with the cause, as on GitHub. It then collects `text` for the
  versions of its batch (5.9) not kept yet and keeps, of the answers, the first whose SHA-256
  matches the entry; a pack answers only for its own writer key.
- A pack is a subscriber of blog-based's package: its `deps.json` pins the blog-based release it was
  built against; a follower's blog-based of another publisher binds after the follower picks it in
  watane's consent view (W26).

## 5.8 The GitHub Pages backend

Realises: F-PUB-1, F-PUB-5, F-FOLLOW-4, F-FOLLOW-8

- Writer side: `archive` holds the files of 4.2 under `blog-based/` and `blog-based/.gitattributes`
  (`* -text -ident -filter -working-tree-encoding`), and nothing outside `blog-based/`; `site` answers as `steps`: write them by the commands of 5.11 into a
  clone of `<owner>/<repo>` at branch `<branch>`, with `blog-based/` at the branch's root whatever
  folder GitHub Pages serves, commit, and push with your own `git` or `gh` (watane W30); the
  repository must be public. The writer's agent, or the writer, does it. blog-based never runs git
  and holds no token. The `.gitattributes` keeps `core.autocrlf`, `ident`, filters and encodings
  from changing a text on commit. After the commit, step 4 compares each committed blob
  with `SHA256SUMS` (5.11) before the push, which catches every other cause
  (`.git/info/attributes`, `core.attributesFile`).
- Follower side: `refresh` GETs the index, then the texts not kept yet (5.9), from
  `raw.githubusercontent.com` (4.2), the one host of the mod's network grant, by awaited
  `wasi:http/client.send`. A host outside the grant is refused by the host. A status other than 200
  for the index (`<writer>: status <n>`), a failed response (`<writer>: the read failed: <cause>`),
  an index above 1 MiB (`<writer>: index.json is above 1 MiB`) or a reader
  rule of the index that fails ends the read with the cause; a 404 for the index reads `<writer>: no blog-based/index.json
  on branch <branch> (is the repository public and pushed?)`. A text that fails is skipped and named,
  as in 4.2. A writer's Pages host (`<owner>.github.io` or their own domain) is never reached: watane
  grants hosts only from `mod.toml`, per release, by exact name (W2; host 6.8), so a host per writer
  cannot be granted; the raw host reads the same branch.
- `raw.githubusercontent.com` caches for some minutes: a new version reaches a follower who asks
  within minutes of the push (FUNCTIONAL, Quality).
- Tests: the reader is tested offline with awaited HTTP fakes (including a body delivered in
  parts and a failed read) in `tests/following.json` and focused logic tests. The live read through
  `raw.githubusercontent.com` is `tests/journey/bob.sh`, on macOS in `delivery.yml`.

## 5.9 Following

Realises: F-FOLLOW-*

- `follow` parses the address (4.2), refuses one of no form (F-FOLLOW-2), appends the writer id to
  `writers` once, and answers the writer; it reads nothing from the network. Until the first read,
  the writer's `name` is its address.
- `refresh` awaits the index, validates it by 4.2's reader rules, then awaits each version it has
  not kept, in index order. Each answer is read with a 1 MiB cap; a text whose hash differs is
  skipped and named, and the read goes on. The call answers `progress` after all reads finish:
  `kept` counts newly kept versions, `remaining` counts versions still missing, and `error` names
  failed reads (at most 10 skipped versions, the rest counted) or is none. Every `error` kept for
  a writer holds at most 300 characters, cut with `…`, since a hostile
  index's rule or parse message can copy much of its text. It quotes no text of the
  index: a bad post id is named by its place (`post <n> of index.json has a bad id`), a `format`
  that is not a number is named so, and a parse message keeps no string value it would quote; and
  each character that watane's text rules refuse (a control or direction character, from a host's
  message too), and each line or paragraph separator, zero-width space or byte order mark, becomes
  U+FFFD. `writers` caps and filters a kept error again when it shows it, so
  one kept by an earlier build is shown so too. A failed HTTP read is
  named in words, never as debug text.
- The call keeps at most one response body in memory. It commits each accepted index and kept
  version with `state.commit` before awaiting the next request, so earlier accepted versions
  survive cancellation. An interrupted read leaves no in-flight marker and the next request can
  retry missing versions. `posts.write` and every other call reach the logic through the page's `/call` or
  MCP, whose bodies are at most 1 MiB (host 4), so a writer saves texts below 1 MiB; readers still
  accept texts up to 1 MiB (4.2). The page awaits the `refresh` promise; while pending it shows
  "Checking…", and on resolution re-reads writers. If the page closes, its local pending note
  ends with it; opening the page shows the kept data and another Check retries.
- A kept version is never rewritten. When an index's `sha256` for a kept version differs from the
  kept hash, the version is added to `changed` and its kept text stays (F-FOLLOW-7). A text changed
  on the backend while its index still gives the kept hash is not seen (6, Not protected).
- A read that fails records the cause in `error` and changes nothing else (F-FOLLOW-8); a read that
  succeeds with nothing skipped clears it. `writers` lists each writer's kept posts from
  `writer/<k>` (F-FOLLOW-5), each with the kept title of its latest kept version.
  Two simultaneous refreshes of one writer can both see a missing version and conflict in state;
  one may report a failed call while the other keeps the version.
- `read` answers a kept version with its kept title (`writer/<k>/<id>/<n>/title`, the index's
  title when the text was first kept) and `changed`. A later index cannot retitle a kept version;
  there is no call that writes a followed post (F-FOLLOW-9).

## 5.10 The page: publishing and following

Realises: F-PUB-6, F-FOLLOW-3, F-FOLLOW-5, F-FOLLOW-6, F-FOLLOW-7, F-FOLLOW-8

The page shows the chosen backend and the address (`publish.current`), and a Publish action on a
version. From `site` it shows the `steps` in order as one instruction to give the writer's coding
agent; the instruction holds no file content, only the commands of 5.11 that fetch and check the
files. A Download action saves `archive`, decoded, as `blog-based-site.tar`, the name the steps check, for a writer who pushes by hand or whose agent cannot reach the host; the steps
then start from that file. No file content is offered to copy: a clipboard can change line ends. A
Following view takes an address, lists the writers with their posts, reads a followed version
read-only, shows `waiting`, `error` and `changed` in words, and, when the follower asks for new
posts, awaits `refresh` and shows the writers again when each call settles (5.9). Every followed
text, name and title is set as text, never as HTML. A writer is shown by her address, in its own
element; the name is shown apart from it as her claim ("calls themselves “<name>”"), since a name can
imitate an address; a writer whose name is still its address (no read yet) or empty shows
no claim. The Check action says "No writers to check." with none followed,
or "Checking…" until its refresh promises settle; then "Could not check: …" (by address) for each writer
  with an `error`, whether its `refresh` or its read left it, or "Checked." (a writer whose
`refresh` errs, such as a channel writer, does not end the others' check),
and "<address>: <cause>" for each writer whose `refresh` call answered `err` or the host rejected.
A writer whose index lists many posts holds "Checking…" until its awaited refresh ends, so a hostile index
can delay the note for the other writers; this is availability only.
A second Check click while the first still runs is ignored. Kept posts appear as each `changed`
event arrives while the note remains “Checking…”. A failed `writers` read
after a refresh that recorded a writer error can still leave the final note as “Checked.”.

## 5.11 Delivering the files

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
  steps (`publish::steps`). Step 1 is prose: set `PAGE` to the mod's page origin (the preview's
  `result.pages[0].url` without its `/`, or the page's address in the app) and `DIR` to the clone;
  a writer who saved the page's Download sets `SITE_TAR` to that `blog-based-site.tar` instead of
  `PAGE`.
  Each later step is one line of prose, then one command to run as it is: 2, fetch, check and write
  the files; 3, `git add blog-based` and commit unless nothing changed; 4, compare the commit (5.8);
  5, push with the writer's own login.
- The endpoint is the page's `/call`, with `Origin: $PAGE`, the way AGENTS.md tells a
  maker's agent to call a mod: it needs no token, so none is on a command line, and it
  answers one JSON value, of which `grep -o ... | head -n 1` takes the one match. The MCP endpoint
  needs an `initialize` session and the agent's token first, and agents cut its tool results; it is
  not used. A `/call` request body is at most 1 MiB (host 4); its answer is not bounded by that.
- The command lines run under `sh`, `bash`, `zsh` or another POSIX shell; not under fish or csh,
  which do not parse `${VAR:-}`, `${VAR:?}` or `{ ...; }` (step 1 says so).
- Steps 2 and 4 are POSIX `sh` scripts run as `sh -c '<script>' sh "${PAGE:-}" "${DIR:?DIR is empty: set it to the clone}" "${SITE_TAR:-}"`
  (step 4: `sh "${DIR:?set DIR to the clone}"`), so an unset `DIR` stops before the script, and the agent's
  shell (zsh on macOS) never splits or expands them; they hold no single quote, and each
  is self-contained: it defines its own `sum` (`shasum -a 256`, or `sha256sum` where shasum is
  missing: minimal Fedora, RHEL, Alpine) and `b64d` (`base64 -d`, or `-D` on macOS before 13),
  and works in its own `mktemp -d` folder that a trap removes, so nothing is left in the clone. Step 2: `set -eu`; refuse an empty `DIR` or one that is not a folder; take
  `SITE_TAR` when it is given, or else refuse an empty `PAGE`, fetch `publish.archive` with
  `curl -sf` (`cannot reach the page at <PAGE>` when it fails) and decode; check the
  archive's SHA-256 against `site`'s; list it (`tar -tvf`) and refuse an empty listing, any member
  that is not a regular file and any path other than `blog-based/` `.gitattributes`, `index.json`,
  `SHA256SUMS` or `posts/p<n>/<n>.txt`; extract into the temporary folder; check every file against
  `SHA256SUMS` and that `SHA256SUMS` lists exactly the extracted files; refuse, before any write,
  when `$DIR/blog-based`, a folder under it on the way to a listed file, or a listed file is a link
  or exists as another kind (a file where a folder goes, or the reverse), since a link committed to
  the clone would make `cp` write outside it (B4); only then copy the listed
  files and `SHA256SUMS` into `$DIR/blog-based`. No check ends in a pipe into `tar`, and each writes
  its output to stderr. Step 4 runs before the push: it reads every file that the
  committed `SHA256SUMS` lists back from the commit with `git cat-file` (a listed path missing from
  the commit, e.g. git-ignored, is `<path> is not committed: do not push`; `SHA256SUMS` itself missing
  is `blog-based/SHA256SUMS is not committed: do not push`), checks them, and checks that
  the committed `SHA256SUMS` is the one written. Each refusal of step 4 is followed by `nothing was
  pushed; if step 3 made a commit, git -C "<DIR>" reset --soft HEAD~1 undoes it`.
  Step 2 checks the archive inside its temporary folder, so it prints `site.tar: OK` and no
  temporary path. A failed check says what does not match and stops;
  the writer runs the steps again (a `publish` between `site` and `archive` fails the first check;
  its message also says to download `blog-based-site.tar` again, since an older Download given as
  `SITE_TAR` wins over `PAGE`).
- The writer who pushes by hand starts from the page's Download (5.10): with `SITE_TAR` set to the
  saved `blog-based-site.tar`, step 2 runs the same SHA-256, listing, path, `SHA256SUMS` and link
  checks on that file and needs no `PAGE`.
- C, the cap on what `site` delivers, is one byte size of `archive`'s answer, for both backends:
  12 MiB (12 582 912 bytes), `publish::ARCHIVE_CAP`. Measured on a preview: 9 published
  versions just below 1 MiB give an answer of 12.3 MB in 0.32 s, within host 6.2's 64 MiB of memory (the
  call holds the texts, the archive and its base64, about 3.5 times the archive); the tenth `publish` is refused. A channel's `site.rs` grows by escaping (up to 5 times for
  control characters, 1 to 3 times for prose); it is measured against the same C.
  `publish` and `site` refuse above it (5.6).
- Tests: `regress_S219_archive_roundtrip` (`tests/delivery/run.sh`: about 200 KB of texts with CRLF
  lines, a text that starts with `---`, combining and direction characters, published on a preview
  and written by steps 2 to 4 under sh, zsh and bash into a repository with `core.autocrlf=true` and
  `*.txt ident` in its root `.gitattributes`; every committed file matches `SHA256SUMS`, the CRLF
  text keeps its CRs, nothing else is left; an oracle apart from the mod: each committed text equals
  the text the test wrote and each index `sha256` is its own hashlib SHA-256, the `---` text and a
  `$Id$` line included; a clone whose `.git/info/attributes` renormalises is refused by step 4, a
  changed Download by step 2; the steps' temporary folders are removed; a `base64` that only takes
  `-D` still works). `.github/workflows/delivery.yml` runs it on macOS
  against a preview, and on Linux and Alpine (busybox, no shasum) against recorded answers
  (`tests/delivery/serve.py`). `tests/delivery/regress_S222_step2_refuses.sh` (the Download as
  `SITE_TAR`, a changed Download, an empty `DIR` or `PAGE`, a page that cannot be reached, a link or
  a path of the wrong kind under `blog-based/`, the clone's `blog-based` itself a link) and
  `adv_S222_symlink_in_clone.sh` (B4; it fails unless step 2 refuses with its message) run step 2
  on the recorded answers, and `regress_S224_steps_refuse.sh` (step 4's "<path> is not committed:
  do not push", step 2's "download blog-based-site.tar again", step 4's unset `DIR`, step 2's `site.tar: OK` and step 4's undo line) runs steps 2
  to 4 there. CI runs `run.sh`, `regress_S222` and `regress_S224` under sh, zsh and bash on macOS,
  sh and bash on Linux, and sh on Alpine; `adv_S222` once on each (step 2 under `sh -c`). The unit
  test `steps_say_what_to_do` pins steps 1, 2 and 4's wording without a re-record;
  `regress_s224_recorded_site_is_steps` checks that the recorded `site` answer equals `steps()`, so
  Linux and Alpine never replay stale steps; its copy
  `logic/src/recorded_site.rs` (the build copies only `logic/`) is re-recorded with it by `run.sh`
  (`RECORD=`), and `run.sh` (`RECORDED=`) refuses a stale copy. The channel backend's ASCII
  `site.rs` (5.7) has no test, since that backend does not run.

## Needs

Realises: – (what sharing reads from posts)

- From posts: the versions of a post and the title of each (4, 5.2). `publish` and `site` read
  versions 1 to `published/<id>` of each post; sharing never writes a post's keys.

## Decisions

Realises: – (sections 3.2 to 5.11)

| Rule in force | Reason | Cost to undo |
|---|---|---|
| A backend is one case of the stored backend and of the writer id; the published format (4.2), the reader rules and keeping are shared (5.5); a Rust trait over the fetching waits for the second backend | the human asked for an abstraction over either backend; one format keeps followers' rules one | high: the format is public once a writer publishes |
| The own channel carries posts as releases of a post pack that answers a collect | watane's channel holds only release and listing statements and only `dist` signs (dist 4.1, W13); a collect needs no new grant kind (W34) | high: followers install packs; a watane statement for data would be a watane change |
| GitHub writers are read from `raw.githubusercontent.com`, not from their Pages host | watane grants hosts only from `mod.toml`, per release, by exact name (W2; host 6.8), so a host per writer cannot be granted; the raw URL is watane's own default base (W30) | medium: a writer on another host needs a host granted at run time, a watane change |
| The index carries each version's SHA-256 | a follower can tell a changed version without reading it again, and checks each text it reads | high: part of the format |
| Texts are `.txt` files | GitHub Pages renders `.md` files even without front matter | high: part of the format |
| The follower reads GitHub through awaited `wasi:http@0.3` | watane 0.2.0 links it under the exact `[http]` host grant | low: the transport stays behind `kv` |
| `refresh` answers after the read ends and commits each accepted version before the next await | the answer can report actual progress, and cancellation leaves no stale read marker | low |
| The steps fetch the archive from the page's `/call`, as `sh -c` scripts | no token on a command line, one JSON answer; any shell of the agent runs them the same | low |
| A post pack carries its texts as ASCII Rust string data (`escape_default`) in `logic/src/site.rs`, published with `--no-source` | watane-dev builds only `wit/**`, `logic/Cargo.toml` and `logic/src/**/*.rs` (dev 6.3); ASCII cannot be renormalised on its way to disk | medium: a data file in packages would be a watane change (dev 6.3, pkg 6.1) |
| The files reach disk as one base64 ustar archive with `SHA256SUMS`, by commands, never through an agent's context or a clipboard; `site` answers only the steps and the archive's SHA-256 | MCP results are truncated, an agent can rewrite text, a clipboard can change line ends; a mismatched text is skipped by followers for good | low: the delivery is not part of the published format |
| One cap C on `archive`'s answer in bytes, for both backends: 12 MiB, measured on a preview (5.11) | `site` runs in 64 MiB of memory (host 6.2), and escaping grows a channel's texts | low |
| The writer refuses what readers refuse (a text or index above 1 MiB, more than 10 000 posts) | a published version that readers refuse is never seen, and the format is public from the first pack | high: part of the format |
| `published.index` takes the writer key, and `writers` lists the packs' keys | one refresh then holds one writer's entries, not every installed pack's whole index within one call's memory | high: the collect is public once packs export it |
| A kept version keeps the index's title of its first keep | a later index cannot retitle a version whose hash, and so `changed`, stays the same | low |
| Followed names and titles use watane's text rules (dist 4.1) | the follower's page shows text another person wrote; one rule with watane's own | low |
| blog-based never installs a post pack; the follower does, in watane | an install from a mod needs the `Manage` grant, far more authority than reading posts | low: a request through `watane:host/manage` later |
| No unfollow | not needed to read; kept versions are what derived work cites (V4) | low |

## Not designed yet

- F-FOLLOW-3, F-FOLLOW-4 for a channel writer: the follower side of 5.7 rests on a collect that an
  async mod cannot import; the slice that builds the channel backend designs its follower side.

The items of FUNCTIONAL `## Later` are designed by the slices that build them.
