#!/bin/sh
# regress_S461_old_stable_toolchain: a stable rustc that predates wasm32-wasip3 must still end with watane-dev at the CI pin.
set -eu
root=${ROOT:-$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)}
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/project/.github/workflows" "$tmp/project/wit" "$tmp/bin" "$tmp/cargo/bin" "$tmp/home"
cp "$root/.github/workflows/factory-ci.yml" "$tmp/project/.github/workflows/"
touch "$tmp/project/wit/world.wit"
tag=$(sed -n 's/^ *WATANE_TAG: *\(v[0-9A-Za-z.-]*\).*/\1/p' "$tmp/project/.github/workflows/factory-ci.yml" | head -1)
sha=$(sed -n 's/^ *WATANE_LINUX_SHA256: *\([0-9a-f]*\).*/\1/p' "$tmp/project/.github/workflows/factory-ci.yml" | head -1)
bundle="$tmp/home/.local/watane/watane-${tag#v}-x86_64-unknown-linux-gnu-$sha/bin"
mkdir -p "$bundle"
cat > "$tmp/bin/rustup" <<'S'
#!/bin/sh
case "$*" in
  update*|"toolchain install"*) touch "$NEW" ;;
  "target add"*) [ -f "$NEW" ] || { echo "error: toolchain '1.97.0-x86_64-unknown-linux-gnu' has no prebuilt artifacts available for target 'wasm32-wasip3'" >&2; exit 1; } ;;
esac
S
printf '#!/bin/sh\necho watane\n' > "$bundle/watane"
cat > "$bundle/watane-dev" <<'S'
#!/bin/sh
case "$1" in
  --version) echo "watane-dev ${EXPECTED_TAG#v}" ;;
  doctor) echo '{"ok":true}' ;;
esac
S
chmod +x "$tmp/bin/rustup" "$bundle/"*
NEW="$tmp/new" EXPECTED_TAG="$tag" HOME="$tmp/home" CARGO_HOME="$tmp/cargo" PATH="$tmp/bin:$PATH" \
  CLAUDE_CODE_REMOTE=true CLAUDE_PROJECT_DIR="$tmp/project" sh "$root/.claude/factory/cloud-setup.sh" 2>"$tmp/err" \
  || { echo "FAIL cloud-setup exited $? on an old stable toolchain; stderr: $(cat "$tmp/err")"; exit 1; }
[ -f "$tmp/new" ] || { echo 'FAIL cloud-setup did not update old stable'; exit 1; }
[ "$(EXPECTED_TAG="$tag" "$tmp/cargo/bin/watane-dev" --version)" = "watane-dev ${tag#v}" ]
