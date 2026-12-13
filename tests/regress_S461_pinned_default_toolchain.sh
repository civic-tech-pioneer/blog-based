#!/bin/sh
# AC1 (#72 P2.1): an old stable is updated, selected as default, then given both Wasm targets.
set -eu
root=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/project/.github/workflows" "$tmp/project/wit" "$tmp/bin" "$tmp/cargo/bin" "$tmp/home"
cp "$root/.github/workflows/factory-ci.yml" "$tmp/project/.github/workflows/"
touch "$tmp/project/wit/world.wit"
tag=$(sed -n 's/^ *WATANE_TAG: *\(v[0-9A-Za-z.-]*\).*/\1/p' "$tmp/project/.github/workflows/factory-ci.yml" | head -1)
sha=$(sed -n 's/^ *WATANE_LINUX_SHA256: *\([0-9a-f]*\).*/\1/p' "$tmp/project/.github/workflows/factory-ci.yml" | head -1)
bundle="$tmp/home/.local/watane/watane-${tag#v}-x86_64-unknown-linux-gnu-$sha"
mkdir -p "$bundle/bin" "$bundle/share/watane-dev/vendor"
cat > "$tmp/bin/rustup" <<'EOF'
#!/bin/sh
echo "$*" >> "$LOG"
case "$*" in
  'target list --installed') echo wasm32-wasip2 ;;
  'target add wasm32-wasip2 wasm32-wasip3')
    [ -f "$DEFAULT" ] || { echo 'old stable lacks wasip3' >&2; exit 1; } ;;
  'default stable') touch "$DEFAULT" ;;
esac
EOF
printf '#!/bin/sh\nexit 0\n' > "$bundle/bin/watane"
cat > "$bundle/bin/watane-dev" <<'EOF'
#!/bin/sh
case "$*" in
  --version) echo "watane-dev ${EXPECTED_TAG#v}" ;;
  'doctor --json') echo '{"ok":true}' ;;
esac
EOF
chmod +x "$tmp/bin/rustup" "$bundle/bin/"*
LOG="$tmp/log" DEFAULT="$tmp/default" EXPECTED_TAG="$tag" HOME="$tmp/home" CARGO_HOME="$tmp/cargo" PATH="$tmp/bin:$PATH" \
  CODEX_ENVIRONMENT_ID=test CLAUDE_PROJECT_DIR="$tmp/project" sh "$root/.claude/factory/cloud-setup.sh" >"$tmp/out" 2>"$tmp/err"
[ -f "$tmp/default" ] || { echo 'FAIL stable was not made default'; exit 1; }
grep -q '^update stable$' "$tmp/log"
grep -q '^default stable$' "$tmp/log"
[ "$(EXPECTED_TAG="$tag" "$tmp/cargo/bin/watane-dev" --version)" = "watane-dev ${tag#v}" ]
! grep -q 'old stable lacks wasip3' "$tmp/err" || { echo 'FAIL raw rustup error leaked on success'; exit 1; }
