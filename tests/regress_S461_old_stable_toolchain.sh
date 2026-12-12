#!/bin/sh
# regress_S461_old_stable_toolchain: a stable rustc that predates wasm32-wasip3 must still end with watane-dev at the CI pin.
set -eu
root=${ROOT:-$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)}
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/project/.github/workflows" "$tmp/project/wit" "$tmp/bin" "$tmp/cargo/bin"
cp "$root/.github/workflows/factory-ci.yml" "$tmp/project/.github/workflows/"
touch "$tmp/project/wit/world.wit"
tag=$(sed -n 's/^ *WATANE_TAG: *\(v[0-9A-Za-z.-]*\).*/\1/p' "$tmp/project/.github/workflows/factory-ci.yml" | head -1)
cat > "$tmp/bin/rustup" <<'S'
#!/bin/sh
case "$*" in
  update*|"toolchain install"*) touch "$NEW" ;;
  "target add"*) [ -f "$NEW" ] || { echo "error: toolchain '1.97.0-x86_64-unknown-linux-gnu' has no prebuilt artifacts available for target 'wasm32-wasip3'" >&2; exit 1; } ;;
esac
S
printf '#!/bin/sh\necho installed > "$READY"\n' > "$tmp/bin/cargo"
printf '#!/bin/sh\n[ -f "$READY" ] && echo "watane-dev ${EXPECTED_TAG#v}" || exit 127\n' > "$tmp/cargo/bin/watane-dev"
chmod +x "$tmp/bin/"* "$tmp/cargo/bin/"*
NEW="$tmp/new" READY="$tmp/ready" EXPECTED_TAG="$tag" CARGO_HOME="$tmp/cargo" PATH="$tmp/bin:$PATH" \
  CLAUDE_CODE_REMOTE=true CLAUDE_PROJECT_DIR="$tmp/project" sh "$root/.claude/factory/cloud-setup.sh" 2>"$tmp/err" \
  || { echo "FAIL cloud-setup exited $? on an old stable toolchain; stderr: $(cat "$tmp/err")"; exit 1; }
[ "$(READY="$tmp/ready" EXPECTED_TAG="$tag" "$tmp/cargo/bin/watane-dev" --version)" = "watane-dev ${tag#v}" ]
