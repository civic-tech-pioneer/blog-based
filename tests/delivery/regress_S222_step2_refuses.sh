#!/bin/sh
# tests/delivery/regress_S222_step2_refuses.sh [<shell>]: step 2 of the recorded steps (TECHNICAL 5.11, B4).
# - starts from the Download, blog-based-site.tar, given as SITE_TAR with PAGE empty, and writes the 7 files;
# - refuses a changed Download, an empty DIR, an empty PAGE without SITE_TAR, a page it cannot reach,
#   and a clone whose blog-based/ holds a link or a path of the wrong kind, and then writes nothing.
set -eu
SH=${1:-sh}
here=$(cd "$(dirname "$0")" && pwd)
w=$(mktemp -d); trap 'rm -rf "$w"' EXIT
python3 - "$w" "$here/recorded" <<'PY'
import base64, json, sys
w, rec = sys.argv[1], sys.argv[2]
steps = json.load(open(rec + "/site.json"))["value"]["ok"]["steps"]
open(w + "/step2", "w").write(steps[1].split("\n", 1)[1])
archive = json.load(open(rec + "/archive.json"))["value"]["ok"]
tar = base64.b64decode(archive.split(":", 1)[1])
open(w + "/blog-based-site.tar", "wb").write(tar)
bad = bytearray(tar); bad[600] ^= 1
open(w + "/changed.tar", "wb").write(bytes(bad))
PY
fail() { echo "FAIL regress_S222_step2_refuses ($SH): $1" >&2; exit 1; }
fresh() { rm -rf "$w/repo" "$w/outside"; mkdir "$w/repo" "$w/outside"; git -C "$w/repo" init -q -b main; }
step2() { PAGE=$1 DIR=$2 SITE_TAR=$3 "$SH" -c "$(cat "$w/step2")" 2> "$w/err"; }
nothing() { test -z "$(ls -A "$w/repo" | grep -v '^[.]git$' || true)" && test -z "$(ls -A "$w/outside")"; }

fresh; step2 "" "$w/repo" "$w/blog-based-site.tar" || { cat "$w/err" >&2; fail "the Download was refused"; }
test "$(cd "$w/repo" && find blog-based -type f | wc -l | tr -d ' ')" = 7 || fail "the Download did not give 7 files"
(cd "$w/repo" && sha256sum -c blog-based/SHA256SUMS >/dev/null 2>&1 || shasum -a 256 -c blog-based/SHA256SUMS >/dev/null) \
  || fail "the files from the Download do not match SHA256SUMS"

fresh; ! step2 "" "$w/repo" "$w/changed.tar" || fail "a changed Download was taken"
nothing || fail "a changed Download wrote files"
grep -q "does not match site" "$w/err" || fail "a changed Download is not named"

fresh; ! (cd "$w/repo" && step2 "" "" "$w/blog-based-site.tar") || fail "an empty DIR was taken"
grep -q "DIR is empty" "$w/err" || fail "an empty DIR is not named"
fresh; ! step2 "" "$w/repo" "" || fail "an empty PAGE without SITE_TAR was taken"
grep -q "PAGE is empty" "$w/err" || fail "an empty PAGE is not named"
fresh; ! step2 "http://127.0.0.1:9" "$w/repo" "" || fail "a page that cannot be reached was taken"
grep -q "cannot reach the page at http://127.0.0.1:9" "$w/err" || fail "a page that cannot be reached is not named"

# A link or a path of the wrong kind anywhere step 2 would write: nothing is written.
for case in top-link posts-link file-link index-folder posts-file; do
  fresh; mkdir -p "$w/repo/blog-based"
  case $case in
    top-link) rmdir "$w/repo/blog-based"; ln -s "$w/outside" "$w/repo/blog-based";;
    posts-link) ln -s "$w/outside" "$w/repo/blog-based/posts";;
    file-link) mkdir -p "$w/repo/blog-based/posts/p1"; ln -s "$w/outside/x" "$w/repo/blog-based/posts/p1/1.txt";;
    index-folder) mkdir "$w/repo/blog-based/index.json";;
    posts-file) : > "$w/repo/blog-based/posts";;
  esac
  before=$(cd "$w/repo" && find blog-based | sort)
  ! step2 "" "$w/repo" "$w/blog-based-site.tar" || fail "$case was taken"
  test "$before" = "$(cd "$w/repo" && find blog-based | sort)" && test -z "$(ls -A "$w/outside")" || fail "$case: step 2 wrote"
  grep -q "do not push" "$w/err" || fail "$case is not named"
done
echo "ok regress_S222_step2_refuses ($SH)"
