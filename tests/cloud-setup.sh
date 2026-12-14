#!/bin/sh
# #68: both cloud entry points produce the pinned tool and a passing doctor; failures explain why.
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
  "target add"*) [ "${FAIL_TARGETS:-}" != 1 ] || { echo 'target add failed' >&2; exit 1; } ;;
  "update stable") [ "${FAIL_UPDATE:-}" != 1 ] || { echo 'update stable failed' >&2; exit 1; } ;;
esac
EOF
printf '#!/bin/sh\nexit 0\n' > "$bundle/bin/watane"
cat > "$bundle/bin/watane-dev" <<'EOF'
#!/bin/sh
case "$*" in
  --version) [ "${WRONG_VERSION:-}" = 1 ] && echo 'watane-dev 0.0.0' || echo "watane-dev ${EXPECTED_TAG#v}" ;;
  'doctor --json')
    echo doctor >> "$LOG"
    if [ "${DOCTOR_BAD:-}" = 1 ] || [ ! -x "$CARGO_HOME/bin/watane" ] || [ ! -d "$BUNDLE/share/watane-dev/vendor" ]; then
      echo '{"ok":false}'; exit 1
    fi
    echo '{"ok":true}' ;;
esac
EOF
chmod +x "$tmp/bin/rustup" "$bundle/bin/"*
run_setup() {
  HOME="$tmp/home" CARGO_HOME="$tmp/cargo" PATH="$tmp/bin:$PATH" LOG="$tmp/log" \
    EXPECTED_TAG="$tag" BUNDLE="$bundle" CLAUDE_PROJECT_DIR="$tmp/project" \
    CODEX_ENVIRONMENT_ID="$1" CLAUDE_CODE_REMOTE="$2" sh "$root/.claude/factory/cloud-setup.sh"
}
run_setup test ''
[ -L "$tmp/cargo/bin/watane" ] && [ -L "$tmp/cargo/bin/watane-dev" ]
[ "$(EXPECTED_TAG="$tag" "$tmp/cargo/bin/watane-dev" --version)" = "watane-dev ${tag#v}" ]
grep -q 'wasm32-wasip2 wasm32-wasip3' "$tmp/log"
[ "$(grep -c '^doctor$' "$tmp/log")" -eq 1 ]
run_setup '' true
[ "$(grep -c '^doctor$' "$tmp/log")" -eq 2 ]

if WRONG_VERSION=1 run_setup test '' 2>"$tmp/err"; then echo 'FAIL accepted wrong version'; exit 1; fi
grep -q 'expected watane-dev' "$tmp/err"
if FAIL_TARGETS=1 FAIL_UPDATE=1 run_setup test '' 2>"$tmp/err"; then echo 'FAIL ignored rustup failure'; exit 1; fi
grep -q 'cloud-setup: rustup update stable failed' "$tmp/err" || { echo 'FAIL no setup error on failed update'; exit 1; }
if DOCTOR_BAD=1 run_setup test '' 2>"$tmp/err"; then echo 'FAIL ignored doctor failure'; exit 1; fi
grep -q 'doctor failed' "$tmp/err"
sh "$root/tests/cloud-setup-download.sh"
sh "$root/tests/regress_S461_old_stable_toolchain.sh"
sh "$root/tests/regress_S461_pinned_default_toolchain.sh"
