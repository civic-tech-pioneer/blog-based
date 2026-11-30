# Blog-based development

*Merlijn Boogerd · draft 2 · 2026-11-19*

Write one concept or one feature at a time, as a blog post. A post is a
specification that both people and agents read. It stays alive: you can
change it at any time, others can follow it, and people and agents build on
it. From a post, or from several, they derive one of two things:

- **Code**: the post built on its own, as a prototype, or as part of
  something larger.
- **A new post**: a larger feature composed from smaller ones.

This post describes the method and the mod that supports it. It is also the
first post written with the method.

## Why a blog post

Writing down what you will build before you build it is an old idea:
Amazon writes the press release first, Estimote drafts the release post at
sprint planning, Jacob Tomlinson calls it narrative-driven development.
Writing first shows what to build, and turning back is cheap before any code
exists.

The name is *blog-based*, not *blog-driven*, because BDD already means
behaviour-driven development.[^d-name]

Two things set this method apart. A post holds one concept, so concepts can be
versioned, shared and combined separately. And people now write
specifications for agents as much as for each other. A post is where both
sides agree on what a concept means, and every version of it is a better
attempt to say that.

## Posts are plain markdown

A post is loosely structured markdown, with no schema and no special
syntax.[^d-markdown] People write it, agents write it, and both read it. A
post that an agent misreads is a post that needs a better version.

## Posts are living specifications

A post changes whenever its writer learns something. Each change is a new
version, and old versions remain.

Whatever is derived from a post, whether code or another post, records which
posts it came from and at which version.[^d-sources] When one of those posts
gets a new version, the derived work shows that it is behind, and the
difference between the two versions shows what changed. Someone, a person or
an agent, then brings the derived work up to date, or decides that the
change does not affect it.

## Deriving code

A person hands one or more posts to an agent: "build this". The agent writes
the code and records the posts and their versions. Built on its own, a post
becomes a prototype. Built alongside other posts, it becomes part of
something larger.

## Composing posts

Composing two posts means resolving every place where they touch. For each
**touch point**, the composition says whether the two posts reinforce each
other (a synergy), contradict each other (a conflict, and how it is
resolved), or are independent. An agent proposes the touch points. People are
free to steer and to add their own.

The result is a new post, in the same plain markdown. It names its sources
and their versions. It can be read, followed, built and composed again.

A composition stays alive in two ways. Its sources can change, and then it
falls behind. And the people who compose can change their minds about how a
touch point is resolved, which simply makes a new version.

## Following

You follow writers to get their posts, much as you follow a blog. A
composition follows its sources in the same way, so one mechanism covers
"Alice changed her post" and "a source of my composition changed".

## What this mod does

This mod is a small local-first app for the writing itself. It lets you
write posts, keep their versions, publish them, follow other writers, and
see what has fallen behind its sources. One mod may hold many posts, and a
post may describe one mod, many mods, or none.[^d-scope]

Agents work alongside people. Today a mod cannot call an agent, so the
person's own coding agent reads and writes posts through the mod's tools.
When watane lets mods call an agent, the mod can also offer a chat next to
the post.[^d-agent]

> **Open: where do published posts live?**
> - In the mod's own published channel, as data next to the mod.
> - In a separate static site per writer, which the mod reads with a network
>   grant for that host.

> **Open: how does derived code record its sources?**
> - A file in the code's repository that lists the posts and their versions.
> - A line at the top of each source file, as watane does with its
>   `//!` lines.

## Later: decisions inside the text

A later version makes the decision the unit instead of the post.[^d-later]
In outline:

- You select text in a post and turn it into a **decision point** with a
  thread, where people and agents discuss options, vote, and decide.
- A decided point appears as its chosen text, and an open one as a question
  with its options, so the post stays readable.
- Editing a decided point records an **amendment** in its
  thread.[^d-amend]
- Decisions keep **provenance** across documents, from the vision through
  the data model and the DTOs to the code.
- Following works per decision: auto-approve, scan then approve, branch,
  delegate, or claim a role.
- **Perspectives** and personal **filters** show each reader the part of the
  decision tree they need.

The first version prepares for this without building it: sources and
versions are recorded per post, and a post-level record of sources is a
coarse version of decision-level provenance.

[^d-name]: **Decided** · Merlijn · 2026-11-19. *Blog-based development*,
    because *blog-driven development* abbreviates to BDD, which already
    means behaviour-driven development.
[^d-markdown]: **Decided** · Merlijn · 2026-11-19. Posts are loosely
    structured markdown. Agents help people find touch points. More
    structured documents come later.
[^d-sources]: **Decided** · Merlijn · 2026-11-19. Derived work records its
    sources per post and version. This is what keeps a living specification
    useful in the first version.
[^d-scope]: **Decided** · Merlijn · 2026-11-19. The mod is a local-first
    app for writing, publishing and following. Posts are not mapped one to
    one onto mods.
[^d-agent]: **Decided** · Merlijn · 2026-11-19. Calling an agent from a mod
    builds on a capability that watane plans but does not have yet.
[^d-later]: **Decided** · Merlijn · 2026-11-19. The first version is plain
    markdown, with people and agents deriving code or new posts from it. The
    inline decision model comes in a later version.
[^d-amend]: **Decided** · Merlijn · 2026-11-19. For the later version:
    editing a decided point records an amendment, rather than changing the
    text silently or reopening the decision.
