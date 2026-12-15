# blog-based sharing: functional specification

What the sharing capability does: posts between writers. A writer chooses a backend and publishes
versions of her posts; a follower follows writers by their address and keeps what they published.
It reads posts' versions and offers nothing to posts. Ids are cited bare, as in
[the index](../FUNCTIONAL.md), which holds the terms both capabilities use.

## Terms

| Term | Meaning |
|---|---|
| writer | A person who publishes posts; the person is the writer of their own posts. |
| backend | Where a writer's published posts live: their own watane channel, or a GitHub Pages site of theirs. |
| published version | A version that its writer has published; it can be read by those who follow her. |
| address | The text a writer shares so that others can follow them; it names their backend. |
| follower | A person who follows a writer from her address. |
| followed post | A post of a followed writer, as blog-based has read it from her backend. |

## Requirements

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

## Scenarios

| Scenario | Requirements |
|---|---|
| Alice publishes, Bob follows (index, Journeys) | F-PUB-1, F-PUB-2, F-PUB-4, F-PUB-5, F-PUB-6, F-FOLLOW-1, F-FOLLOW-3, F-FOLLOW-4, F-FOLLOW-5, F-FOLLOW-6 |
