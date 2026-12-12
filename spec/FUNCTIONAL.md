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
| writer | A person who publishes posts; the person is the writer of their own posts. |
| backend | Where a writer's published posts live: their own watane channel, or a GitHub Pages site of theirs. |
| published version | A version that its writer has published; it can be read by those who follow her. |
| address | The text a writer shares so that others can follow them; it names their backend. |
| follower | A person who follows a writer from her address. |
| followed post | A post of a followed writer, as blog-based has read it from her backend. |
| house style | Drift, the one look of watane and its mods: a light and a dark theme. |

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
- **F-AGENT-4** An agent chooses a backend, publishes a version, gets what to put on the backend,
  follows a writer, asks for new posts and reads a followed post through the tools, with the same
  results and refusals as the page. (V6)

### 2.4 Keeping (serves V3)

- **F-KEEP-1** Posts and all their versions stay when blog-based or the app it runs in restarts.

### 2.5 Publishing (serves V6, V3)

- **F-PUB-1** A writer chooses their backend in blog-based: their own watane channel, or a GitHub Pages
  site in a GitHub repository of theirs. They can change it later.
- **F-PUB-2** When a writer publishes a version of a post, that version and every earlier version of
  the post become published versions.
- **F-PUB-3** A version that the writer has not published is never part of what blog-based prepares
  for publishing.
- **F-PUB-4** A published version is published with the text exactly as saved, and publishing again
  only adds posts and versions: a published version never changes and is never withdrawn by
  blog-based.
- **F-PUB-5** blog-based holds no account, password or token of any backend. It prepares the
  published versions for the writer's backend; the writer's own tools put them there. Their own
  channel needs a coding agent with watane-dev, a web host for the channel and the writer's own login
  there, and their confirmation in their watane app; GitHub Pages needs their own git login or their
  agent.
- **F-PUB-6** blog-based shows the writer their address: for GitHub Pages, once they have chosen it;
  for their own channel, once its first release has given the channel's link.
- **F-PUB-7** If a writer publishes before they have chosen a backend, blog-based refuses and says
  that a backend is needed.

### 2.6 Following (serves V6, V4)

- **F-FOLLOW-1** When a person enters a writer's address, blog-based follows that writer, whichever
  of the two backends the address names.
- **F-FOLLOW-2** If an address names neither backend, blog-based refuses it and says which addresses
  it accepts.
- **F-FOLLOW-3** For a writer whose backend is their watane channel, blog-based says that the writer's
  posts come once the follower installs them in watane from the address, and shows them from then on.
- **F-FOLLOW-4** When a follower asks for new posts, blog-based reads the writer's backend, keeps
  every published version it has not kept yet, and answers when that read ends. If the page closes
  or the app restarts mid-read, no read remains shown as ongoing; another request retries versions
  still missing.
- **F-FOLLOW-5** blog-based lists each followed writer with the title and number of the latest
  version of each of their published posts, from what it has kept.
- **F-FOLLOW-6** When a follower picks a version of a followed post, blog-based shows its text as
  first kept, with its title.
- **F-FOLLOW-7** If the index of a backend later gives another SHA-256 for a version blog-based has
  kept, blog-based keeps the first text and says that the writer's version changed.
- **F-FOLLOW-8** If a writer's backend cannot be read, blog-based says why and keeps what it kept
  before.
- **F-FOLLOW-9** A followed post is read only: no save of the follower changes it.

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
