#!/bin/sh
# tests/delivery/regress_S224_steps_refuse.sh [<shell>] [<recorded folder>]: steps 2 to 4 of the
# recorded steps say what to do (TECHNICAL 5.11, B4; #22, #24, #25). On the recorded answers:
# - step 4 refuses a commit that lacks a listed file (here one that .gitignore kept out), with
#   "<path> is not committed: do not push";
# - step 2 names a stale Download (a changed byte inside a file): "download blog-based-site.tar again";
# - step 4 refuses an unset DIR: "set DIR to the clone";
# - S231 (#34 P2.4): step 2 prints "site.tar: OK", no temporary path; a step-4 refusal is followed by
#   "nothing was pushed; if step 3 made a commit, git -C "<DIR>" reset --soft HEAD~1 undoes it".
set -eu
SH=${1:-sh}
here=$(cd "$(dirname "$0")" && pwd)
rec=${2:-$here/recorded}
w=$(mktemp -d); trap 'rm -rf "$w"' EXIT
python3 - "$w" "$rec" <<'PY'
import base64, json, sys
w, rec = sys.argv[1], sys.argv[2]
steps = json.load(open(rec + "/site.json"))["value"]["ok"]["steps"]
for i in (2, 3, 4):
    open(f"{w}/step{i}", "w").write(steps[i - 1].split("\n", 1)[1])
tar = base64.b64decode(json.load(open(rec + "/archive.json"))["value"]["ok"].split(":", 1)[1])
open(w + "/site.tar", "wb").write(tar)
bad = bytearray(tar); bad[512 + 2] ^= 1  # inside the first file's content, not tar padding
open(w + "/changed.tar", "wb").write(bytes(bad))
PY
fail() { echo "FAIL regress_S224_steps_refuse ($SH): $1" >&2; exit 1; }
DIR=$w/repo; mkdir "$DIR"
git -C "$DIR" init -q -b main
git -C "$DIR" config user.email test@example.invalid; git -C "$DIR" config user.name test
printf 'blog-based/posts/p2/\n' > "$DIR/.gitignore"; git -C "$DIR" add .gitignore; git -C "$DIR" commit -q -m root
export DIR PAGE= SITE_TAR=$w/site.tar
"$SH" -c "$(cat "$w/step2")" 2> "$w/err" || { cat "$w/err" >&2; fail "step 2"; }
grep -qx "site.tar: OK" "$w/err" || { cat "$w/err" >&2; fail "step 2 does not say site.tar: OK"; }
! grep -q "/site.tar" "$w/err" || { cat "$w/err" >&2; fail "step 2 prints a temporary path"; }
"$SH" -c "$(cat "$w/step3")" 2> "$w/err" || { cat "$w/err" >&2; fail "step 3"; }
! "$SH" -c "$(cat "$w/step4")" 2> "$w/err" || fail "step 4 passed a commit without an ignored listed file"
grep -qx "blog-based/posts/p2/1.txt is not committed: do not push" "$w/err" || { cat "$w/err" >&2; fail "step 4 does not name the file that is not committed"; }
grep -qxF "nothing was pushed; if step 3 made a commit, git -C \"$DIR\" reset --soft HEAD~1 undoes it" "$w/err" || { cat "$w/err" >&2; fail "step 4 does not say how to undo step 3's commit"; }
! SITE_TAR=$w/changed.tar "$SH" -c "$(cat "$w/step2")" 2> "$w/err" || fail "step 2 took a changed Download"
grep -q "download blog-based-site.tar again" "$w/err" || { cat "$w/err" >&2; fail "a stale Download is not told to download again"; }
! env -u DIR "$SH" -c "$(cat "$w/step4")" 2> "$w/err" || fail "step 4 ran without DIR"
grep -q "set DIR to the clone" "$w/err" || { cat "$w/err" >&2; fail "step 4 does not ask for DIR"; }
echo "ok regress_S224_steps_refuse ($SH)"
