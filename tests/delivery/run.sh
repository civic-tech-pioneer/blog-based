#!/bin/sh
# tests/delivery/run.sh <page origin> [<shell>]: regress_S219_archive_roundtrip (TECHNICAL 5.8, 5.11).
# Publishes about 200 KB of texts (CRLF lines, a text that starts with `---`, combining and
# direction characters) on the preview at <page origin>, takes the steps that `publish.site`
# answers (never retyped) and runs steps 2 to 4 under <shell> (sh, zsh or bash) in a fresh git
# repository with `core.autocrlf=true` and a root `.gitattributes` holding `*.txt ident`. Passes
# when the steps' own checks pass, every committed file matches SHA256SUMS, and nothing else is
# left in the repository.
# RECORDED=<folder>: the page is tests/delivery/serve.py serving recorded answers; skip publishing.
# RECORD=<folder>: also save the site and archive answers there.
set -eu
P=${1:?page origin}; SH=${2:-sh}
here=$(cd "$(dirname "$0")" && pwd)
call() { curl -sf -X POST "$P/call" -H "Origin: $P" -H "Content-Type: application/json" -d "$1"; }
w=$(mktemp -d); trap 'rm -rf "$w"' EXIT
if [ -z "${RECORDED:-}" ]; then
  python3 - "$w" <<'PY'
import json, sys
w = sys.argv[1]
crlf = "# Leases\r\n\r\n" + "".join(f"Line {i} of a lease, with CRLF.\r\n" for i in range(2500))
front = "---\ntitle: front matter\n---\n# Front\n\n" + "é é ‮evil‬\n" * 2000
plain = "# Plain\n\n" + "words " * 10000
calls = [{"fn": "posts.write", "args": {"id": None, "text": t}} for t in (crlf, front, plain)]
calls.append({"fn": "posts.write", "args": {"id": "p3", "text": plain + "\nv2\n"}})
calls.append({"fn": "publish.choose", "args": {"backend": {"github": {"owner": "test", "repo": "x", "branch": "main"}}, "name": "Test"}})
calls += [{"fn": "publish.publish", "args": {"id": i, "version": n}} for i, n in (("p1", 1), ("p2", 1), ("p3", 2))]
for i, c in enumerate(calls):
    open(f"{w}/call{i:02}.json", "w").write(json.dumps(c))
PY
  for f in "$w"/call*.json; do
    out=$(call "@$f"); case $out in *'"err"'*|*'"error"'*) echo "setup failed: $out" >&2; exit 1;; esac
  done
fi
call '{"fn":"publish.site","args":null}' > "$w/site.json"
if [ -n "${RECORD:-}" ]; then
  cp "$w/site.json" "$RECORD/site.json"; call '{"fn":"publish.archive","args":null}' > "$RECORD/archive.json"
fi
python3 - "$w" <<'PY'
import json, sys
w = sys.argv[1]
steps = json.load(open(f"{w}/site.json"))["value"]["ok"]["steps"]
for i, s in enumerate(steps[1:4], start=2):
    open(f"{w}/step{i}", "w").write(s.split("\n", 1)[1])
PY
DIR=$w/repo; mkdir "$DIR"; export PAGE="$P" DIR
git -C "$DIR" init -q -b main
git -C "$DIR" config core.autocrlf true
git -C "$DIR" config user.email test@example.invalid; git -C "$DIR" config user.name test
printf '*.txt ident\n' > "$DIR/.gitattributes"; git -C "$DIR" add .gitattributes; git -C "$DIR" commit -q -m root
for i in 2 3 4; do
  "$SH" -c "$(cat "$w/step$i")" || { echo "FAIL regress_S219_archive_roundtrip ($SH): step $i" >&2; exit 1; }
done
# Every committed file is SHA256SUMS's (step 4 checked it); here the rest: nothing left over.
test -z "$(git -C "$DIR" status --porcelain)" || { echo "FAIL: files left in the clone:" >&2; git -C "$DIR" status --porcelain >&2; exit 1; }
n=$(git -C "$DIR" ls-files blog-based | wc -l | tr -d ' ')
test "$n" = 7 || { echo "FAIL: $n files committed, not 7" >&2; exit 1; }
git -C "$DIR" cat-file -p HEAD:blog-based/posts/p1/1.txt | grep -c "$(printf '\r')\$" | grep -qx 2502 \
  || { echo "FAIL: the CRLF text lost its CRs" >&2; exit 1; }
echo "ok regress_S219_archive_roundtrip ($SH)"
