# blog-based: technical specification

How blog-based realises `FUNCTIONAL.md` as a watane mod: a logic part in WebAssembly, a page, and
the host's state and agent tools. Sections cite requirement ids in their `Realises:` lines; code
cites these sections as `TECHNICAL <n>`.

## 1. Constraints

Realises: – (the product is a watane mod; VB1, VB2)

- blog-based is one watane mod, slug `blog-based`. The package version in `wit/world.wit` is the
  mod's version.
- The logic part is Rust compiled to `wasm32-wasip2`, with only the crates `AGENTS.md` allows
  (serde, serde_json, wit-bindgen). It has no files, clock, randomness or network; each call runs in
  a fresh instance, and its writes become visible only when the call succeeds.
- The page is static files in `ui/`, with no inline script and nothing from another site.
- A post is stored as the text the writer gave, byte for byte; blog-based never parses its markdown.

## 2. Parts

Realises: – (1, the shape of a watane mod)

| Part | Reason to exist | Depends on |
|---|---|---|
| logic (`logic/`) | keeps posts and versions, names titles, computes differences | the host's `watane:host/state` |
| page (`ui/`) | lets the person write, read and compare | the host's `/watane.js` calls and event stream |
| host (watane) | runs the logic, serves the page, offers the calls to the person's agent as MCP tools, keeps the state | — |

The page and the agent reach the logic only through the calls of section 3; neither reads the state.
All rules about posts live in the logic, so the page and the agent get the same results (F-AGENT-1).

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
- Later slices record sources by post id and version number, so both stay as they are; a published
  post may qualify the id by its writer.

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

## 6. Security

Realises: – (V7; the person's machine holds the posts)

- Assets: the posts and their versions, in the mod's private state.
- Callers: the page, and the person's agent through the host's MCP tools with the preview's token.
  No other mod is granted a call in this slice.
- Not protected: any caller that can call the mod can write a new version of any post. Nothing is
  ever overwritten or deleted, so an unwanted version leaves every earlier one readable.
- The page shows post text as text, so a post cannot run script in the page.
- This slice names no security boundary (`factory/config.toml` `boundaries` is empty).

## 7. Decisions

Realises: – (sections 3 to 5)

| Rule in force | Reason | Cost to undo |
|---|---|---|
| The title comes from the text; a post has no separate title field | a post has no schema (VB1) | low: a field can be added beside the text |
| Ids are `p<number>` from a counter in state | the logic has no randomness; local ids suffice until publishing | medium: published ids may need a writer qualifier, added beside it |
| The difference is computed in the logic, not the page | the agent gets the same difference as the page (F-AGENT-1) | low |
| Saving unchanged text makes no version | a version marks a change (V3) | low |
| No events to other mods yet | nobody subscribes until following exists | low: add a `changes` interface |

## Not designed yet

Nothing in Requirements: every requirement above is designed. The items of FUNCTIONAL `## Later` are
designed by the slices that build them.
