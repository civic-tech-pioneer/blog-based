#!/bin/sh
# A tiny release fixture exercises archive download, checksum, extraction and doctor.
set -eu
root=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/project/.github/workflows" "$tmp/project/wit" "$tmp/bin" "$tmp/cargo/bin" "$tmp/release"
cp "$root/.github/workflows/factory-ci.yml" "$tmp/project/.github/workflows/"
touch "$tmp/project/wit/world.wit"
tag=$(sed -n 's/^ *WATANE_TAG: *\(v[0-9A-Za-z.-]*\).*/\1/p' "$tmp/project/.github/workflows/factory-ci.yml" | head -1)
arch=watane-${tag#v}-x86_64-unknown-linux-gnu
mkdir -p "$tmp/release/$arch/bin" "$tmp/release/$arch/share/watane-dev/vendor"
printf '#!/bin/sh\nexit 0\n' > "$tmp/release/$arch/bin/watane"
cat > "$tmp/release/$arch/bin/watane-dev" <<'EOF'
#!/bin/sh
case "$*" in
  --version) echo "watane-dev ${EXPECTED_TAG#v}" ;;
  'doctor --json') [ -x "$CARGO_HOME/bin/watane" ] && echo '{"ok":true}' || { echo '{"ok":false}'; exit 1; } ;;
esac
EOF
chmod +x "$tmp/release/$arch/bin/"*
tar czf "$tmp/release.tar.gz" -C "$tmp/release" "$arch"
sha=$(sha256sum "$tmp/release.tar.gz" | cut -d' ' -f1)
sed -i "s/^  WATANE_LINUX_SHA256: .*/  WATANE_LINUX_SHA256: $sha/" "$tmp/project/.github/workflows/factory-ci.yml"
printf '#!/bin/sh\nexit 0\n' > "$tmp/bin/rustup"
cat > "$tmp/bin/curl" <<'EOF'
#!/bin/sh
while [ "$#" -gt 0 ]; do
  if [ "$1" = -o ]; then shift; out=$1; fi
  shift
done
cp "$FAKE_ARCHIVE" "$out"
EOF
chmod +x "$tmp/bin/"*
run_setup() {
  HOME="$1" CARGO_HOME="$2" PATH="$tmp/bin:$PATH" EXPECTED_TAG="$tag" FAKE_ARCHIVE="$3" \
    CODEX_ENVIRONMENT_ID=test CLAUDE_PROJECT_DIR="$tmp/project" sh "$root/.claude/factory/cloud-setup.sh"
}
run_setup "$tmp/home" "$tmp/cargo" "$tmp/release.tar.gz" >"$tmp/out" 2>"$tmp/err"
[ -L "$tmp/cargo/bin/watane" ] && [ -L "$tmp/cargo/bin/watane-dev" ]
# AC3 (#83 P1.5): checksum verification should not write an OK line on success.
[ ! -s "$tmp/out" ] || { echo 'FAIL successful cold setup wrote to stdout'; exit 1; }
# AC1 (#83 P1.2): a warm DEST with only watane-dev must be replaced, not trusted.
mkdir -p "$tmp/warm-home/.local/watane/$arch-$sha/bin"
cp "$tmp/release/$arch/bin/watane-dev" "$tmp/warm-home/.local/watane/$arch-$sha/bin/"
run_setup "$tmp/warm-home" "$tmp/warm-cargo" "$tmp/release.tar.gz" >"$tmp/out" 2>"$tmp/err" || {
  echo 'FAIL incomplete warm install was not repaired'; exit 1;
}
[ -x "$tmp/warm-home/.local/watane/$arch-$sha/bin/watane" ] || { echo 'FAIL warm install lacks watane'; exit 1; }
# AC2 (#72 P2.3): a partial prior install is replaced, and unrelated binaries stay unlinked.
printf '#!/bin/sh\nexit 0\n' > "$tmp/release/$arch/bin/unrelated"
chmod +x "$tmp/release/$arch/bin/unrelated"
tar czf "$tmp/release.tar.gz" -C "$tmp/release" "$arch"
partial_sha=$(sha256sum "$tmp/release.tar.gz" | cut -d' ' -f1)
sed -i "s/^  WATANE_LINUX_SHA256: .*/  WATANE_LINUX_SHA256: $partial_sha/" "$tmp/project/.github/workflows/factory-ci.yml"
mkdir -p "$tmp/partial-home/.local/watane/$arch-$partial_sha"
run_setup "$tmp/partial-home" "$tmp/partial-cargo" "$tmp/release.tar.gz" >"$tmp/out" 2>"$tmp/err"
[ -L "$tmp/partial-cargo/bin/watane" ] && [ -L "$tmp/partial-cargo/bin/watane-dev" ]
[ ! -e "$tmp/partial-cargo/bin/unrelated" ] || { echo 'FAIL linked an unrelated binary'; exit 1; }
printf x >> "$tmp/release.tar.gz"
if run_setup "$tmp/bad-home" "$tmp/bad-cargo" "$tmp/release.tar.gz" >"$tmp/out" 2>"$tmp/err"; then
  echo 'FAIL accepted a release archive with the wrong checksum'; exit 1
fi
grep -q 'release archive checksum failed' "$tmp/err"
[ ! -e "$tmp/bad-cargo/bin/watane-dev" ]
