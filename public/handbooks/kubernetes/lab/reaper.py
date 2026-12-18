# reaper.py · runs every 15 minutes; once the lab cluster is past its deadline, deletes it a step at a time
import os, time, boto3
C, P, TOPIC = os.environ["CLUSTER"], os.environ["PROJECT"], os.environ["TOPIC"]
MAX_H = float(os.environ["MAX_HOURS"])  # hard ceiling from creation, whatever the tag says
eks, cfn, ec2, elb, sns = (boto3.client(s) for s in ("eks", "cloudformation", "ec2", "elbv2", "sns"))
done = []

def go(what, fn, **kw):  # one failure mustn't stop the rest; the next run retries it
    try:
        fn(**kw); done.append(what)
    except Exception as e:
        done.append(f"{what}: not yet ({type(e).__name__})")

def live_stacks():
    pages = cfn.get_paginator("list_stacks").paginate()
    return [s for p in pages for s in p["StackSummaries"]
            if s["StackName"].startswith(f"eksctl-{C}-") and s["StackStatus"] != "DELETE_COMPLETE"]

def state():
    try:
        c = eks.describe_cluster(name=C)["cluster"]
    except eks.exceptions.ResourceNotFoundException:
        return "leftovers" if live_stacks() else "gone"
    made = c["createdAt"].timestamp()
    tag = c.get("tags", {}).get("expires-at", "")
    end = min(int(tag) if tag.isdigit() else made + MAX_H * 3600, made + MAX_H * 3600)
    return "expired" if time.time() > end else "running"

def f(k, v):
    return {"Name": k, "Values": v}

def handler(event, context):
    done.clear()
    now = state()
    if now == "running":
        return done  # before the deadline: touch nothing
    if now != "gone":
        # 1 load balancers made by controllers: eksctl doesn't know them, and they block deleting the VPC
        for lb in elb.describe_load_balancers()["LoadBalancers"]:
            a = lb["LoadBalancerArn"]
            t = {x["Key"]: x["Value"] for x in elb.describe_tags(ResourceArns=[a])["TagDescriptions"][0]["Tags"]}
            if t.get("project") == P or t.get("elbv2.k8s.aws/cluster") == C or f"kubernetes.io/cluster/{C}" in t:
                go(lb["LoadBalancerName"], elb.delete_load_balancer, LoadBalancerArn=a)
        # 2 instances launched by Karpenter
        r = ec2.describe_instances(Filters=[f("tag-key", ["karpenter.sh/nodepool"]),
            f(f"tag:kubernetes.io/cluster/{C}", ["owned"]), f("instance-state-name", ["pending", "running", "stopped"])])
        for i in [i["InstanceId"] for x in r["Reservations"] for i in x["Instances"]]:
            go(i, ec2.terminate_instances, InstanceIds=[i])
        # 3 eksctl's stacks: node groups and add-ons first, the cluster and its VPC once they're gone
        live = live_stacks()
        for s in [s for s in live if not s["StackName"].endswith("-cluster")] or live:
            if s["StackStatus"] != "DELETE_IN_PROGRESS":
                go(s["StackName"], cfn.delete_stack, StackName=s["StackName"])
        # 4 what blocks deleting the VPC: spare network interfaces, the controller's security groups
        for n in ec2.describe_network_interfaces(Filters=[f("status", ["available"]),
                f("tag:cluster.k8s.amazonaws.com/name", [C])])["NetworkInterfaces"]:
            go(n["NetworkInterfaceId"], ec2.delete_network_interface, NetworkInterfaceId=n["NetworkInterfaceId"])
        for g in ec2.describe_security_groups(Filters=[f("tag:elbv2.k8s.aws/cluster", [C])])["SecurityGroups"]:
            go(g["GroupId"], ec2.delete_security_group, GroupId=g["GroupId"])
    # 5 unattached volumes (only now: during a lab they're briefly unattached when a pod moves)
    for v in ec2.describe_volumes(Filters=[f("status", ["available"]), f("tag:project", [P])])["Volumes"]:
        go(v["VolumeId"], ec2.delete_volume, VolumeId=v["VolumeId"])
    if done:
        sns.publish(TopicArn=TOPIC, Subject=f"{P}: the reaper cleaned up",
                    Message="The lab was past its deadline. Deleted, deleting or retrying:\n" + "\n".join(done))
    return done
