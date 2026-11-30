#!/bin/sh
# tests/ui/run.sh [<ui folder>]: runs every page regression test (tests/ui/regress_*.js) against the
# page in <ui folder> (default: the mod's ui/; a relative folder is read from where it is run, e.g.
# `tests/ui/run.sh ui/` from the repo root). Needs `require('playwright')` to resolve: here
# (tests/ui/node_modules, after `npm ci` in tests/ui) or from the environment. Exits 1 if any fails.
set -u
if [ $# -gt 0 ] && [ ! -d "$1" ]; then echo "no such ui folder: $1"; exit 1; fi
status=0
for t in "$(dirname "$0")"/regress_*.js; do
  node "$t" "$@" || status=1
done
exit $status
