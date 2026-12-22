#!/bin/sh
# Book 4, chapter 10 · the APK report of a real run of the Till on Android workflow, for the chapter: not a replayed
# session (this book's machine has no Android SDK, so the APK is built by GitHub). Needs gh, signed in.
#   ./apk-report.sh RUN_ID > content/rust/one-core/out/ch10-apk.txt
set -eu
repo=${REPO:-jepzman/oni-alien}
job=$(gh api "repos/$repo/actions/runs/$1/jobs" --jq '.jobs[] | select(.name == "android") | .id')
gh api "repos/$repo/actions/runs/$1/jobs" --jq '.jobs[] | select(.name == "android") |
    ((.completed_at | fromdate) - (.started_at | fromdate)) as $s | "job: \(.conclusion), \($s / 60 | floor) min \($s % 60) s"'
gh api "repos/$repo/actions/jobs/$job/logs" | sed 's/\x1b\[[0-9;]*m//g' | sed -n 's/^[^ ]* == //p; s/^[^ ]* *\(Finished `[a-z]*` profile.*\)/\1/p'
