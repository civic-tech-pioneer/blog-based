# blog-based posts: functional specification

What the posts capability does: a person's own posts, from writing them to their versions, titles
and differences, and keeping them over a restart. It offers sharing every version of a post with its
title. Ids are cited bare, as in [the index](../FUNCTIONAL.md), which holds the terms both
capabilities use.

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

### 2.4 Keeping (serves V3)

- **F-KEEP-1** Posts and all their versions stay when blog-based or the app it runs in restarts.

## Offer

- Sharing may read every version of a post, with its title, as saved. Nothing sharing does changes a
  post or a version.

## Scenarios

| Scenario | Requirements |
|---|---|
| Alice keeps her post (index, Journeys) | F-WRITE-1, F-WRITE-2, F-WRITE-5, F-VER-1, F-VER-2, F-VER-3, F-KEEP-1 |
