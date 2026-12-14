# blog-based: functional specification

What blog-based does, observable from its page and its tools, free of technology. Ids are cited
bare; `TECHNICAL.md` says how. blog-based is split into two capabilities, each with its own
FUNCTIONAL in its folder; this index holds the map, the terms both use, the requirements that span
them, and the journeys.

Statements of what the product does are decided requirements; "may" and "can" about a person or an
agent describe what the product allows or enables.

## Capabilities

Each capability has a charter (its VISION) under `VISION.md`: what belongs in it, and what belongs
elsewhere.

| Capability | Responsibility | Offers to the others | Code | Sections |
|---|---|---|---|---|
| [posts](posts/FUNCTIONAL.md) | a person's own posts: writing them, their versions, their titles and differences, and keeping them | every version of a post with its title | `logic/src/lib.rs`; the editor of `ui/app.js` | 3, 3.1, 4, 5, 5.1 to 5.4 |
| [sharing](sharing/FUNCTIONAL.md) | posts between writers: choosing a backend, publishing, following writers and keeping what they published | nothing; it reads posts' versions | `logic/src/publish.rs`, `follow.rs`, `format.rs`, `codec.rs`; the Publish and Following parts of `ui/app.js` | 3.2, 4.1, 4.2, 5.5 to 5.11 |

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
| house style | Drift, the one look of watane and its mods: a light and a dark theme. |

## Requirements

### 2.3 Agents (serves V2, V7)

- **F-AGENT-1** An agent lists posts, reads a post at a version, gets the difference of two versions
  and saves a new version through the tools, with the same results and refusals as the page.
- **F-AGENT-2** When an agent saves a version while the page is open, the page shows it without a
  reload.
- **F-AGENT-3** While the page holds edits the person has not saved and a newer version arrives, the
  page keeps the edits and says that a newer version exists.
- **F-AGENT-4** An agent chooses a backend, publishes a version, gets what to put on the backend,
  follows a writer, asks for new posts and reads a followed post through the tools, with the same
  results and refusals as the page. (V6)

### 2.7 Look (serves V2)

- **F-LOOK-1** The page is in the house style, in a light and a dark theme that follow the person's
  system setting.
- **F-LOOK-2** Text keeps a contrast of 4.5:1 and control edges and focus rings 3:1, in both themes
  (WCAG 2.2 AA). No state is shown by colour alone: an added or removed line of a difference is also
  marked in words or signs. Controls are at least 32 px high, and each has a visible focus ring.
- **F-LOOK-3** When the person's system asks for reduced motion, nothing on the page moves on its
  own; when it asks for reduced transparency, every surface is solid.
- **F-LOOK-4** Each view has at most one primary action. An action that loses work offers undo
  rather than a question beforehand. The page never takes the look watane keeps for its own consent
  view.

## Quality

- A refusal names its cause: the missing post, the missing version, or the empty text.
- Posts stay on the person's own machine until their writer publishes them; blog-based itself sends
  no post anywhere (F-PUB-5).
- blog-based reaches the network only to read followed writers on GitHub, and only on a follower's
  request (F-FOLLOW-4).
- A writer's new versions reach a follower who asks for new posts within minutes of being put on
  her backend: on GitHub Pages within minutes of the push; through her channel within about 10
  minutes of the confirmed release, when watane updates her post pack without a question.

## Journeys

### Alice keeps her post

Alice opens the page and writes a post (F-WRITE-1, F-WRITE-5); she edits it and saves again, and it
shows version 2 (F-WRITE-2, F-VER-1). She opens version 1 and reads it unchanged (F-VER-2), and
compares version 1 with version 2 (F-VER-3). Her agent reads the post and saves version 3 (F-AGENT-1);
her page shows it (F-AGENT-2). After a restart all three versions are there (F-KEEP-1).

### Alice publishes, Bob follows

Alice chooses GitHub Pages as her backend and gets her address (F-PUB-1, F-PUB-6). She publishes
version 3 of her post (F-PUB-2); her agent puts the published versions in her repository with her
own git login (F-PUB-5). Bob enters her address (F-FOLLOW-1), asks for new posts, and sees her post
at version 3 (F-FOLLOW-4, F-FOLLOW-5); Bob reads version 1 (F-FOLLOW-6). Alice saves and publishes
version 4; Bob asks again and sees version 4 (F-PUB-4, F-FOLLOW-4). Carol publishes through her
watane channel instead; Bob enters her address the same way, installs her posts in watane when
blog-based asks, and reads them the same way (F-FOLLOW-3).

## Later

- A composition following its sources (V5, V6).
- A third backend (another static host), unfollowing a writer, and a difference of two followed
  versions (V6).
- A page that people without blog-based can read on a writer's GitHub Pages site (V6).
- Derived work that records its sources and shows when it is behind (V4; open: O-2).
- Composing posts through their touch points (V5).
- A chat with an agent next to the post (V7).
- Decisions inside the text (V2).

## Open

- O-2 How does derived code record its sources? Options: a file in the code's repository that lists
  the posts and their versions; a line at the top of each source file, as watane does with its `//!`
  lines. Owner: the human.
