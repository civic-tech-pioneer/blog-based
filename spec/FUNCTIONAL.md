# blog-based: functional specification

What blog-based does, observable from its page and its tools, free of technology. Ids are cited
bare; `TECHNICAL.md` says how.

Statements of what the product does are decided requirements; "may" and "can" about a person or an
agent describe what the product allows or enables.

## Terms

| Term | Meaning |
|---|---|
| person | The one who runs blog-based and writes on its page. |
| agent | The person's own coding agent, which uses blog-based through its tools. |
| tools | The calls an agent makes to blog-based: the same calls the page makes. |
| post | Loosely structured markdown text about one concept, kept with all its versions. |
| post id | The name blog-based gives a post when it is first saved; it never changes. |
| version | The text of a post as saved once, numbered from 1 in the order of saving. |
| latest version | The version of a post with the highest number. |
| title | The first line of a version's text that is not empty once its leading `#` marks and surrounding white space are removed, without those. |
| difference | The lines of two versions of one post, in order, each marked added, removed or unchanged. |

## Requirements

### 2.1 Writing (serves V1, V2, V3)

- **F-WRITE-1** When a person saves text as a new post, blog-based keeps it as version 1 of a new
  post with a new post id.
- **F-WRITE-2** When a person saves changed text of a post, blog-based keeps it as the next version
  of that post, and every earlier version stays as it was.
- **F-WRITE-3** If the saved text equals the latest version, blog-based keeps no new version and
  answers with the latest version.
- **F-WRITE-4** If the text to save is empty or only white space, blog-based refuses it and says
  that a post needs text.
- **F-WRITE-5** blog-based shows each version with its title, and with `Untitled` when it has no
  title line.
- **F-WRITE-6** A post id and a version number never change and are never given to another post or
  version. (V4)

### 2.2 Versions (serves V2, V3)

- **F-VER-1** blog-based lists every post, oldest first, with the title and number of its latest
  version.
- **F-VER-2** When a person picks a version of a post, blog-based shows the text of that version
  exactly as it was saved.
- **F-VER-3** When a person picks two versions of a post, blog-based shows their difference line by
  line.
- **F-VER-4** If a person asks for a post or a version that does not exist, blog-based refuses and
  names the post or the version.

### 2.3 Agents (serves V2, V7)

- **F-AGENT-1** An agent lists posts, reads a post at a version, gets the difference of two versions
  and saves a new version through the tools, with the same results and refusals as the page.
- **F-AGENT-2** When an agent saves a version while the page is open, the page shows it without a
  reload.
- **F-AGENT-3** While the page holds edits the person has not saved and a newer version arrives, the
  page keeps the edits and says that a newer version exists.

### 2.4 Keeping (serves V3)

- **F-KEEP-1** Posts and all their versions stay when blog-based or the app it runs in restarts.

## Quality

- A refusal names its cause: the missing post, the missing version, or the empty text.
- Posts stay on the person's own machine; nothing in this version sends them elsewhere.

## Journeys

### Alice keeps her post

Alice opens the page and writes a post (F-WRITE-1, F-WRITE-5); she edits it and saves again, and it
shows version 2 (F-WRITE-2, F-VER-1). She opens version 1 and reads it unchanged (F-VER-2), and
compares version 1 with version 2 (F-VER-3). Her agent reads the post and saves version 3 (F-AGENT-1);
her page shows it (F-AGENT-2). After a restart all three versions are there (F-KEEP-1).

## Later

- Publishing posts, so that others can follow them (V6; open: O-1).
- Following writers, and a composition following its sources (V5, V6).
- Derived work that records its sources and shows when it is behind (V4; open: O-2).
- Composing posts through their touch points (V5).
- A chat with an agent next to the post (V7).
- Decisions inside the text (V2).

## Open

- O-1 Where do published posts live? Options: in the mod's own published channel, as data next to
  the mod; in a separate static site per writer, which the mod reads with a network grant for that
  host. Owner: the human.
- O-2 How does derived code record its sources? Options: a file in the code's repository that lists
  the posts and their versions; a line at the top of each source file, as watane does with its `//!`
  lines. Owner: the human.
