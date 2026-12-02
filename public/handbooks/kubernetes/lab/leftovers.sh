#!/usr/bin/env bash
# leftovers.sh · list anything the EKS lab left behind. Prints nothing and exits 0 when the account is clean.
set -euo pipefail
export AWS_PROFILE=${AWS_PROFILE:-hb4-lab} AWS_REGION=eu-west-1
cluster=hb4-lab

found=$(
  {
    aws eks list-clusters --query 'clusters[]' --output text | tr '\t' '\n' | { grep -x "$cluster" || true; } | sed 's/^/eks cluster /'
    aws cloudformation list-stacks --query \
      "StackSummaries[?(starts_with(StackName, 'eksctl-$cluster-') || StackName == 'Karpenter-$cluster') && StackStatus != 'DELETE_COMPLETE'].[StackName, StackStatus]" \
      --output text | sed 's/^/stack /'
    # everything else carries one of these tags: ours, eksctl's, or the controllers'
    for tag in "project=hb4-lab" "alpha.eksctl.io/cluster-name=$cluster" "elbv2.k8s.aws/cluster=$cluster" \
               "kubernetes.io/cluster/$cluster="; do
      key=${tag%%=*} value=${tag#*=}
      filter="Key=$key"; [[ -n $value ]] && filter="Key=$key,Values=$value"
      aws resourcegroupstaggingapi get-resources --tag-filters "$filter" \
        --query 'ResourceTagMappingList[].ResourceARN' --output text | tr '\t' '\n'
    done
  } | { grep -v -e '^$' -e ':instance/' -e '^None$' || true; } | sort -u
  # instances separately (the tagging API keeps listing terminated ones for a while): ours, and Karpenter's
  for filter in "Name=tag:project,Values=hb4-lab" "Name=tag-key,Values=kubernetes.io/cluster/$cluster"; do
    aws ec2 describe-instances --filters "$filter" "Name=instance-state-name,Values=pending,running,stopping,stopped" \
      --query 'Reservations[].Instances[].InstanceId' --output text | tr '\t' '\n'
  done | { grep -v -e '^$' -e '^None$' || true; } | sort -u | sed 's/^/instance /'
)

if [[ -n $found ]]; then
  echo "Still there (each costs money until deleted; see Appendix C, section C.6):"
  echo "$found"
  exit 1
fi
