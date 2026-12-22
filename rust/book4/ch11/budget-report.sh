#!/bin/sh
# Book 4, chapter 11 · the budget table from a real run of a workflow (Budget, or Till on Android), for the chapter:
# this book's machine can't build every target. Needs gh, signed in.
#   ./budget-report.sh RUN_ID JOB > content/rust/one-core/out/ch11-JOB.txt
set -eu
repo=${REPO:-jepzman/oni-alien}
job=$(gh api "repos/$repo/actions/runs/$1/jobs" --jq ".jobs[] | select(.name == \"$2\") | .id")
gh api "repos/$repo/actions/jobs/$job/logs" | sed 's/\x1b\[[0-9;]*m//g' | cut -d' ' -f2- |
    sed -n '/^target  *measured/,/^##\[/p' | grep -v '^##\['
