#!/usr/bin/env bash
# lab-extend.sh [HOURS] · move the lab cluster's deadline later (default 1 hour); never past 6 hours from creation.
set -euo pipefail
export AWS_PROFILE=${AWS_PROFILE:-hb4-lab} AWS_REGION=eu-west-1
cluster=hb4-lab
hours=${1:-1}
[[ $hours =~ ^[1-5]$ ]] || { echo "usage: $0 [HOURS], 1 to 5" >&2; exit 2; }

arn=$(aws eks describe-cluster --name "$cluster" --query cluster.arn --output text)
created=$(aws eks describe-cluster --name "$cluster" --query cluster.createdAt --output text)
created=$(python3 -c 'import sys, datetime; print(int(datetime.datetime.fromisoformat(sys.argv[1]).timestamp()))' "$created")

wanted=$(( $(date +%s) + hours * 3600 ))
ceiling=$(( created + 6 * 3600 ))    # the reaper's MAX_HOURS: it ignores any later deadline
deadline=$(( wanted < ceiling ? wanted : ceiling ))
aws eks tag-resource --resource-arn "$arn" --tags "expires-at=$deadline"

when=$(date -d "@$deadline" '+%H:%M %Z' 2>/dev/null || date -r "$deadline" '+%H:%M %Z')
echo "New deadline for $cluster: $when."
(( wanted > ceiling )) && echo "(Capped: a lab cluster can't live longer than 6 hours. Start a new sitting instead.)"
exit 0
