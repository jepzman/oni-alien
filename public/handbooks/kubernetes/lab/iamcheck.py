# iamcheck.py · Chapter 18: one IAM policy, scoped per namespace by EKS Pod Identity's session tags.
# A small model of IAM evaluation: explicit Deny wins, then any matching Allow, otherwise denied.
from fnmatch import fnmatch

ACCOUNT, REGION = "111122223333", "eu-west-1"
ARN = f"arn:aws:secretsmanager:{REGION}:{ACCOUNT}:secret:"

# The old way: an access key in a Kubernetes Secret, for an IAM user with a broad managed policy
OLD_POLICY = [{"Effect": "Allow", "Action": "secretsmanager:*", "Resource": "*"}]
# The new way: one role for every service; the path is filled in from the pod's own namespace
NEW_POLICY = [{"Effect": "Allow", "Action": "secretsmanager:GetSecretValue",
               "Resource": ARN + "stagedoor/${aws:PrincipalTag/kubernetes-namespace}/*"}]


def allowed(policy, action, resource, tags):
    def match(statement):
        pattern = statement["Resource"]
        for key, value in tags.items():                      # policy variables, as IAM substitutes them
            pattern = pattern.replace("${aws:PrincipalTag/" + key + "}", value)
        return fnmatch(action, statement["Action"]) and fnmatch(resource, pattern)
    if any(s["Effect"] == "Deny" and match(s) for s in policy):
        return False
    return any(s["Effect"] == "Allow" and match(s) for s in policy)


def session_tags(namespace, service_account):               # some of the tags Pod Identity attaches
    return {"eks-cluster-name": "production", "kubernetes-namespace": namespace,
            "kubernetes-service-account": service_account}


REQUESTS = [  # (pod's namespace, service account, the secret it asks for)
    ("fans", "notifications", "stagedoor/fans/smtp-Xa1b2C"),
    ("fans", "notifications", "stagedoor/checkout/db-password-Q9w8E7"),
    ("door", "scan-api", "stagedoor/door/signing-key-Lm3n4P"),
    ("door", "scan-api", "stagedoor/payments/provider-key-Zz9y8X"),
]
print(f"{'pod':<20}{'asks for':<36}{'access key':>12}{'Pod Identity':>14}")
for ns, sa, secret in REQUESTS:
    tags = session_tags(ns, sa)
    old = allowed(OLD_POLICY, "secretsmanager:GetSecretValue", ARN + secret, tags)
    new = allowed(NEW_POLICY, "secretsmanager:GetSecretValue", ARN + secret, tags)
    print(f"{ns + '/' + sa:<20}{secret.rsplit('-', 1)[0]:<36}{'yes' if old else '-':>12}{'yes' if new else '-':>14}")
