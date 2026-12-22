# Vol. 10 · Running it: Prompt Caching, Model Cascade & Fallback, Tracing & Observability.
# Same shop and support assistant as 01_facts.py. Prices and limits differ by provider and change often: the notes teach the
# shape (what is cached, what it saves) and tell the reader to check the current price list.

# ------------------------------------------------------------------ 16 Prompt caching
pcache_problem = Doodle(760, 260, "Doodle of every support call sending the same 6,000-token block again: instructions, policy pages and tool definitions, then a 40-token question. The bill and the delay are almost entirely the repeated block, which is read from scratch every time.",
                        "6,000 tokens of the same text, then a 40-token question. Every call. All paid for.")
pcache_problem.box(20, 50, 520, 70, "same 6,000 tokens: instructions · policies · tool list", "y", size=18)
pcache_problem.box(546, 50, 194, 70, "40 tokens: question", "pink", size=17)
pcache_problem.arrow(280, 126, 280, 176)
pcache_problem.note(280, 200, "read and billed in full, again, on every call", "red")
pcache_problem.note(640, 150, "new each time", "pen")

pcache_analogy = Doodle(760, 250, "Doodle of a clerk who keeps the thick rulebook open on the desk between customers instead of fetching it from the archive each time. The first customer takes a while; the next ones are quick. If the rulebook changes, the clerk must fetch it again.",
                        "Keep the rulebook open on the desk. The first customer waits; the rest don't.")
pcache_analogy.icon("cabinet", 40, 40, 1.3, fill="blue")
pcache_analogy.note(90, 150, "archive: slow", "pen")
pcache_analogy.icon("book", 300, 50, 1.4, fill="y")
pcache_analogy.note(340, 150, "open on the desk", "green")
pcache_analogy.arrow(150, 80, 290, 80, label="once", lx=220, ly=62)
for i, t in enumerate(["customer 2", "customer 3", "customer 4"]):
    pcache_analogy.note(620, 70 + i * 34, f"{t}: instant", "green")
pcache_analogy.note(380, 225, "change one page of the rulebook and the desk copy is stale", "red")

pcache_how = Doodle(760, 290, "Prompt caching. The prompt is ordered with the stable prefix first: instructions, tool definitions, policy documents, then the changing part: history and the new question. The provider stores the processed prefix for a short time. A later call that starts with the same prefix reads it from cache at a lower price and a shorter delay. Any change inside the prefix invalidates it from that point on.",
                    "Stable text first, changing text last. The repeated start is processed once, then reused.")
pcache_how.box(30, 30, 410, 40, "1 instructions · stable", "blue", size=16)
pcache_how.box(30, 74, 410, 40, "2 tool definitions · stable", "blue", size=16)
pcache_how.box(30, 118, 410, 40, "3 policy documents · stable", "blue", size=16)
pcache_how.line("M20 166 H450", dash=True)
pcache_how.box(30, 174, 410, 40, "4 chat history · grows", "y", size=16)
pcache_how.box(30, 218, 410, 40, "5 today's question · new", "pink", size=16)
pcache_how.note(450, 92, "}", "pen", size=48)
pcache_how.note(600, 80, "cached prefix:", "green")
pcache_how.note(600, 106, "lower price, less delay", "green")
pcache_how.note(600, 200, "everything after the first", "red")
pcache_how.note(600, 226, "change is processed fresh", "red")

PCA = dict(
    slug="prompt-caching",
    kicker="a.k.a. “don't pay for the same text twice”",
    tldr="Most LLM calls repeat a large block: instructions, tool definitions, policy documents. <b>Prompt caching</b> lets the provider keep the processed form of that block for a short time, so later calls that begin with <b>exactly the same text</b> read it from cache at a fraction of the price (often around a tenth) and with less delay. You get it by ordering the prompt: stable parts first, changing parts last, and not editing the stable part casually.",
    chips=[("Family", "running it"), ("Works on", "a prefix of the prompt, matched exactly"), ("Typical lifetime", "minutes (check your provider)"), ("Pairs with", "context management, RAG, agent loop")],
    problem="""  <p class="lead">Every call to the support assistant starts with the same 6,000 tokens: instructions, the policy pages and the tool list. Then comes a customer's 40-token question. Nearly the whole bill, and most of the delay, is the <span class="hl-pink">same block processed again and again</span>. An agent run that makes eight calls pays for it eight times.</p>
  <ul>
    <li><b>Repeated cost</b>: the stable part is billed on every call.</li>
    <li><b>Repeated delay</b>: the model has to read it before it can start writing.</li>
    <li><b>Worse for agents</b>: each loop turn resends the whole history.</li>
  </ul>""",
    problem_figs=[pcache_problem],
    analogy_side="the open rulebook",
    analogy="""  <p>A clerk with a thick rulebook doesn't fetch it from the archive for every customer. The first customer takes a while, then the book <b>stays open on the desk</b> and the next ones are quick. If the rules change, the desk copy is out of date and must be fetched again. Anything that changes <i>early</i> in the book means re-reading from there on.</p>
  <ul>
    <li>The desk is small, so a book left unused for a while is put away.</li>
    <li>The customer's question is new every time, so it can't be pre-read.</li>
  </ul>""",
    analogy_figs=[pcache_analogy],
    map=[("The rulebook", "The stable prefix: instructions, tools, documents"),
         ("The customer's question", "The changing tail of the prompt"),
         ("Fetching from the archive", "A cache write: processing the prefix at full cost (sometimes a little more)"),
         ("Book open on the desk", "A cache hit: the prefix is read cheaply"),
         ("The rules changed", "Any edit inside the prefix is a cache miss from that point")],
    how_side="order the prompt, mark the prefix",
    how="""  <p>Caches match on a <b>prefix</b>, character for character. Put what never changes at the top (instructions, tool definitions, reference documents), then what grows (history), then the new question at the very end. Depending on the provider, caching is automatic past a minimum length, or you <b>mark the end of the cacheable block</b>. The first call writes the cache, and later calls within the cache lifetime read it. Check the <b>usage fields</b> in the response to see cached tokens and confirm it works.</p>""",
    how_figs=[pcache_how],
    steps=[("Look at your prompts", "Which part is identical across calls? Usually instructions, tools and documents."),
           ("Move stable parts to the top", "Order: system, tools, reference text, history, question."),
           ("Remove the noise from the prefix", "No timestamps, request ids or random order inside it."),
           ("Mark the cache point", "Where the provider needs a marker, put it after the last stable block."),
           ("Read the usage fields", "Cached tokens versus new tokens, per call."),
           ("Track the hit rate", "Alert if it falls: a change to the prefix usually caused it.")],
    vocab=[("Prefix", "The beginning of the prompt, up to a chosen point."),
           ("Cache hit / miss", "The prefix was found in the cache / had to be processed again."),
           ("Cache write", "Storing the processed prefix; some providers charge a little extra for it."),
           ("TTL", "How long a cache entry lives without being used."),
           ("Breakpoint", "A marker saying where the cacheable prefix ends."),
           ("Minimum length", "The shortest prefix a provider will cache, often around a thousand tokens.")],
    code=dict(file="support/prompt.py", note="Python · generic client", src="""
def build(session, question):
    return [
        system(INSTRUCTIONS),                       # never changes
        tools_block(TOOLS),                         # never changes
        system(POLICY_PAGES, cache_here=True),      # big and stable: end of the cacheable prefix
        *session.history,                           # grows: after the cache point
        user_msg(question),                         # always last
    ]

# BAD: f"Today is {now()}. {INSTRUCTIONS}"  -> a new prefix on every call, so it never hits
# After a call, check reply.usage: input_tokens (new) vs cache_read_tokens (reused).
"""),
    tools="tools: provider caching features (Anthropic cache control, OpenAI automatic caching, Google context caching); gateway dashboards for hit rate. Check the current price list for read, write and lifetime.",
    gains=["<b>Much cheaper repeats</b>: reads cost a fraction of normal input.",
           "<b>Faster first word</b>: the model skips re-reading the prefix.",
           "<b>Makes long prompts affordable</b>: big policies and examples become practical.",
           "<b>Nearly free to adopt</b>: mostly reordering the prompt."],
    losses=["<b>Fragile</b>: one changed character in the prefix is a miss.",
            "<b>Short lifetime</b>: quiet periods let the cache lapse.",
            "<b>Write cost</b> on some providers when the prefix is rarely reused.",
            "<b>Provider-specific</b> rules and limits."],
    baseline="Each line compares <b>a 6,000-token prefix sent in full each call</b> to <b>the same prefix served from cache</b>.",
    ratings=[(4, 4, "Reorder the prompt; add a marker."),
             (3, 3, "Same answers; the model sees the same text."),
             (3, 3, "Neutral."),
             (3, 3, "Neutral."),
             (3, 5, "Cached reads start sooner."),
             (2, 5, "Repeated prefix reads cost a fraction."),
             (3, 3, "Neutral."),
             (3, 4, "Usage fields show hits and misses."),
             (3, 3, "Editing the prefix resets the cache.")],
    pitfalls=[("Timestamp at the top", "“Today is 14:03:22” makes every prefix new.", "move volatile values to the end, or leave them out."),
              ("Editing the prefix on every deploy", "A tiny wording change resets the cache for everyone.", "batch prompt changes, and expect one cold period."),
              ("Prefix below the minimum", "The prompt is too short to be cached at all.", "check the provider's minimum before expecting savings."),
              ("Not checking hits", "Caching is configured and quietly never hits.", "log cached tokens per call and alert on a drop.")],
    use=["A large stable prefix repeats across calls.",
         "Agent runs resend a growing history.",
         "Many users share the same instructions and documents."],
    skip=["Short prompts below the provider's minimum.",
          "Calls so rare the cache lapses between them.",
          "Prompts that are different every time, such as one-off documents."],
    related=["<b>Context management</b>", "<b>The agent loop</b>", "<b>Model cascade &amp; fallback</b>", "<b>Cache-Aside</b> (Vol. 1)", "<b>Tracing &amp; observability</b>"],
    quiz=[("What does a prompt cache match on?", "A prefix of the prompt, character for character."),
          ("Why put the question last?", "It changes every call; anything before a change can be cached, anything after is processed fresh."),
          ("What happens if the instructions get a timestamp at the top?", "Every prefix is new, so the cache never hits."),
          ("How do you check that caching works?", "Read the usage fields in the response: cached tokens against new tokens.")],
    quiz_sit=[("After a deploy, the bill for the assistant goes up by 40 percent but traffic is the same. What do you check?",
               "Whether the cache hit rate fell: a prompt change (a date, a reordered tool list, a new sentence in the instructions) probably changed the prefix. Look at cached tokens per call before and after, and move the volatile part to the end.")],
    try_it="Take a prompt with a long stable part. Call it ten times with different questions and read the usage fields. Then add a timestamp at the top and call it ten times again. Compare cached tokens and cost.",
    remember="Keep the <span class=\"hl\">rulebook open</span> on the desk, and don't change page one.",
    sources=["Anthropic, “Prompt caching” documentation.",
             "OpenAI, “Prompt caching” documentation.",
             "Google, “Context caching” documentation for Gemini.",
             "Chip Huyen, <i>AI Engineering</i> (2025), on prompt caching and inference cost."],
)

# ------------------------------------------------------------------ 17 Model cascade and fallback
mc_problem = Doodle(760, 260, "Doodle of the assistant using the largest, most expensive model for every message, including 'thanks!' and 'what are your opening hours'. Most of the bill is spent on easy messages. Then the provider has an outage for forty minutes, and the assistant is down.",
                    "The biggest model for every message, and one provider as a single point of failure.")
mc_problem.box(20, 50, 220, 90, "every message", "blue", sub="70% are easy", size=20, subsize=14)
mc_problem.arrow(246, 95, 346, 95)
mc_problem.box(352, 40, 200, 110, "biggest model", "pink", sub="€€€ · slow", size=22, subsize=15)
mc_problem.arrow(558, 95, 648, 95)
mc_problem.box(654, 50, 90, 90, "bill", "y", size=22)
mc_problem.note(380, 195, "provider down for 40 minutes → assistant down", "red")

mc_analogy = Doodle(760, 250, "Doodle of a hospital with a nurse, a doctor and a specialist. Most patients are handled by the nurse; if the nurse is unsure the patient goes to the doctor, and only the hardest cases reach the specialist. If the specialist is off sick, the doctor covers.",
                    "Nurse first, doctor if unsure, specialist for the hardest. If one is off sick, someone covers.")
for i, (t, f) in enumerate([("small model", "green"), ("medium model", "blue"), ("large model", "pink")]):
    mc_analogy.box(40 + i * 240, 60, 200, 70, t, f, size=20)
    if i:
        mc_analogy.arrow(40 + i * 240 - 38, 95, 40 + i * 240 - 4, 95, label="unsure", lx=40 + i * 240 - 20, ly=150)
mc_analogy.note(140, 160, "70% stop here", "green")
mc_analogy.note(380, 160, "25%", "pen")
mc_analogy.note(620, 160, "5%", "red")
mc_analogy.note(380, 220, "provider A down → same ladder on provider B", "pen")

mc_how = Doodle(760, 290, "Model cascade and fallback. A request goes first to the small model, which returns an answer and a confidence or passes a check. If the check fails or confidence is low, the same request is sent to the medium model, and from there to the large one. A timeout or error at any step tries the same tier at a second provider. The proportion reaching each tier is tracked, as is the cost per solved request.",
                "Cheapest tier first. Escalate when a check fails. Switch provider when a call fails.")
mc_how.box(14, 40, 130, 70, "request", "blue", size=19)
mc_how.arrow(148, 75, 196, 75)
mc_how.box(202, 40, 150, 70, "small", "green", sub="answer + check", size=21, subsize=13)
mc_how.arrow(358, 75, 406, 75, label="fails", lx=382, ly=58)
mc_how.box(412, 40, 150, 70, "medium", "y", sub="answer + check", size=21, subsize=13)
mc_how.arrow(568, 75, 612, 75, label="fails", lx=590, ly=58)
mc_how.box(618, 40, 128, 70, "large", "pink", size=21)
mc_how.arrow(277, 116, 277, 170, label="passes", lx=320, ly=146)
mc_how.box(202, 176, 150, 50, "send answer", "paper", size=17)
mc_how.box(412, 176, 330, 50, "error → same tier, provider B", "paper", size=16)
mc_how.note(380, 270, "track: share per tier · cost per solved request · escalations", "pen")

MC = dict(
    slug="model-cascade",
    kicker="a.k.a. “cheapest model that passes the check”",
    tldr="Models differ by an order of magnitude in price and speed, and most requests are easy. A <b>model cascade</b> tries the <b>cheapest model first</b>, checks the result with something cheap (a schema, a rule, a confidence score, a judge), and escalates to a stronger model only when the check fails. <b>Fallback</b> is the other half: when a provider times out or errors, the same request goes to another. Decide with your eval set, not with a hunch.",
    chips=[("Family", "running it"), ("Origin", "FrugalGPT, Chen et al., 2023"), ("Lives in", "a model gateway or a small wrapper"), ("Pairs with", "routing, evals, tracing")],
    problem="""  <p class="lead">The assistant sends every message to the largest model, including <i>“thanks!”</i> and <i>“what time do you open?”</i>. About 70 percent of the traffic is easy, and it pays hard-case prices. Then the provider has a 40-minute outage and <span class="hl-pink">the whole assistant is down</span>, because there was only one door.</p>
  <ul>
    <li><b>Overpaying for easy work</b>: a big model on a trivial question.</li>
    <li><b>Slow</b>: the biggest model is usually the slowest.</li>
    <li><b>Single point of failure</b>: one provider, one model, one rate limit.</li>
  </ul>""",
    problem_figs=[mc_problem],
    analogy_side="nurse, doctor, specialist",
    analogy="""  <p>A hospital doesn't send everyone to the specialist. The <b>nurse</b> sees most people and handles them; if unsure, the <b>doctor</b> takes over; only the hardest cases reach the <b>specialist</b>. If the specialist is off sick, the doctor covers. The system works because the nurse knows when to ask.</p>
  <ul>
    <li>A nurse who is overconfident is dangerous, so measure the checks.</li>
    <li>The specialist's time is kept for those who need it.</li>
  </ul>""",
    analogy_figs=[mc_analogy],
    map=[("The nurse", "A small, cheap, fast model"),
         ("“I'm not sure”", "A failed check: schema, rule, low confidence or a judge's score"),
         ("The doctor, the specialist", "Larger models, tried in order"),
         ("Someone covers when sick", "Fallback to another provider or model on error or timeout"),
         ("Hospital statistics", "Share per tier, cost per solved case, escalation rate")],
    how_side="try small, check, escalate, fall back",
    how="""  <p>Order your models by cost. Send each request to the cheapest and run a <b>check</b> that is cheaper than the next model: a schema validation, a business rule, a groundedness check, the model's own confidence, or a small judge. If the check passes, you are done; if not, send the same request to the next tier. Separately, wrap every call in <b>timeouts and a fallback</b>: on error, rate limit or timeout, retry once, then try the same tier on another provider or model. Use the eval set to pick the checks and thresholds, then monitor the share each tier handles.</p>""",
    how_figs=[mc_how],
    steps=[("Measure first", "Run the eval set on each model: quality, cost and delay."),
           ("Choose tiers", "Often two or three: small, medium, large."),
           ("Choose a cheap check", "Something that fails when the small model is wrong, and costs less than the next call."),
           ("Escalate on failure", "Same request, next tier, with the failed attempt's error if useful."),
           ("Add fallback", "Timeouts, one retry, then another provider or model."),
           ("Watch the mix", "Tier shares, cost per solved request, and quality on sampled traffic.")],
    vocab=[("Cascade", "Trying models from cheapest to most capable until one passes a check."),
           ("Escalation", "Sending a request to a stronger tier."),
           ("Fallback", "Switching to another model or provider when a call fails."),
           ("Gateway", "A service in front of the models that handles routing, retries, keys and logging."),
           ("Confidence", "A score for how sure the model or a checker is; often unreliable on its own."),
           ("Cost per solved request", "Total spend divided by requests that ended with an accepted answer.")],
    code=dict(file="support/cascade.py", note="Python · generic client", src="""
TIERS = ["small-model", "medium-model", "large-model"]       # cheapest first

def answer(case):
    for model in TIERS:
        try:
            out = call_with_fallback(model, case)              # timeout, 1 retry, then provider B
        except AllProvidersDown:
            continue
        if passes_checks(out, case):                           # schema + rules + grounded?
            record(model=model, escalated=(model != TIERS[0]))
            return out
    return hand_to_person(case)                                # nothing passed: a person

def call_with_fallback(model, case):
    for provider in PROVIDERS:
        try:
            return llm(model=model, provider=provider, timeout=8, **case)
        except (Timeout, RateLimited, ServerError):
            continue
    raise AllProvidersDown
"""),
    tools="tools: model gateways such as LiteLLM, OpenRouter, Portkey and cloud AI gateways; routers such as RouteLLM; your own wrapper with timeouts and retries.",
    gains=["<b>Lower bills</b>: the easy majority uses cheap models.",
           "<b>Faster on average</b>: small models answer quicker.",
           "<b>Resilient</b>: an outage at one provider isn't an outage for you.",
           "<b>Evidence-based</b>: tiers are tuned on your own evals."],
    losses=["<b>The check can be wrong</b>: a confident bad answer passes.",
            "<b>Slower on escalation</b>: hard cases pay for two or three calls.",
            "<b>More to run</b>: tiers, thresholds, several providers' quirks.",
            "<b>Different models behave differently</b>: prompts may need per-model tuning."],
    baseline="Each line compares <b>the largest model for everything, one provider</b> to <b>a cascade with checks and a fallback provider</b>.",
    ratings=[(5, 3, "Tiers, checks and fallbacks to run."),
             (4, 4, "Quality holds if the checks are good."),
             (3, 3, "Different models answer differently."),
             (3, 3, "Neutral."),
             (2, 4, "Most answers come from a fast small model."),
             (1, 4, "Most traffic is cheap."),
             (2, 4, "Evals decide the tiers and thresholds."),
             (2, 4, "Tiers and escalations are logged."),
             (2, 4, "Swap a model or a provider in one list.")],
    pitfalls=[("Trusting the model's own confidence", "A small model says 95 percent sure and is wrong.", "prefer checks you can verify: schema, rules, sources, a calibrated judge."),
              ("No evals behind the tiers", "Savings arrive and quality quietly drops.", "run the eval set per tier and sample live traffic."),
              ("Retry storms", "Every client retries at once during an outage.", "add backoff, jitter and a circuit breaker."),
              ("One prompt for every model", "The prompt tuned for the big model confuses the small one.", "test and tune the prompt per tier.")],
    use=["Traffic is mostly easy with a hard tail.",
         "The bill or the delay is a problem.",
         "An outage at one provider would hurt.",
         "You have an eval set to judge the tiers."],
    skip=["Traffic is uniformly hard.",
          "You can't tell a good answer from a bad one cheaply yet: build evals first.",
          "A single small model already passes your evals."],
    related=["<b>Routing</b>", "<b>Eval sets</b>", "<b>Prompt caching</b>", "<b>Circuit breaker</b> (Vol. 1)", "<b>Retry with Backoff</b> (Vol. 1)"],
    quiz=[("What decides whether a request escalates to a larger model?", "A check that is cheaper than the next call: schema, rule, groundedness, confidence or a judge."),
          ("What is the difference between a cascade and fallback?", "A cascade escalates on quality; fallback switches model or provider on error or timeout."),
          ("Why track cost per solved request rather than per call?", "Escalations make some requests cost several calls; only solved requests show the real price."),
          ("How do you choose the tiers?", "By running your eval set on each model and comparing quality, cost and delay.")],
    quiz_sit=[("After enabling the cascade, costs fall 60 percent, but complaints about wrong answers about delivery times rise. What do you check?",
               "Whether the small tier is passing answers the check can't verify: add a groundedness or rule check for delivery questions, route that category to the stronger tier, and compare the eval scores per category before and after.")],
    try_it="Run your eval set on a small and a large model. Find the share the small model answers correctly, and write one cheap check that catches most of its errors. Compute the cost per solved request for the cascade versus the large model alone.",
    remember="<span class=\"hl\">Nurse</span> first, doctor if unsure, specialist for the rest, and a cover when someone's off.",
    sources=["Lingjiao Chen, Matei Zaharia and James Zou, “FrugalGPT: How to Use Large Language Models While Reducing Cost and Improving Performance” (2023).",
             "Isaac Ong et al., “RouteLLM: Learning to Route LLMs with Preference Data” (2024).",
             "Chip Huyen, <i>AI Engineering</i> (2025), on model gateways and routing.",
             "LiteLLM and Portkey documentation on fallbacks."],
)

# ------------------------------------------------------------------ 18 Tracing and observability
tr_problem = Doodle(760, 260, "Doodle of a manager showing a screenshot of a bad assistant answer. The developer asks which prompt version, which chunks, which tool calls, which model, and what it cost. Nobody can say, because only the final answer was logged.",
                    "“This answer was wrong.” Which prompt? Which chunks? Which tool call? Nobody logged it.")
tr_problem.box(20, 50, 260, 90, "bad answer (screenshot)", "pink", size=19)
tr_problem.arrow(286, 95, 366, 95)
tr_problem.box(372, 40, 370, 110, "what we logged: the final text", "y", sub="prompt? chunks? tools? cost? unknown", size=17, subsize=14)
tr_problem.note(380, 200, "can't reproduce it, can't fix it, can't add a test", "red")

tr_analogy = Doodle(760, 250, "Doodle of a flight recorder. Every step of the flight is recorded, with time stamps and readings. After an incident investigators replay the flight to see what happened and why.",
                    "A flight recorder: every step recorded, so an investigator can replay what happened.")
tr_analogy.icon("ship", 40, 50, 1.1, fill="blue")
tr_analogy.note(90, 150, "the flight", "pen")
tr_analogy.box(250, 50, 200, 90, "recorder", "y", sub="every step, timed", size=20, subsize=13)
tr_analogy.arrow(190, 90, 254, 90)
tr_analogy.arrow(456, 90, 550, 90)
tr_analogy.icon("magnifier", 556, 55, 1.2, fill="green")
tr_analogy.note(630, 150, "replay and find out why", "green")

tr_how = Doodle(760, 290, "Tracing. One request is a trace made of spans: route, retrieval with the chunk ids and scores, prompt build with the prompt version and token counts, model call with model name, tokens, cost and delay, each tool call with arguments and result, guard checks. Traces go to a store. From there: replay a bad request, filter by category or cost, sample into the eval set, and alert on cost, delay and failure rates.",
                "One request, one trace, many spans. Store it, search it, replay it, test it.")
tr_how.box(14, 20, 480, 36, "request 7f3a · 4.1 s · €0.021 · prompt v12", "blue", size=16)
spans = [("route: returns", 40, 60), ("retrieve: 5 chunks (ids, scores)", 60, 120), ("prompt: 5,800 tokens (5,000 cached)", 120, 200), ("model: medium · 1.9 s · €0.017", 200, 330), ("guard: ok", 340, 360)]
for i, (t, a, b) in enumerate(spans):
    tr_how.box(14 + a // 2, 64 + i * 34, 330, 28, t, "y" if i % 2 else "paper", size=14)
tr_how.arrow(500, 120, 560, 120)
tr_how.db(630, 60, None, w=130)
tr_how.head(630, 140, "trace store", size=18)
tr_how.note(630, 180, "replay · search · alert", "pen")
tr_how.note(630, 212, "failures → eval set", "green")
tr_how.note(380, 270, "log the inputs of every step, not just the last output", "pen")

TR = dict(
    slug="llm-tracing",
    kicker="a.k.a. “the flight recorder for answers”",
    tldr="A bad answer is only fixable if you can see <b>how it was made</b>. <b>Tracing</b> records every request as a trace of steps: the route, the retrieved chunk ids and scores, the exact prompt and its version, the model, tokens, cost and delay, each tool call and its result, and each guard decision. With traces you can replay a failure, search by category or cost, alert on drift, and turn real failures into eval cases.",
    chips=[("Family", "running it"), ("Standards", "OpenTelemetry, with GenAI semantic conventions"), ("Lives in", "Langfuse, LangSmith, Arize Phoenix, Braintrust, or your own"), ("Pairs with", "eval sets, LLM-as-judge, every other pattern")],
    problem="""  <p class="lead">The product owner sends a screenshot: <i>“the assistant gave the wrong return period.”</i> The developer asks: which prompt version? which chunks came back? did it call a tool? which model? what did it cost? The only thing the logs hold is the <span class="hl-pink">final text</span>. The failure can't be reproduced, so it can't be fixed or turned into a test.</p>
  <ul>
    <li><b>Hidden steps</b>: the answer is the end of a chain of decisions nobody recorded.</li>
    <li><b>Costs and delays surprise you</b>: no per-step numbers.</li>
    <li><b>Drift goes unseen</b>: quality slides after a model update and nothing says when.</li>
  </ul>""",
    problem_figs=[tr_problem],
    analogy_side="a flight recorder",
    analogy="""  <p>A <b>flight recorder</b> captures each step with its time and readings, so after an incident investigators can replay what happened and why. It's not for flying the plane, it's for learning from the flight. An LLM request is a short flight with a few decisions in it, and the recorder is just as valuable.</p>
  <ul>
    <li>Recording only the landing tells you nothing about the descent.</li>
    <li>Recorders must keep personal data out of the black box (see privacy).</li>
  </ul>""",
    analogy_figs=[tr_analogy],
    map=[("The flight", "One user request"),
         ("Each reading", "A span: route, retrieval, prompt, model call, tool call, guard"),
         ("Time stamps", "Start time, duration, tokens and cost on each span"),
         ("The black box", "A trace store you can search"),
         ("The investigation", "Replay, compare to a good run, add the case to the eval set")],
    how_side="trace every step, keep, search, feed back",
    how="""  <p>Wrap each step in a <b>span</b>: its inputs, its outputs, its duration, and for model calls the model name, token counts and cost. A request's spans form a <b>trace</b> tagged with the prompt version, the user's category and an outcome. Send traces to a store. From there you <b>replay</b> a failure with the same inputs, <b>filter</b> by category, cost or delay, <b>sample</b> bad ones into the eval set, and put <b>alerts</b> on cost per request, delay, error and block rates, and judge scores on sampled traffic.</p>""",
    how_figs=[tr_how],
    steps=[("Pick a trace format", "OpenTelemetry spans, or a tool's SDK built on them."),
           ("Wrap each step", "Route, retrieval, prompt build, model call, tool call, guard, with inputs and outputs."),
           ("Tag the trace", "Prompt version, model, category, user segment, outcome."),
           ("Mind privacy", "Mask personal data before storing, set retention, restrict who can read traces."),
           ("Alert on trends", "Cost per request, delay, error rate, guard blocks, judge scores on a sample."),
           ("Close the loop", "Add each failure you diagnose to the eval set.")],
    vocab=[("Trace", "The record of everything that happened for one request."),
           ("Span", "One step inside a trace, with a start, a duration, inputs and outputs."),
           ("OpenTelemetry", "A standard for traces, metrics and logs, with conventions for generative AI."),
           ("Prompt version", "An id for the exact prompt text used, so a run can be reproduced."),
           ("Online eval", "Scoring a sample of live traffic, for example with a judge."),
           ("Retention", "How long traces are kept, which for personal data should be short.")],
    code=dict(file="support/tracing.py", note="Python · OpenTelemetry", src="""
from opentelemetry import trace
tracer = trace.get_tracer("support-assistant")

def answer(question, session):
    with tracer.start_as_current_span("request") as root:
        root.set_attribute("prompt.version", PROMPT_VERSION)
        with tracer.start_as_current_span("retrieve") as s:
            chunks = search(question)
            s.set_attribute("chunks.ids", [c.id for c in chunks])
            s.set_attribute("chunks.scores", [round(c.score, 3) for c in chunks])
        with tracer.start_as_current_span("llm.call") as s:
            out = llm(build(session, question, chunks))
            s.set_attribute("llm.model", out.model)
            s.set_attribute("llm.tokens.input", out.usage.input)
            s.set_attribute("llm.tokens.cached", out.usage.cached)
            s.set_attribute("llm.cost_eur", out.cost)
        root.set_attribute("outcome", "answered")
        return out.text
"""),
    tools="tools: OpenTelemetry with any backend, Langfuse, LangSmith, Arize Phoenix, Braintrust, Helicone, Datadog LLM Observability; gateways that log for you.",
    gains=["<b>Bad answers can be replayed</b> with the same inputs.",
           "<b>Costs and delays have owners</b>: seen per step and per category.",
           "<b>Drift is noticed</b> through alerts and sampled scores.",
           "<b>Feeds the evals</b>: real failures become test cases."],
    losses=["<b>Storage and cost</b> for large prompts and outputs.",
            "<b>Privacy risk</b>: traces can hold personal data and secrets.",
            "<b>Instrumentation work</b> across steps and services.",
            "<b>Data is not insight</b>: traces need reading and alerts."],
    baseline="Each line compares <b>logging only the final answer</b> to <b>a trace of every step with prompt versions, costs and tool calls</b>.",
    ratings=[(4, 3, "More to wrap and a store to run."),
             (3, 4, "Failures are found and fixed."),
             (3, 3, "Neutral."),
             (3, 3, "Detects odd behaviour; stores sensitive text."),
             (4, 4, "Tracing is cheap; it finds the slow step."),
             (4, 3, "Storage costs; it finds the expensive step."),
             (2, 5, "Real failures become test cases."),
             (1, 5, "This is observability."),
             (3, 4, "Compare versions on real traffic.")],
    pitfalls=[("Logging only the output", "A wrong answer can't be traced to a cause.", "log inputs and outputs of every step, with versions."),
              ("Personal data in traces", "Names, emails and card digits sit in a searchable store.", "mask before storing, limit access and set a short retention."),
              ("No prompt version", "A change to the prompt can't be linked to a change in results.", "stamp every trace with a prompt and model version."),
              ("Dashboards nobody reads", "Costs creep up for months.", "set alerts on cost per request, delay and block rates.")],
    use=["Any LLM app with real users.",
         "Multi-step flows: retrieval, tools, agents.",
         "You need to explain or reproduce a specific answer."],
    skip=["A throwaway script where the output is read once.",
          "Data that may never be stored: trace shapes and numbers only, not content."],
    related=["<b>Eval sets</b>", "<b>LLM-as-judge</b>", "<b>The agent loop</b>", "<b>Prompt caching</b>"],
    quiz=[("What is a span, and what is a trace?", "A span is one step with its inputs, outputs and timing; a trace is all the spans for one request."),
          ("Why stamp every trace with a prompt version?", "So you can link a change in behaviour to a change in the prompt and reproduce the run."),
          ("What privacy step is needed before storing traces?", "Mask personal data, restrict access and set a short retention."),
          ("How do traces improve the eval set?", "A diagnosed failure is added as a new case so it can't return unnoticed.")],
    quiz_sit=[("Average cost per answer doubled last week and the support team hasn't changed anything. Where do you look?",
               "At the traces: group cost by prompt version, model, category and tier. Look for a version with fewer cached tokens, more escalations, longer histories or agent runs with more steps. Fix that cause and add an alert on cost per request.")],
    try_it="Add spans around the retrieval and model call of any LLM script, recording chunk ids, prompt version, tokens and cost. Run 20 requests, find the slowest and the costliest, and write down what made each so.",
    remember="Record the <span class=\"hl\">flight</span>, not just the landing.",
    sources=["OpenTelemetry, “Semantic conventions for generative AI systems”.",
             "Hamel Husain, “A Field Guide to Rapidly Improving AI Products” (2025).",
             "Chip Huyen, <i>AI Engineering</i> (2025), on monitoring and observability.",
             "Langfuse and Arize Phoenix documentation on tracing."],
)

NOTES = [PCA, MC, TR]
