#!/bin/sh
# Book 4, chapter 13 · one run of the System workflow, job by job, for the chapter (a real run, not a replayed
# session: CI runs on GitHub). Needs gh, signed in.
#   ./run-report.sh RUN_ID > content/rust/one-core/out/ch13-NAME.txt
set -eu
repo=${REPO:-jepzman/oni-alien}
gh api "repos/$repo/actions/runs/$1" --jq '"run: \(.head_commit.message | split("\n")[0])\nresult: \(.conclusion)"'
# From the first job's start to the last one's end: the time the run took, without the time it waited in the queue.
gh api "repos/$repo/actions/runs/$1/jobs?per_page=50" --jq '[.jobs[] | select(.conclusion != "skipped")] |
    ((map(.completed_at | fromdate) | max) - (map(.started_at | fromdate) | min)) as $s |
    "took: \($s / 60 | floor) min \($s % 60) s"'
gh api "repos/$repo/actions/runs/$1/jobs?per_page=50" --jq '.jobs[] |
    (if .started_at and .completed_at and .conclusion != "skipped"
     then ((.completed_at | fromdate) - (.started_at | fromdate)) else null end) as $s |
    "  \(.name | .[0:28] | . + " " * (28 - length)) \(.conclusion // .status | . + " " * (10 - length))" +
    (if $s then " \($s / 60 | floor) min \($s % 60 | tostring | if length < 2 then "0" + . else . end) s" else "" end)'
