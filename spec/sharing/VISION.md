# blog-based sharing: vision

sharing is the one place that moves posts between writers: what a writer publishes and what a
follower keeps of the writers she follows.

## Why

"You follow writers to get their posts, much as you follow a blog" (V6), and what is derived from a
post must see when the post moves on (V4). Publishing and following change together, since a
follower reads exactly what a writer publishes, and none of it touches how a person writes: the
index gives this capability posts between writers.

## Role

Interfacer; information holder of what followers keep.

## Goals served

| Goal | How sharing serves it |
|---|---|
| V3 Living versions | A published version never changes, and a follower keeps each version as first read. |
| V4 Derived work keeps up | A follower sees a writer's new versions, and when a version she kept has changed. |
| V6 Following | A writer publishes to a backend of her choice; a follower follows her by her address. |

## Responsibilities

- decides which versions of a post are published;
- knows that a published version never changes;
- knows the writer's chosen backend and the address others follow her by;
- does preparing the published versions for the backend, for the writer's own tools to put there;
- knows the writers a person follows and every version of theirs kept, as first read;
- does reading a followed writer's backend on request, keeping only what passes its checks;
- knows when a writer's version differs from the one kept, and says so.

## Secrets

What a writer publishes looks like and how a follower checks it, how each backend is reached, and
how the published versions are packed so that the writer's tools put them there byte for byte.

## Never

- **VB6** Never holds a backend's account, password or token: the writer keeps them, outside
  blog-based.
- **VB7** Never puts files on a backend itself: the writer's own tools do, with her own login.
- **VB8** Never changes or adds a version of the person's own posts: posts does.

## Collaborators

Relies on posts for the versions and titles of a post, on the host for its state and for reading
followed writers, and on the writer's own tools and login for the backend. Relied on by the person's page and
agent, and by followers' copies of blog-based.

## Success

- Alice publishes a post to her backend and gets her address; Bob follows her and reads every
  published version, byte for byte.
- When Alice publishes a new version, Bob sees it when he asks for new posts; a version changed on
  her backend after he kept it is shown as changed.
