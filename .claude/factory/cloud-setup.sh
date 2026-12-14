#!/bin/sh
# SessionStart hook: use CI's release pin for a working watane-dev and watane on Linux.
# The release includes the crate allowlist; doctor verifies the complete gate toolchain.
# Accepted R2.1: setup updates the container's global stable Rust toolchain.
# Accepted R2.2: an apparently complete cached DEST is trusted without a fresh checksum.
# Accepted R2.3: CI builds from the tag while cloud setup uses its SHA-pinned archive; the two are not tied.
# Limit: a non-x86_64 Linux cloud has no pinned archive and fails hard.
set -u
[ "${CLAUDE_CODE_REMOTE:-}" = true ] || [ -n "${CODEX_ENVIRONMENT_ID:-}" ] || exit 0
cd "${CLAUDE_PROJECT_DIR:-.}" || { echo "cloud-setup: cannot enter project" >&2; exit 1; }
[ -f wit/world.wit ] || exit 0
CI=.github/workflows/factory-ci.yml
TAG=$(sed -n 's/^ *WATANE_TAG: *\(v[0-9A-Za-z.-]*\).*/\1/p' "$CI" | head -1)
SHA=$(sed -n 's/^ *WATANE_LINUX_SHA256: *\([0-9a-f]*\).*/\1/p' "$CI" | head -1)
[ -n "$TAG" ] && printf '%s\n' "$SHA" | grep -Eq '^[0-9a-f]{64}$' || {
  echo "cloud-setup: missing WATANE_TAG or WATANE_LINUX_SHA256 in $CI" >&2; exit 1;
}
VERSION=${TAG#v}
[ "$(uname -s)-$(uname -m)" = Linux-x86_64 ] || {
  echo "cloud-setup: no pinned release archive for $(uname -s)-$(uname -m)" >&2; exit 1;
}
TARGETS=$(rustup target list --installed 2>/dev/null) || TARGETS=
if ! { printf '%s\n' "$TARGETS" | grep -qx wasm32-wasip2 &&
       printf '%s\n' "$TARGETS" | grep -qx wasm32-wasip3; }; then
  if ! rustup target add wasm32-wasip2 wasm32-wasip3 >/dev/null 2>&1; then
    echo "cloud-setup: updating stable Rust for wasm32-wasip3" >&2
    rustup update stable || { echo "cloud-setup: rustup update stable failed" >&2; exit 1; }
    rustup default stable || { echo "cloud-setup: cannot select updated stable Rust" >&2; exit 1; }
    rustup target add wasm32-wasip2 wasm32-wasip3 || {
      echo "cloud-setup: Wasm targets are unavailable after updating stable Rust" >&2; exit 1;
    }
  fi
fi
BIN=${CARGO_HOME:-$HOME/.cargo}/bin
ROOT=$HOME/.local/watane
ARCH=watane-$VERSION-x86_64-unknown-linux-gnu
DEST=$ROOT/$ARCH-$SHA
mkdir -p "$BIN" "$ROOT" || { echo "cloud-setup: cannot create install directories" >&2; exit 1; }
if [ ! -x "$DEST/bin/watane-dev" ] || [ ! -x "$DEST/bin/watane" ]; then
  TMP=$(mktemp -d) || { echo "cloud-setup: cannot create download directory" >&2; exit 1; }
  trap 'rm -rf "$TMP"' EXIT
  URL=https://github.com/civic-tech-pioneer/watane/releases/download/$TAG/$ARCH.tar.gz
  curl -fLsS --retry 2 -o "$TMP/$ARCH.tar.gz" "$URL" || {
    echo "cloud-setup: could not download $URL" >&2; exit 1;
  }
  (cd "$TMP" && printf '%s  %s\n' "$SHA" "$ARCH.tar.gz" | sha256sum -c - >/dev/null) || {
    echo "cloud-setup: release archive checksum failed" >&2; exit 1;
  }
  tar xzf "$TMP/$ARCH.tar.gz" -C "$TMP" || {
    echo "cloud-setup: could not extract release archive" >&2; exit 1;
  }
  [ -x "$TMP/$ARCH/bin/watane-dev" ] && [ -x "$TMP/$ARCH/bin/watane" ] || {
    echo "cloud-setup: release archive lacks watane-dev or watane" >&2; exit 1;
  }
  if [ -e "$DEST" ]; then
    rm -rf "$DEST" || { echo "cloud-setup: cannot remove partial install" >&2; exit 1; }
  fi
  mv "$TMP/$ARCH" "$DEST" || { echo "cloud-setup: cannot install release archive" >&2; exit 1; }
fi
for tool in "$DEST/bin/watane" "$DEST/bin/watane-dev"; do
  ln -sf "$tool" "$BIN/" || { echo "cloud-setup: cannot link $tool" >&2; exit 1; }
done
export PATH="$BIN:$PATH"
FOUND=$(watane-dev --version 2>&1) || { echo "cloud-setup: watane-dev cannot start: $FOUND" >&2; exit 1; }
[ "$FOUND" = "watane-dev $VERSION" ] || {
  echo "cloud-setup: expected watane-dev $VERSION, got $FOUND" >&2; exit 1;
}
DOCTOR=$(watane-dev doctor --json 2>&1) || {
  echo "cloud-setup: watane-dev doctor failed: $DOCTOR" >&2; exit 1;
}
printf '%s\n' "$DOCTOR" | python3 -c 'import json,sys; sys.exit(0 if json.load(sys.stdin)["ok"] else 1)' || {
  echo "cloud-setup: watane-dev doctor is not ok: $DOCTOR" >&2; exit 1;
}
