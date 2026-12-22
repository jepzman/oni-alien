#!/bin/sh
# Book 3, chapter 24 · the jobs of real runs of the Back office workflow, for the chapter: not a replayed session
# (every run's timings differ). Needs gh, signed in.
#   ./ci-timings.sh RUN_ID [RUN_ID...] > content/rust/web/out/ch24-ci.txt
set -eu
repo=${REPO:-jepzman/oni-alien}
n=0
for run in "$@"; do
    n=$((n + 1))
    gh api "repos/$repo/actions/runs/$run" --jq '"# run \('"$n"'): \(.event) to \(.head_branch), \(.conclusion)"'
    gh api "repos/$repo/actions/runs/$run/jobs" --jq '.jobs | sort_by(.name as $n | ["test", "lint", "image", "deploy"] | index($n)) | .[] |
        ((.completed_at | fromdate) - (.started_at | fromdate)) as $s |
        "\(.name | . + "        " | .[0:8]) \(.conclusion | . + "        " | .[0:8]) \($s / 60 | floor) min \($s % 60) s"'
done
