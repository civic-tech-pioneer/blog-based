#!/bin/sh
# #68: cloud setup consumes the CI tag and verifies the installed tool.
set -eu
root=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/project/.github/workflows" "$tmp/project/wit" "$tmp/bin" "$tmp/cargo/bin"
cp "$root/.github/workflows/factory-ci.yml" "$tmp/project/.github/workflows/"
tag=$(sed -n 's/^ *WATANE_TAG: *\(v[0-9A-Za-z.-]*\).*/\1/p' "$tmp/project/.github/workflows/factory-ci.yml" | head -1)
touch "$tmp/project/wit/world.wit"
cat > "$tmp/bin/rustup" <<'EOF'
#!/bin/sh
echo "$*" >> "$LOG"
EOF
cat > "$tmp/bin/cargo" <<'EOF'
#!/bin/sh
echo "$*" >> "$LOG"
echo installed > "$READY"
EOF
cat > "$tmp/cargo/bin/watane-dev" <<'EOF'
#!/bin/sh
[ -f "$READY" ] && echo "watane-dev ${EXPECTED_TAG#v}" || echo 'watane-dev 0.0.0'
EOF
chmod +x "$tmp/bin/"* "$tmp/cargo/bin/"*
LOG="$tmp/log" READY="$tmp/ready" EXPECTED_TAG="$tag" CARGO_HOME="$tmp/cargo" PATH="$tmp/bin:$PATH" CODEX_ENVIRONMENT_ID=test CLAUDE_PROJECT_DIR="$tmp/project" sh "$root/.claude/factory/cloud-setup.sh"
grep -q -- "--tag $tag watane-dev watane-host" "$tmp/log" || { echo "FAIL cloud-setup installs no watane-host (CI: watane-dev watane-host)"; exit 1; }
grep -q 'wasm32-wasip2 wasm32-wasip3' "$tmp/log"
LOG="$tmp/log" READY="$tmp/ready" EXPECTED_TAG="$tag" CARGO_HOME="$tmp/cargo" PATH="$tmp/bin:$PATH" CODEX_ENVIRONMENT_ID=test CLAUDE_PROJECT_DIR="$tmp/project" sh "$root/.claude/factory/cloud-setup.sh"
[ "$(grep -c '^install ' "$tmp/log")" -eq 1 ]
