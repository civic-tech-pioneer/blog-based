# blog-based posts: technical specification

How the posts capability realises its FUNCTIONAL: the `posts` interface, the keys that hold posts
and versions, saving, titles, differences and the page's editor. Its sections are numbered in
blog-based's one numbering (the index, section 2).

## 3. Interface

Realises: F-WRITE-*, F-VER-*, F-AGENT-1

### 3.1 Posts

Realises: F-WRITE-*, F-VER-*, F-AGENT-1

The mod exports the interface `posts`; 3.2 gives the world, its imports and the other interfaces:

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
  The number is a u32 (at most 4 294 967 295), the bound that readers of 4.2 check.
- Version n of a post is written once and never rewritten or deleted.
- Sources are recorded by post id and version number (V4), so both stay as they are; a followed
  post is named by its writer id (4.2) and its post id.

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

Realises: F-WRITE-*, F-VER-*, F-AGENT-2, F-AGENT-3, F-LOOK-*

The page lists posts, edits the open post's latest version, reads any version read-only, and shows a
difference with added and removed lines marked. It sets every text from a post as text, never as
HTML. On each `changed` message of the event stream it reads the list and the open post again; when
the editor holds unsaved edits, it keeps them and says that a newer version exists. Opening another
post, choosing another version or starting a new post while the editor holds unsaved edits switches
at once, with no question, and sets the edits aside: the editor view offers Undo, which puts them back,
still unsaved, on the post and version they were typed on (F-LOOK-4). A save ends the offer.
When such a switch fails, the edits stay on the post they were typed on and a note says so. The
editor names the open post by its title; its id and the version shown sit behind "Technical details"
(Drift's rules).

The look (F-LOOK-*): `ui/drift.css` and `ui/fonts/` (Geist, Space Mono and their SIL OFL texts) are
copied unchanged from `watane-dev`'s mod template (watane dev TECHNICAL 4.2), and `ui/index.html`
links `drift.css` before `style.css`, as a new mod from `watane-dev new` does. `style.css` holds only
what blog-based adds on top: its layout and the difference's added and removed lines, from Drift's
tokens. Fonts load by `@font-face` from the page's own origin only. The rules in `drift.css`'s header
comment hold for the page (one primary action per view, undo over confirm, never colour alone, no
consent look). A newer Drift is taken by copying both again.

## Decisions

Realises: – (sections 3 to 5)

| Rule in force | Reason | Cost to undo |
|---|---|---|
| The title comes from the text; a post has no separate title field | a post has no schema (VB1) | low: a field can be added beside the text |
| Ids are `p<number>` from a counter in state | the logic has no randomness; local ids suffice, and a followed post is named with its writer id (4.2) | medium: published ids may need a writer qualifier, added beside it |
| The difference is computed in the logic, not the page | the agent gets the same difference as the page (F-AGENT-1) | low |
| Saving unchanged text makes no version | a version marks a change (V3) | low |

## Not designed yet

Nothing: every requirement of this capability is designed.
