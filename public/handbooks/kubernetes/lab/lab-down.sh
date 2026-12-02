#!/usr/bin/env bash
# lab-down.sh · delete everything the EKS lab created, in the order that leaves nothing behind, then check.
set -uo pipefail          # no -e: keep going if one step fails, and let leftovers.sh report what's left
export AWS_PROFILE=${AWS_PROFILE:-hb4-lab} AWS_REGION=eu-west-1
cluster=hb4-lab
here=$(cd "$(dirname "$0")" && pwd)

if aws eks describe-cluster --name "$cluster" >/dev/null 2>&1; then
  aws eks update-kubeconfig --name "$cluster" --alias "$cluster" >/dev/null
  k() { kubectl --context "$cluster" "$@"; }

  echo "1/5 Karpenter's node pools, so Karpenter itself terminates its instances"
  k get crd nodepools.karpenter.sh >/dev/null 2>&1 && k delete nodepools.karpenter.sh --all --wait=true --timeout=5m

  echo "2/5 the lab's namespaces, with their load balancers and volumes (controllers delete those in AWS)"
  k get namespaces -o name | while read -r ns; do
    case "$ns" in
      namespace/default|namespace/kube-*|namespace/karpenter) ;;   # keep the system and its controllers for now
      *) k delete "$ns" --wait=true --timeout=5m ;;
    esac
  done
  k delete ingress,persistentvolumeclaim --all -n default --wait=true --timeout=5m
  k get services -A -o jsonpath='{range .items[?(@.spec.type=="LoadBalancer")]}{.metadata.namespace} {.metadata.name}{"\n"}{end}' |
    while read -r ns name; do k delete service -n "$ns" "$name" --wait=true --timeout=5m; done
  k get crd gateways.gateway.networking.k8s.io >/dev/null 2>&1 && k delete gateways.gateway.networking.k8s.io --all -A --timeout=5m

  echo "3/5 a minute for the controllers to finish deleting load balancers and volumes"
  sleep 60

  echo "4/5 the cluster, its node group and its VPC (about 10 minutes)"
  eksctl delete cluster --name "$cluster" --region "$AWS_REGION" --wait
fi

echo "5/5 lab resources outside the cluster"
for repo in $(aws ecr describe-repositories --query 'repositories[].repositoryName' --output text 2>/dev/null); do
  [[ $repo == hb4-lab/* ]] && aws ecr delete-repository --repository-name "$repo" --force >/dev/null && echo "  ecr $repo"
done
for secret in $(aws secretsmanager list-secrets --query 'SecretList[].Name' --output text 2>/dev/null); do
  [[ $secret == hb4-lab/* ]] && aws secretsmanager delete-secret --secret-id "$secret" \
    --force-delete-without-recovery >/dev/null && echo "  secret $secret"
done
for queue in $(aws sqs list-queues --queue-name-prefix hb4-lab --query 'QueueUrls[]' --output text 2>/dev/null); do
  [[ $queue == http* ]] && aws sqs delete-queue --queue-url "$queue" && echo "  queue $queue"
done
for bucket in $(aws s3api list-buckets --query 'Buckets[].Name' --output text 2>/dev/null); do
  [[ $bucket == hb4-lab-* ]] && aws s3 rb "s3://$bucket" --force >/dev/null && echo "  bucket $bucket"
done
aws logs delete-log-group --log-group-name "/aws/eks/$cluster/cluster" 2>/dev/null && echo "  log group"
aws cloudformation describe-stacks --stack-name "Karpenter-$cluster" >/dev/null 2>&1 &&
  aws cloudformation delete-stack --stack-name "Karpenter-$cluster" && echo "  stack Karpenter-$cluster (Chapter 15)"
for policy in $(aws iam list-policies --scope Local --output text \
    --query "Policies[?starts_with(PolicyName, 'hb4-lab-') && PolicyName != 'hb4-lab-stop-spending'].Arn"); do
  aws iam delete-policy --policy-arn "$policy" && echo "  policy $policy"   # e.g. the load balancer controller's
done

echo
"$here/leftovers.sh"
