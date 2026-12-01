#!/bin/sh
# tests/delivery/run.sh <page origin> [<shell>]: regress_S219_archive_roundtrip (TECHNICAL 5.8, 5.11).
# Publishes about 200 KB of texts (CRLF lines, a text that starts with `---`, combining and
# direction characters, a real `$Id$` line) on the preview at <page origin>, takes the steps that
# `publish.site` answers (never retyped) and runs steps 2 to 4 under <shell> (sh, zsh or bash) in a
# fresh git repository with `core.autocrlf=true` and a root `.gitattributes` holding `*.txt ident`.
# Passes when
# - the steps' own checks pass, nothing else is left in the repository, and the temporary folders
#   of steps 2 and 4 are removed (they run with a TMPDIR of their own);
# - an oracle that does not come from the mod agrees: each committed text equals, byte for byte,
#   the text this script generated (the only place the texts are made), and each index sha256 is
#   the SHA-256 python computes of it;
# - steps 2 to 4 also pass when `base64 -d` is refused and only `base64 -D` decodes;
# - a clone that renormalises (`* text=auto eol=lf` in .git/info/attributes) is refused by step 4
#   ("a committed file differs from SHA256SUMS: do not push"), and a Download with a changed byte
#   inside a file is refused by step 2, writing nothing.
# RECORDED=1: the page is tests/delivery/serve.py serving recorded answers; skip publishing, and
#   fail first when logic/src/recorded_site.rs is not a byte copy of recorded/site.json.
# RECORD=<folder>: also save the site and archive answers there, and rewrite
#   logic/src/recorded_site.rs from the new site answer (the unit test reads that copy).
set -eu
P=${1:?page origin}; SH=${2:-sh}
here=$(cd "$(dirname "$0")" && pwd)
rs=$here/../../logic/src/recorded_site.rs
call() { curl -sf -X POST "$P/call" -H "Origin: $P" -H "Content-Type: application/json" -d "$1"; }
fail() { echo "FAIL regress_S219_archive_roundtrip ($SH): $1" >&2; exit 1; }
w=$(mktemp -d); trap 'rm -rf "$w"' EXIT
if [ -n "${RECORDED:-}" ]; then
  python3 - "$here/recorded/site.json" "$rs" <<'PY' || { echo "recorded_site.rs is stale: re-record" >&2; exit 1; }
import sys
site = open(sys.argv[1], encoding="utf-8").read()
rs = open(sys.argv[2], encoding="utf-8").read()
head, mid = rs.split('r##"', 1)
assert mid.endswith('"##;\n') and mid[:-5] == site
PY
fi
mkdir "$w/texts"
python3 - "$w" "${RECORDED:-}" <<'PY'
import json, sys
w, recorded = sys.argv[1], sys.argv[2]
crlf = "# Leases\r\n\r\n" + "".join(f"Line {i} of a lease, with CRLF.\r\n" for i in range(2500))
front = "---\ntitle: front matter\n---\n# Front\n\n" + "é é ‮evil‬\n" * 2000
plain = "# Plain\n\n$Id$\n\n" + "words " * 10000
texts = {"p1/1": crlf, "p2/1": front, "p3/1": plain, "p3/2": plain + "\nv2\n"}
for k, t in texts.items():
    open(f"{w}/texts/{k.replace('/', '-')}.txt", "w", encoding="utf-8", newline="").write(t)
if not recorded:
    calls = [{"fn": "posts.write", "args": {"id": None, "text": t}} for t in (crlf, front, plain)]
    calls.append({"fn": "posts.write", "args": {"id": "p3", "text": texts["p3/2"]}})
    calls.append({"fn": "publish.choose", "args": {"backend": {"github": {"owner": "test", "repo": "x", "branch": "main"}}, "name": "Test"}})
    calls += [{"fn": "publish.publish", "args": {"id": i, "version": n}} for i, n in (("p1", 1), ("p2", 1), ("p3", 2))]
    for i, c in enumerate(calls):
        open(f"{w}/call{i:02}.json", "w").write(json.dumps(c))
PY
if [ -z "${RECORDED:-}" ]; then
  for f in "$w"/call*.json; do
    out=$(call "@$f"); case $out in *'"err"'*|*'"error"'*) echo "setup failed: $out" >&2; exit 1;; esac
  done
fi
call '{"fn":"publish.site","args":null}' > "$w/site.json"
call '{"fn":"publish.archive","args":null}' > "$w/archive.json"
if [ -n "${RECORD:-}" ]; then
  cp "$w/site.json" "$RECORD/site.json"; cp "$w/archive.json" "$RECORD/archive.json"
  python3 - "$w/site.json" "$rs" <<'PY'
import sys
site = open(sys.argv[1], encoding="utf-8").read()
assert '"##' not in site, "site.json holds the raw string's end"
rs = open(sys.argv[2], encoding="utf-8").read()
head = rs.split('r##"', 1)[0]
open(sys.argv[2], "w", encoding="utf-8", newline="").write(head + 'r##"' + site + '"##;\n')
PY
fi
python3 - "$w" <<'PY'
import base64, json, sys
w = sys.argv[1]
steps = json.load(open(f"{w}/site.json"))["value"]["ok"]["steps"]
for i, s in enumerate(steps[1:4], start=2):
    open(f"{w}/step{i}", "w").write(s.split("\n", 1)[1])
tar = base64.b64decode(json.load(open(f"{w}/archive.json"))["value"]["ok"].split(":", 1)[1])
bad = bytearray(tar); bad[512 + 2] ^= 1  # inside the first file's content, not tar padding
open(f"{w}/changed.tar", "wb").write(bytes(bad))
PY
# The oracle: the committed texts and the index's hashes against the texts generated above.
cat > "$w/oracle.py" <<'PY'
import hashlib, json, subprocess, sys
repo, w = sys.argv[1], sys.argv[2]
def show(path):
    return subprocess.run(["git", "-C", repo, "cat-file", "-p", "HEAD:" + path], check=True, capture_output=True).stdout
index = json.loads(show("blog-based/index.json"))
got = {}
for p in index["posts"]:
    for v in p["versions"]:
        got[f"{p['id']}-{v['version']}"] = v["sha256"]
want = {"p1-1", "p2-1", "p3-1", "p3-2"}
assert set(got) == want, f"index versions {sorted(got)}"
for k in sorted(want):
    text = open(f"{w}/texts/{k}.txt", "rb").read()
    i, n = k.split("-")
    assert show(f"blog-based/posts/{i}/{n}.txt") == text, f"{k}: the committed text differs from the one written"
    assert got[k] == hashlib.sha256(text).hexdigest(), f"{k}: the index sha256 is not the text's"
PY
clone() {  # clone <name>: a fresh clone with autocrlf and a root `*.txt ident`
  DIR=$w/$1; mkdir "$DIR"; export DIR
  git -C "$DIR" init -q -b main
  git -C "$DIR" config core.autocrlf true
  git -C "$DIR" config user.email test@example.invalid; git -C "$DIR" config user.name test
  printf '*.txt ident\n' > "$DIR/.gitattributes"; git -C "$DIR" add .gitattributes; git -C "$DIR" commit -q -m root
}
export PAGE="$P"
steps() {  # steps <last step> [<path prefix>]: runs steps 2.. under $SH with a TMPDIR of its own
  mkdir -p "$w/tmp"
  for i in $(seq 2 "$1"); do
    TMPDIR=$w/tmp PATH=${2:-}$PATH "$SH" -c "$(cat "$w/step$i")" || fail "step $i"
  done
}
tmp_empty() { test -z "$(ls -A "$w/tmp")" || fail "temporary folders left behind by $1: $(ls -A "$w/tmp")"; }
grep -qx '[$]Id[$]' "$w/texts/p3-1.txt" || fail "no text holds a real \$Id\$ line"

# 1. The journey, with the oracle.
clone repo; steps 4; tmp_empty "steps 2 to 4"
# Every committed file is SHA256SUMS's (step 4 checked it); here the rest: nothing left over.
test -z "$(git -C "$DIR" status --porcelain)" || { echo "FAIL: files left in the clone:" >&2; git -C "$DIR" status --porcelain >&2; exit 1; }
n=$(git -C "$DIR" ls-files blog-based | wc -l | tr -d ' ')
test "$n" = 7 || fail "$n files committed, not 7"
git -C "$DIR" cat-file -p HEAD:blog-based/posts/p1/1.txt | grep -c "$(printf '\r')\$" | grep -qx 2502 \
  || fail "the CRLF text lost its CRs"
python3 -I "$w/oracle.py" "$DIR" "$w" || fail "the oracle disagrees with the commit"
# git's ident collapses `$Id: ... $` to `$Id$` on commit, so only a checkout shows whether the
# root `*.txt ident` applies under blog-based/ (it must not: blog-based/.gitattributes says -ident).
rm "$DIR/blog-based/posts/p3/1.txt"; git -C "$DIR" checkout -q -- blog-based/posts/p3/1.txt
grep -qx '[$]Id[$]' "$DIR/blog-based/posts/p3/1.txt" || fail "*.txt ident applies under blog-based/"
# The premise of the $Id$ check: without blog-based/.gitattributes, `*.txt ident` expands it.
clone ident; printf '$Id$\n' > "$DIR/t.txt"; git -C "$DIR" add t.txt; git -C "$DIR" commit -q -m t
rm "$DIR/t.txt"; git -C "$DIR" checkout -q -- t.txt
grep -q '^[$]Id: ' "$DIR/t.txt" || fail "this git does not expand \$Id\$: the \$Id\$ check proves nothing"

# 2. `base64 -d` refused, only `base64 -D` decodes (an old macOS or busybox without -d).
real=$(command -v base64); mkdir "$w/shim"
cat > "$w/shim/base64" <<EOF
#!/bin/sh
case \${1:-} in
  -d) echo "base64: illegal option -- d" >&2; exit 1;;
  -D) echo used >> "$w/shim.log"; shift; exec "$real" -d "\$@";;
  *) exec "$real" "\$@";;
esac
EOF
chmod +x "$w/shim/base64"
clone shimmed; steps 4 "$w/shim:"; tmp_empty "steps 2 to 4 with base64 -D"
test -s "$w/shim.log" || fail "the base64 -D fallback did not run"
python3 -I "$w/oracle.py" "$DIR" "$w" || fail "the oracle disagrees with the commit (base64 -D)"

# 3. A renormalising clone: step 4 refuses what step 3 committed.
clone renorm; printf '* text=auto eol=lf\n' > "$DIR/.git/info/attributes"
steps 3
TMPDIR=$w/tmp "$SH" -c "$(cat "$w/step4")" 2> "$w/err" && fail "step 4 passed a commit that renormalised the texts"
grep -q "a committed file differs from SHA256SUMS: do not push" "$w/err" || { cat "$w/err" >&2; fail "step 4's refusal does not name the mismatch"; }
tmp_empty "step 4 refusing"

# 4. A Download with a changed byte: step 2 refuses and writes nothing.
clone tampered
if SITE_TAR=$w/changed.tar PAGE= TMPDIR=$w/tmp "$SH" -c "$(cat "$w/step2")" 2> "$w/err"; then fail "step 2 took a changed Download"; fi
grep -q "does not match site" "$w/err" || { cat "$w/err" >&2; fail "a changed Download is not named"; }
test -z "$(ls -A "$DIR" | grep -v '^[.]git' || true)" || fail "step 2 wrote files from a changed Download"
test -z "$(git -C "$DIR" ls-files blog-based)" || fail "step 2 wrote files from a changed Download"
tmp_empty "step 2 refusing"
echo "ok regress_S219_archive_roundtrip ($SH)"
