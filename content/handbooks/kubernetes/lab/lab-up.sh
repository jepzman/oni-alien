#!/usr/bin/env bash
# lab-up.sh [HOURS] · start the EKS lab cluster with a deadline (default 3 hours, at most 5).
# The reaper (guardrails.yaml) deletes the cluster once the deadline passes, whether or not you remember.
set -euo pipefail
export AWS_PROFILE=${AWS_PROFILE:-hb4-lab} AWS_REGION=eu-west-1
cluster=hb4-lab
hours=${1:-3}
here=$(cd "$(dirname "$0")" && pwd)

[[ $hours =~ ^[1-5]$ ]] || { echo "usage: $0 [HOURS], 1 to 5" >&2; exit 2; }

# 1 one lab cluster at a time
if aws eks describe-cluster --name "$cluster" >/dev/null 2>&1; then
  echo "A cluster $cluster already exists. Keep using it (./lab-extend.sh) or delete it (./lab-down.sh)." >&2
  exit 1
fi

# 2 refuse to start past 80% of the month's budget (Budgets reports in US dollars, updated a few times a day)
account=$(aws sts get-caller-identity --query Account --output text)
spent=$(aws budgets describe-budget --account-id "$account" --budget-name hb4-lab \
  --query 'Budget.CalculatedSpend.ActualSpend.Amount' --output text)
limit=$(aws budgets describe-budget --account-id "$account" --budget-name hb4-lab \
  --query 'Budget.BudgetLimit.Amount' --output text)
if awk -v s="$spent" -v l="$limit" 'BEGIN { exit !(s >= 0.8 * l) }'; then
  echo "Spent \$$spent of \$$limit this month: over 80%, so no new lab cluster. See Appendix C." >&2
  exit 1
fi

# 3 fill in the cluster file: deadline, your address, a Kubernetes version in standard support
deadline=$(( $(date +%s) + hours * 3600 ))
ip=$(curl -fsS https://checkip.amazonaws.com)
version=${KUBERNETES_VERSION:-$(aws eks describe-cluster-versions --default-only \
  --query 'clusterVersions[0].clusterVersion' --output text)}
config=$(mktemp)
trap 'rm -f "$config"' EXIT
sed -e "s/EXPIRES_AT/$deadline/" -e "s/YOUR_IP/$ip/" -e "s/KUBERNETES_VERSION/$version/" \
  "$here/lab-cluster.yaml" > "$config"

when=$(date -d "@$deadline" '+%H:%M %Z' 2>/dev/null || date -r "$deadline" '+%H:%M %Z')
echo "Creating $cluster (Kubernetes $version, about 15-20 minutes). Deadline: $when."
echo "Spent so far this month: \$$spent of \$$limit."

# 4 create it; eksctl also switches kubectl's current context to it (Chapter 3)
eksctl create cluster -f "$config"

# 5 a reminder in this terminal 30 minutes before the deadline (the reaper doesn't need it)
( sleep $(( deadline - $(date +%s) - 1800 )) 2>/dev/null &&
  printf '\a\n*** hb4-lab: 30 minutes left. ./lab-extend.sh 1 for more time, ./lab-down.sh when done. ***\n' ) &
disown

echo "Ready. Deadline $when; the reaper deletes $cluster within 15 minutes after it."
