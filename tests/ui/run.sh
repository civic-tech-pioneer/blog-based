#!/bin/sh
# tests/ui/run.sh [<ui folder>]: runs every page regression test (tests/ui/regress_*.js) against the
# page in <ui folder> (default: the mod's ui/). Needs `require('playwright')` to resolve: here
# (tests/ui/node_modules, after `npm ci` in tests/ui) or from the environment. Exits 1 if any fails.
set -u
cd "$(dirname "$0")" || exit 2
status=0
for t in regress_*.js; do
  node "$t" "$@" || status=1
done
exit $status
