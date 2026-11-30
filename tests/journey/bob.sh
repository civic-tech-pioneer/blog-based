#!/bin/sh
# tests/journey/bob.sh <page origin> <ref>: Bob's half of the journey "Alice publishes, Bob follows"
# on a preview, against what tests/journey/alice.sh committed to this repository, read through
# raw.githubusercontent.com at <ref> (a branch or a commit of civic-tech-pioneer/blog-based).
# He follows the address, asks for new posts until the read ends, and checks: Alice's post at
# version 3, version 1 byte for byte as posts/blog-based-development.md, no version 4.
# Editing posts/blog-based-development.md needs alice.sh run again, or the delivery CI goes red.
set -eu
P=${1:?page origin}; REF=${2:?ref}
here=$(cd "$(dirname "$0")" && pwd)
W="github:civic-tech-pioneer/blog-based@$REF"
call() { curl -sf -X POST "$P/call" -H "Origin: $P" -H "Content-Type: application/json" -d "$1"; }
t=$(mktemp); trap 'rm -f "$t"' EXIT
call "{\"fn\":\"following.follow\",\"args\":{\"address\":\"$W\"}}" >/dev/null
# Wait until a refresh answers remaining 0 and the writer lists p1 at version 3: texts arrive in any
# order, and latest moves to 3 when version 3 is kept, maybe before versions 1 and 2. An error
# fails at once.
i=0
while :; do
  { call "{\"fn\":\"following.refresh\",\"args\":{\"writer\":\"$W\"}}"; echo; call '{"fn":"following.writers","args":null}'; } > "$t"
  s=$(python3 -c '
import json, sys
progress, writers = [json.loads(l) for l in open(sys.argv[1]) if l.strip()]
p = progress.get("value", {}).get("ok")
w = writers["value"][-1]
error = (p.get("error") if p else str(progress)) or w["error"]
if error: print("error " + error)
elif p["remaining"] == 0 and [(x["id"], x["version"]) for x in w["posts"]] == [("p1", 3)]: print("done")
else: print("wait")' "$t")
  case $s in done) break;; error*) echo "FAIL bob: ${s#error }" >&2; exit 1;; esac
  i=$((i + 1)); [ $i -lt 60 ] || { echo "FAIL bob: no p1 at version 3 with nothing remaining after 60 s" >&2; exit 1; }
  sleep 1
done
call "{\"fn\":\"following.read\",\"args\":{\"writer\":\"$W\",\"id\":\"p1\",\"version\":1}}" > "$t"
python3 - "$t" "$here/../../posts/blog-based-development.md" <<'PY'
import json, sys
f = json.load(open(sys.argv[1]))["value"]["ok"]
want = open(sys.argv[2], encoding="utf-8", newline="").read()
assert f["post"]["text"] == want, "FAIL bob: version 1 is not the post byte for byte"
assert (f["post"]["latest"], f["changed"]) == (3, False), f
PY
call "{\"fn\":\"following.read\",\"args\":{\"writer\":\"$W\",\"id\":\"p1\",\"version\":4}}" | grep -q "has no version 4" \
  || { echo "FAIL bob: version 4 was not published but is readable" >&2; exit 1; }
echo "ok bob: follows $W, reads p1 at version 3 and version 1 as written"
