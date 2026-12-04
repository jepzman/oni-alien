"""Stagedoor's shared telemetry library (the platform template's copy), Lab 23. One call at start-up gives every service the same resource, the same
conventions and guard rails. Needs opentelemetry-sdk. In production this is a small internal package; here it is one file."""
import re
from opentelemetry import trace
from opentelemetry.sdk.resources import Resource
from opentelemetry.sdk.trace import TracerProvider

# The conventions, in one place (chapter 23). Standard OpenTelemetry names are passed through; our own attributes must carry the stagedoor. prefix.
STANDARD_PREFIXES = ("http.", "url.", "db.", "server.", "client.", "network.", "messaging.", "rpc.", "exception.", "error.", "user_agent.", "k8s.", "cloud.", "peer.")
FORBIDDEN_WORDS = ("email", "phone", "password", "token", "authorization", "card", "address", "surname", "firstname")
REQUIRED_RESOURCE = ("service.name", "service.version", "deployment.environment.name", "stagedoor.team")
NAME_RE = re.compile(r"^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)*$")

def check_attribute_name(key):
    """Returns a problem string, or None if the key follows the conventions."""
    if not NAME_RE.match(key): return "not lowercase dot-separated"
    if any(w in key for w in FORBIDDEN_WORDS): return "name suggests personal or secret data"
    if not key.startswith(STANDARD_PREFIXES + ("stagedoor.", "service.", "deployment.", "telemetry.", "process.", "host.")): return "custom attribute without the stagedoor. prefix"
    return None

def init(service_name, version, environment, team, exporter=None):
    """The one call every service makes at start-up."""
    res = Resource.create({"service.name": service_name, "service.version": version, "deployment.environment.name": environment, "stagedoor.team": team})
    missing = [k for k in REQUIRED_RESOURCE if not res.attributes.get(k)]
    assert not missing, f"missing resource attributes: {missing}"
    tp = TracerProvider(resource=res)
    if exporter: tp.add_span_processor(exporter)
    trace.set_tracer_provider(tp)
    return tp

def tracer(name="stagedoor"):
    return trace.get_tracer(name)

def set_attributes(span, **attrs):
    """Sets attributes with underscores in the python names turned into dots after the stagedoor. prefix, e.g. event_id -> stagedoor.event.id; refuses bad names."""
    for k, v in attrs.items():
        key = "stagedoor." + k.replace("__", ".")
        problem = check_attribute_name(key)
        if problem: raise ValueError(f"{key}: {problem}")
        span.set_attribute(key, v)
