#!/bin/sh
# tests/journey/alice.sh <page origin> <clone folder> <branch>: Alice's half of the journey
# "Alice publishes, Bob follows" (FUNCTIONAL, Journeys) on a fresh preview. She saves
# posts/blog-based-development.md as version 1 of a post and two more versions, publishes version 3,
# saves version 4 without publishing it, chooses github:civic-tech-pioneer/blog-based@<branch>, and
# runs steps 2 to 4 of `publish.site` in <clone folder> (a clone of this repository at <branch>).
# The push (step 5) is hers: the folder's owner pushes. tests/journey/bob.sh reads it back.
# Editing posts/blog-based-development.md needs this script run again (and the push), or the delivery CI goes red.
set -eu
P=${1:?page origin}; DIR=${2:?clone folder}; BRANCH=${3:?branch}
here=$(cd "$(dirname "$0")" && pwd)
w=$(mktemp -d); trap 'rm -rf "$w"' EXIT
python3 - "$w" "$here/../../posts/blog-based-development.md" "$BRANCH" <<'PY'
import json, sys
w, post, branch = sys.argv[1], open(sys.argv[2], encoding="utf-8").read(), sys.argv[3]
calls = [
    {"fn": "posts.write", "args": {"id": None, "text": post}},
    {"fn": "posts.write", "args": {"id": "p1", "text": post + "\nVersion 2: Alice adds a line.\n"}},
    {"fn": "posts.write", "args": {"id": "p1", "text": post + "\nVersion 2: Alice adds a line.\nVersion 3: and another.\n"}},
    {"fn": "publish.choose", "args": {"backend": {"github": {"owner": "civic-tech-pioneer", "repo": "blog-based", "branch": branch}}, "name": "Alice"}},
    {"fn": "publish.publish", "args": {"id": "p1", "version": 3}},
    {"fn": "posts.write", "args": {"id": "p1", "text": post + "\nVersion 4: not published.\n"}},
    {"fn": "publish.site", "args": None},
]
for i, c in enumerate(calls):
    open(f"{w}/call{i}.json", "w").write(json.dumps(c))
PY
for i in 0 1 2 3 4 5 6; do
  curl -sf -X POST "$P/call" -H "Origin: $P" -H "Content-Type: application/json" -d "@$w/call$i.json" > "$w/out$i"
  if grep -q '"err"\|"error"' "$w/out$i"; then echo "FAIL alice: call $i: $(cat "$w/out$i")" >&2; exit 1; fi
done
python3 - "$w" <<'PY'
import json, sys
w = sys.argv[1]
for i, s in enumerate(json.load(open(f"{w}/out6"))["value"]["ok"]["steps"][1:4], start=2):
    open(f"{w}/step{i}", "w").write(s.split("\n", 1)[1])
PY
export PAGE="$P" DIR
for i in 2 3 4; do sh -c "$(cat "$w/step$i")"; done
echo "ok alice: published p1 versions 1 to 3 into $DIR/blog-based and committed them"
