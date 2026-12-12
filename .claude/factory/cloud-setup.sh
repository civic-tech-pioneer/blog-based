#!/bin/sh
# .claude/factory/cloud-setup.sh: SessionStart hook (.claude/settings.json). Readies an Anthropic cloud
# container for a mod's gate: the Wasm target and watane-dev at the version the project's CI pins
# (.github/workflows/factory-ci.yml, WATANE_TAG), so a cloud session tests what CI tests.
# Does nothing on the Mac, or in a project with no mod code yet.
[ "${CLAUDE_CODE_REMOTE:-}" = true ] || [ -n "${CODEX_ENVIRONMENT_ID:-}" ] || exit 0
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0
[ -f wit/world.wit ] || exit 0
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
rustup target add wasm32-wasip2 wasm32-wasip3 >/dev/null 2>&1
CI=.github/workflows/factory-ci.yml
TAG=$(sed -n 's/^ *WATANE_TAG: *\(v[0-9A-Za-z.-]*\).*/\1/p' "$CI" | head -1)
[ -n "$TAG" ] || { echo "cloud-setup: no WATANE_TAG in $CI" >&2; exit 1; }
VERSION=${TAG#v}
watane-dev --version 2>/dev/null | grep -q " $VERSION\$" && exit 0
cargo install --locked --force --git https://github.com/civic-tech-pioneer/watane --tag "$TAG" watane-dev || exit 1
watane-dev --version | grep -q " $VERSION\$"
