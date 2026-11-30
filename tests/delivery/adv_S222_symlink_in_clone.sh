#!/bin/sh
# tests/delivery/adv_S222_symlink_in_clone.sh: B4. A committed symlink blog-based -> outside the clone.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
w=$(mktemp -d); trap 'kill $pid 2>/dev/null; rm -rf "$w"' EXIT
python3 "$here/serve.py" "$here/recorded" 8771 & pid=$!
up=
for _ in $(seq 1 50); do
  if curl -s -o /dev/null "http://127.0.0.1:8771/"; then up=1; break; fi
  sleep 0.2
done
[ -n "$up" ] || { echo "FAIL adv_S222_symlink_in_clone: serve.py did not answer" >&2; exit 1; }
python3 - "$w" "$here/recorded/site.json" <<'PY'
import json, sys
steps = json.load(open(sys.argv[2]))["value"]["ok"]["steps"]
open(sys.argv[1] + "/step2", "w").write(steps[1].split("\n", 1)[1])
PY
outside=$w/outside; mkdir "$outside"
DIR=$w/repo; mkdir "$DIR"; git -C "$DIR" init -q -b main
ln -s "$outside" "$DIR/blog-based"
export PAGE=http://127.0.0.1:8771 DIR
if sh -c "$(cat "$w/step2")" 2> "$w/err"; then cat "$w/err" >&2; echo "FAIL adv_S222_symlink_in_clone: step 2 succeeded" >&2; exit 1; fi
grep -q "at blog-based: blog-based (do not push)" "$w/err" || { cat "$w/err" >&2; echo "FAIL adv_S222_symlink_in_clone: the refusal is not named" >&2; exit 1; }
if [ -n "$(ls -A "$outside")" ]; then echo "FAIL adv_S222_symlink_in_clone: step 2 wrote outside the clone" >&2; exit 1; fi
echo "ok adv_S222_symlink_in_clone"
