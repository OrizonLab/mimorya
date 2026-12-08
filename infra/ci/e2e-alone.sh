#!/usr/bin/env bash
# Runs each end-to-end file of a group alone, each against a start of the
# API of its own (ADR-199, ADR-253): a file that passes only after others
# ran, counting on what they left, fails here, which the shards of « CI »
# cannot show. Every file of the group runs, even after a failure. The
# files that failed are written to OUT/failed.txt, one per line, and the
# results Playwright kept of each (traces, screenshots) to
# OUT/results/<file>, since each run starts by emptying its own.
#
# Usage: infra/ci/e2e-alone.sh GROUP GROUPS OUT
#   GROUP   this group, from 1 to GROUPS
#   GROUPS  how many groups share the files, dealt in their sorted order
#   OUT     the directory the failures are written to
set -uo pipefail

if [ $# -ne 3 ]; then
  echo "usage: $0 GROUP GROUPS OUT" >&2
  exit 2
fi
group=$1
groups=$2
out=$3
case "$group" in '' | *[!0-9]*) echo "GROUP is a number" >&2 && exit 2 ;; esac
case "$groups" in '' | *[!0-9]*) echo "GROUPS is a number" >&2 && exit 2 ;; esac
if [ "$group" -lt 1 ] || [ "$group" -gt "$groups" ]; then
  echo "GROUP is from 1 to GROUPS" >&2
  exit 2
fi

root=$(cd "$(dirname "$0")/../.." && pwd)
web="$root/apps/web"
mkdir -p "$out/results"
failed="$out/failed.txt"
: >"$failed"

# As Playwright finds them (`testDir: './e2e'`), in an order that does not
# depend on the system's.
mapfile -t files < <(cd "$web" && find e2e -type f -name '*.spec.ts' | LC_ALL=C sort)
if [ ${#files[@]} -eq 0 ]; then
  echo "No end-to-end file found in $web/e2e" >&2
  exit 1
fi

ran=0
for index in "${!files[@]}"; do
  [ $((index % groups)) -eq $((group - 1)) ] || continue
  file=${files[$index]}
  ran=$((ran + 1))
  # Playwright reads its arguments as regular expressions on the files'
  # paths: this file's, escaped and anchored at its end, names it alone.
  pattern="$(printf '%s' "$file" | sed 's/[][\.*^$()+?{}|]/\\&/g')\$"
  echo "::group::$file"
  if (cd "$root" && pnpm --filter @mimorya/web e2e "$pattern"); then
    status=passed
  else
    status=failed
    echo "$file" >>"$failed"
    if [ -d "$web/test-results" ]; then
      mv "$web/test-results" "$out/results/${file//\//_}"
    fi
  fi
  echo "::endgroup::"
  echo "$file: $status alone"
done

if [ -s "$failed" ]; then
  while read -r file; do
    echo "::error title=Fails alone::$file fails when run alone, against a start of its own"
  done <"$failed"
  exit 1
fi
echo "$ran file(s) of group $group/$groups passed alone"
