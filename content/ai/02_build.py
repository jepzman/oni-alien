# Vol. 10 · Making it do work: Prompt Chaining, Routing, Tool Use, The Agent Loop, Orchestrator and Workers, Human in the Loop.
# Same shop and support assistant as 01_facts.py. Workflows (your code picks the next step) come before agents (the model does).

# ------------------------------------------------------------------ 05 Prompt chaining
pc_problem = Doodle(760, 250, "Doodle of one giant prompt that asks the model to read an email, find the order, check the policy, decide on a refund, and write a polite reply, all at once. The reply is polite but skips the policy check, and nobody can tell which part went wrong.",
                    "One prompt, five jobs. It does four of them and you can't tell which one it skipped.")
pc_problem.box(20, 50, 380, 130, "ONE BIG PROMPT", "pink", sub="read · find order · check policy · decide · write", size=22, subsize=15)
pc_problem.arrow(406, 115, 486, 115)
pc_problem.box(492, 70, 250, 90, "polite reply", "y", sub="policy check: skipped", size=21, subsize=15)
pc_problem.note(260, 215, "which step failed? no way to tell", "red")

pc_analogy = Doodle(760, 250, "Doodle of an assembly line. Each station does one small job and checks it before passing the part on: cut, drill, paint, inspect. A defect is caught at the station that made it.",
                    "An assembly line: one small job per station, a check before the part moves on.")
for i, (t, f) in enumerate([("cut", "blue"), ("drill", "y"), ("paint", "green"), ("inspect", "pink")]):
    pc_analogy.box(30 + i * 180, 60, 140, 80, t, f, size=22)
    if i:
        pc_analogy.arrow(30 + i * 180 - 36, 100, 30 + i * 180 - 4, 100)
pc_analogy.note(380, 190, "a bad part is stopped where it was made", "green")

pc_how = Doodle(760, 280, "Prompt chaining for the support assistant. Step 1 classifies the email and extracts the order id as JSON. A code gate checks the JSON. Step 2 fetches the order and drafts a decision using the policy. A gate checks the decision is one of three allowed values. Step 3 writes the reply in the shop's tone. Each step is a separate model call with a small prompt.",
                "Each call has one job and a small prompt. Plain code checks between the calls.")
pc_how.box(14, 70, 150, 80, "1 extract", "blue", sub="intent + order id (JSON)", size=20, subsize=13)
pc_how.arrow(168, 110, 210, 110)
pc_how.box(214, 80, 70, 60, "gate", "paper", sub="valid?", size=17, subsize=12)
pc_how.arrow(288, 110, 330, 110)
pc_how.box(334, 70, 150, 80, "2 decide", "y", sub="policy → refund / swap / no", size=20, subsize=13)
pc_how.arrow(488, 110, 530, 110)
pc_how.box(534, 80, 70, 60, "gate", "paper", sub="allowed?", size=17, subsize=12)
pc_how.arrow(608, 110, 650, 110)
pc_how.box(654, 70, 96, 80, "3 write", "green", sub="tone", size=20, subsize=13)
pc_how.arrow(249, 146, 249, 220, dash=True)
pc_how.note(249, 240, "fail → retry once, else a human", "red")
pc_how.note(480, 240, "each step can be tested alone", "pen")

PC = dict(
    slug="prompt-chaining",
    kicker="a.k.a. “small prompts in a row”",
    tldr="<b>Prompt chaining</b> splits one big prompt into a fixed sequence of small ones. Each call does <b>one job</b>, its output is checked by plain code, and only then does the next call run. You trade a little delay for answers that are easier to get right, easier to test one step at a time, and easier to fix. It is the first thing to try before an agent.",
    chips=[("Family", "making it do work"), ("Kind", "workflow (your code decides the order)"), ("Named by", "Anthropic, “Building effective agents”, 2024"), ("Pairs with", "structured output, routing, evals")],
    problem="""  <p class="lead">The first support prompt asks for everything at once: <i>read the email, find the order, check the policy, decide on a refund, write a polite reply.</i> It usually works. Then a reply arrives that is warm and well written and <span class="hl-pink">never checked the policy</span>, and a refund goes out. With one prompt, nobody can say which of the five jobs went wrong.</p>
  <ul>
    <li><b>Jobs compete</b>: the model drops the dull step to polish the friendly one.</li>
    <li><b>No seams to test</b>: you can only grade the final reply.</li>
    <li><b>No place for a check</b>: nothing runs between “decide” and “send”.</li>
  </ul>""",
    problem_figs=[pc_problem],
    analogy_side="assembly line",
    analogy="""  <p>A factory doesn't ask one worker to cut, drill, paint and inspect. Each <b>station</b> does one small job and checks it, so a bad part is stopped where it was made. The line is slower than a heroic single worker on a good day and far better on an average one.</p>
  <ul>
    <li>Stations can be improved, tested and replaced one at a time.</li>
    <li>The path is fixed: the line doesn't decide to skip painting.</li>
  </ul>""",
    analogy_figs=[pc_analogy],
    map=[("A station", "One model call with a short prompt and one job"),
         ("The part moving along", "The output of one call, passed to the next"),
         ("The inspector between stations", "A gate in code: schema check, allowed values, a rule"),
         ("A rejected part", "Retry once, then hand to a person"),
         ("The line layout", "Fixed in your code, not chosen by the model")],
    how_side="small prompts with gates between",
    how="""  <p>Write down the jobs the big prompt was doing and give each its own call. Every call returns something checkable (usually JSON), and a <b>gate</b> in ordinary code verifies it before the next call runs. A failed gate retries once with the error message, then goes to a person. Because the path is fixed, the chain is predictable and each step has its own tests.</p>""",
    how_figs=[pc_how],
    steps=[("List the jobs", "Extract, look up, decide, write: one verb each."),
           ("One prompt per job", "Short, with its own examples and output format."),
           ("Return data between steps", "JSON that code can check, not prose the next prompt has to interpret."),
           ("Add gates", "Validate shape and allowed values; check rules that must never be broken."),
           ("Handle failure", "Retry once with the error; then a person or a safe default."),
           ("Test each step alone", "Every step gets its own small eval set.")],
    vocab=[("Chain", "A fixed sequence of model calls, each feeding the next."),
           ("Gate", "A programmatic check between steps that stops bad output travelling on."),
           ("Workflow", "A system where your code decides the path through model calls."),
           ("Agent", "A system where the model decides the path (see the agent loop)."),
           ("Step prompt", "A short prompt for one job."),
           ("Retry with error", "Calling again with the validation message so the model can correct itself.")],
    code=dict(file="support/chain.py", note="Python · generic client", src="""
def handle(email: str) -> str:
    facts = llm_json(EXTRACT, email)                  # step 1: {"intent": ..., "order_id": ...}
    require(facts["intent"] in INTENTS and facts["order_id"])      # gate: plain code

    order = orders.get(facts["order_id"])             # a lookup, no model
    decision = llm_json(DECIDE, {"order": order, "policy": policy_for(order)})  # step 2
    require(decision["action"] in {"refund", "swap", "decline"})   # gate

    return llm(WRITE_REPLY, {"decision": decision, "tone": TONE})   # step 3
"""),
    tools="tools: plain functions, Pydantic or JSON Schema for gates; orchestration in LangGraph, Prefect, Temporal or a simple script; the pattern needs no framework.",
    gains=["<b>Each step is simpler</b>: a short prompt does one job well.",
           "<b>Gates catch mistakes early</b>: before an email is sent, not after.",
           "<b>Testable in parts</b>: you know which step regressed.",
           "<b>Mix models</b>: a small cheap model for extraction, a larger one for the decision."],
    losses=["<b>More calls</b>: more delay and more cost than a single prompt.",
            "<b>Fixed path</b>: unexpected requests don't fit the chain.",
            "<b>Errors can compound</b>: a wrong step 1 spoils step 2.",
            "<b>More code and prompts</b> to keep in step."],
    baseline="Each line compares <b>one prompt that does five jobs</b> to <b>a chain of three small calls with gates</b>.",
    ratings=[(4, 3, "More pieces, but each is easy to read."),
             (3, 4, "Each job gets full attention."),
             (3, 5, "Gates enforce the shape and the rules."),
             (2, 4, "The policy check can't be skipped."),
             (4, 3, "Three calls in series."),
             (4, 3, "More calls, though some can use a small model."),
             (2, 5, "Every step has its own tests."),
             (2, 4, "You can see which step produced what."),
             (2, 4, "Replace or improve one station.")],
    pitfalls=[("Chain for everything", "Every task becomes five calls, though one prompt was fine.", "start with a single prompt; split only where evals show a failing job."),
              ("Prose between steps", "Step 2 has to interpret step 1's chatty answer.", "pass JSON and validate it."),
              ("No gate", "A wrong extraction flows through to a refund.", "check shape and business rules between every pair of steps."),
              ("Unbounded retries", "A step that keeps failing loops and burns tokens.", "retry once, then escalate.")],
    use=["The task splits cleanly into fixed steps.",
         "One step must never be skipped (a policy check).",
         "You want to test or change one part without touching the rest."],
    skip=["A single prompt already passes your evals.",
          "The steps depend on what is found along the way: consider an agent loop.",
          "Latency is critical and the steps could run in parallel instead."],
    related=["<b>Structured output</b>", "<b>Routing</b>", "<b>The agent loop</b>", "<b>Eval sets</b>"],
    quiz=[("What is the main reason to split one prompt into a chain?", "Each call does one job well, and gates and tests can sit between them."),
          ("What is a gate?", "A check in ordinary code between steps that stops bad output from travelling on."),
          ("How does a chain differ from an agent?", "In a chain your code fixes the order of steps; in an agent the model chooses the next step."),
          ("Why pass JSON between steps?", "Code can validate it; prose would have to be reinterpreted by the next prompt.")],
    quiz_sit=[("The chain works, but replies take 9 seconds. Steps 1 and 3 each take about 2 seconds, step 2 takes 5. What do you try?",
               "Look at step 2 first: shorten its prompt and context, or use a faster model if evals hold. Move the order lookup to run alongside step 1. Don't merge the steps back together before you have measured each.")],
    try_it="Take a prompt of yours that does three jobs. Split it into three calls with JSON between them and one gate. Run 20 real inputs through both and count how many are fully right in each version.",
    remember="One <span class=\"hl\">station</span>, one job, one check before the next.",
    sources=["Anthropic, “Building effective agents” (2024): prompt chaining and workflows versus agents.",
             "Chip Huyen, <i>AI Engineering</i> (2025), on compound AI systems.",
             "Matei Zaharia et al., “The Shift from Models to Compound AI Systems” (2024).",
             "Pydantic documentation on validation."],
)

# ------------------------------------------------------------------ 06 Routing
rt_problem = Doodle(760, 250, "Doodle of every customer message going to one big, expensive prompt that knows about orders, returns, product advice, complaints and store opening hours. It is long and slow, and the opening-hours question pays for all of it.",
                    "One prompt for every kind of message: slow, pricey, and good at none.")
rt_problem.box(20, 50, 220, 120, "all messages", "blue", sub="hours? · refund? · which kettle? · I'm furious", size=20, subsize=13)
rt_problem.arrow(246, 110, 346, 110)
rt_problem.box(352, 40, 380, 140, "THE ONE BIG PROMPT", "pink", sub="orders + returns + products + tone + stores + legal…", size=22, subsize=14)
rt_problem.note(380, 220, "“when do you open?” pays for the whole thing", "red")

rt_analogy = Doodle(760, 250, "Doodle of a hospital triage desk. A nurse spends thirty seconds on each arrival and sends them to the right place: the pharmacy, a clinic or the emergency room. Specialists never see the patients they are not for.",
                    "Triage: a quick look at the door, then the right room.")
rt_analogy.icon("bell", 40, 80, 1.3, fill="y")
rt_analogy.note(90, 175, "triage desk", "pen")
for i, (t, f) in enumerate([("pharmacy", "green"), ("clinic", "blue"), ("emergency", "pink")]):
    rt_analogy.arrow(150, 105, 320, 60 + i * 60)
    rt_analogy.box(326, 36 + i * 60, 180, 48, t, f, size=19)
rt_analogy.note(630, 130, "30 seconds, one look", "green")

rt_how = Doodle(760, 280, "Routing. A small, cheap classifier model reads the message and returns one label with a confidence. Code sends 'hours' to a lookup with no model, 'order status' to the order tool path, 'returns' to the RAG prompt, and 'angry or unsure' to a person. Low confidence goes to the human route.",
                "A small classifier labels the message, then code picks the route.")
rt_how.box(14, 100, 130, 70, "message", "blue", size=19)
rt_how.arrow(148, 135, 198, 135)
rt_how.box(204, 100, 140, 70, "classifier", "y", sub="small model, 1 label", size=19, subsize=13)
for i, (t, s, f) in enumerate([("hours", "static answer, no model", "paper"), ("order status", "tool path", "green"), ("returns", "RAG prompt", "blue"), ("angry / unsure", "a person", "pink")]):
    y = 20 + i * 62
    rt_how.arrow(350, 135, 430, y + 24)
    rt_how.box(436, y, 300, 50, f"{t} → {s}", f, size=16)
rt_how.note(250, 215, "confidence < 0.7 → person", "red")

RT = dict(
    slug="routing",
    kicker="a.k.a. “triage first”",
    tldr="<b>Routing</b> classifies a request first, then sends it down the path built for that kind: a canned answer, a tool, a focused prompt, a cheaper or stronger model, or a person. The classifier is small and fast, the specialised paths are short and easy to test, and anything it isn't sure about goes to a human. Easy traffic stops paying for hard-case machinery.",
    chips=[("Family", "making it do work"), ("Kind", "workflow"), ("Uses", "a small model or a plain classifier"), ("Pairs with", "model cascade, prompt chaining, guardrails")],
    problem="""  <p class="lead">The assistant has one prompt for everything: orders, returns, product advice, complaints, opening hours, legal questions. It has grown to 4,000 tokens, and <i>“when do you open on Sunday?”</i> pays for all of it. Meanwhile the returns rules and the complaint tone keep <span class="hl-pink">contradicting each other</span>, because they share one prompt.</p>
  <ul>
    <li><b>Slow and costly for easy traffic</b>: a static question costs as much as a hard one.</li>
    <li><b>Prompts that fight</b>: advice that helps one kind of request hurts another.</li>
    <li><b>No place for a human</b>: angry customers and legal questions get the same treatment as the rest.</li>
  </ul>""",
    problem_figs=[rt_problem],
    analogy_side="triage",
    analogy="""  <p>An emergency department doesn't send every arrival to a surgeon. A <b>triage</b> nurse looks for thirty seconds and sends each person to the pharmacy, a clinic or the emergency room. The specialists get focused work, and the nurse's most important rule is: when unsure, treat it as more serious.</p>
  <ul>
    <li>A wrong triage is costly, so measure it.</li>
    <li>The desk is fast because it does one small thing.</li>
  </ul>""",
    analogy_figs=[rt_analogy],
    map=[("The triage nurse", "The classifier: a small model or a plain rules function"),
         ("The category", "A label from a short, fixed list"),
         ("The right room", "A route: a prompt, a tool path, a model, or a person"),
         ("“When unsure, escalate”", "Low confidence goes to the safest route"),
         ("Reviewing triage errors", "Evals on the router itself")],
    how_side="classify, then dispatch",
    how="""  <p>Define a short list of categories, each with a route. A <b>small model</b> (or even rules or a trained classifier) reads the message and returns one label, ideally with a confidence. Your code then dispatches: static answers need no model at all, order questions go to the tool path, returns questions to the retrieval prompt, and anything angry, legal or uncertain goes to a person. Routes can use <b>different models</b>, a small one for easy kinds and a larger one for hard.</p>""",
    how_figs=[rt_how],
    steps=[("List the kinds of request", "From real traffic: five to ten categories, plus “other”."),
           ("Give each a route", "Static answer, tool, prompt, model or person."),
           ("Build the classifier", "A small model with a few examples per label, returning JSON."),
           ("Add an escape", "Low confidence or “other” goes to the safest route."),
           ("Evaluate the router alone", "Accuracy per label on labelled real messages, and what each error costs."),
           ("Review the mix", "Re-check categories monthly as the traffic changes.")],
    vocab=[("Router", "The step that picks the route for a request."),
           ("Label", "One of the fixed categories the router may return."),
           ("Confidence", "How sure the classifier is; below a threshold the route is the safe one."),
           ("Fallback route", "Where unknown or low-confidence requests go."),
           ("Intent", "What the customer wants to do."),
           ("Specialist prompt", "A short prompt written for one category.")],
    code=dict(file="support/router.py", note="Python · generic client", src="""
ROUTES = {
    "hours":    lambda m: STORE_HOURS,                 # no model at all
    "order":    lambda m: order_agent(m),              # tool path
    "returns":  lambda m: rag_answer(m),               # retrieval prompt
    "human":    lambda m: hand_to_person(m),
}

def route(message: str):
    label, conf = llm_json(CLASSIFY, message, model="small")   # {"label": "...", "confidence": 0.93}
    if label not in ROUTES or conf < 0.7:                      # unsure -> the safe route
        label = "human"
    return ROUTES[label](message)
"""),
    tools="tools: a small model with JSON output, scikit-learn or fastText classifiers, embedding-based nearest-example routing, framework routers in LangGraph and LlamaIndex.",
    gains=["<b>Cheaper traffic</b>: easy kinds use short prompts or no model.",
           "<b>Focused prompts</b>: each is shorter, clearer and easier to test.",
           "<b>Safe escape</b>: unsure, angry and legal requests reach a person.",
           "<b>Different models</b> per route where it pays."],
    losses=["<b>A new failure mode</b>: a misrouted request gets a confident wrong path.",
            "<b>An extra call</b> before every answer.",
            "<b>Categories drift</b> as customers ask new things.",
            "<b>More prompts</b> to keep up to date."],
    baseline="Each line compares <b>one prompt for every message</b> to <b>a small router with focused routes and a human escape</b>.",
    ratings=[(5, 3, "A router plus several short routes."),
             (3, 4, "Each kind gets a focused prompt."),
             (3, 4, "Narrow routes behave more alike."),
             (2, 4, "Unsure and sensitive cases go to a person."),
             (3, 4, "Easy requests skip the heavy prompt."),
             (3, 4, "Easy traffic stops paying for hard cases."),
             (2, 4, "Router and routes are tested separately."),
             (2, 4, "Labels show up in the traces."),
             (2, 4, "A new category is a new route.")],
    pitfalls=[("Router not evaluated", "It sends 15 percent of returns questions to “hours” and nobody notices.", "keep a labelled set and report accuracy per label."),
              ("No escape route", "Unknown messages are forced into the nearest category.", "add “other” and a confidence threshold."),
              ("Too many categories", "Thirty labels overlap and the classifier flips between them.", "start with five to ten; split a label only when data shows a need."),
              ("Router on the big model", "The routing call costs as much as the answer.", "use a small model or plain rules.")],
    use=["Traffic falls into clearly different kinds.",
         "Some kinds are easy and cheap, others hard or sensitive.",
         "One prompt has grown into a pile of conflicting rules."],
    skip=["One kind of request: there is nothing to route.",
          "The kinds blur and overlap: improve the prompt or use an agent loop.",
          "A misroute is very costly and you can't evaluate the router yet."],
    related=["<b>Model cascade &amp; fallback</b>", "<b>Prompt chaining</b>", "<b>Guardrails</b>", "<b>Human in the loop</b>", "<b>Eval sets</b>"],
    quiz=[("What does a router do?", "It classifies a request, then code sends it to the route built for that kind."),
          ("Why should the router use a small model?", "It is called on every request, so it must be fast and cheap."),
          ("What should happen when the router is unsure?", "Send the request to the safest route, usually a person."),
          ("How do you know the router works?", "Measure its accuracy per label on labelled real messages.")],
    quiz_sit=[("A new campaign brings questions about gift cards. The router labels them “returns” and the assistant gives wrong answers. What do you do?",
               "Add a “gift cards” category with its own route (or send them to a person for now), add labelled examples to the router's eval set, and lower the confidence needed to escalate until the new route exists.")],
    try_it="Collect 50 real support messages and label them by hand into five kinds. Write a classifier prompt for a small model, run all 50, and count the errors per label. Decide which errors are acceptable and which need a human route.",
    remember="<span class=\"hl\">Triage</span> at the door: a quick look, the right room, and when unsure the safest one.",
    sources=["Anthropic, “Building effective agents” (2024): routing.",
             "Lingjiao Chen, Matei Zaharia and James Zou, “FrugalGPT” (2023).",
             "Chip Huyen, <i>AI Engineering</i> (2025), on routers and gateways.",
             "scikit-learn and fastText documentation on text classification."],
)

# ------------------------------------------------------------------ 07 Tool use
tu_problem = Doodle(760, 250, "Doodle of a customer asking where order 9001 is. The model, with no tools, says 'it should arrive in two to three working days', which it has made up, because it cannot see the order system.",
                    "A model can't see your systems. Ask where order 9001 is and it will guess.")
tu_problem.box(20, 60, 230, 90, "“where's order 9001?”", "blue", size=19)
tu_problem.arrow(256, 105, 346, 105)
tu_problem.box(352, 60, 140, 90, "model", "y", sub="no access", size=22, subsize=14)
tu_problem.arrow(498, 105, 568, 105)
tu_problem.box(574, 60, 170, 90, "“2–3 working days”", "pink", sub="invented", size=17, subsize=14)
tu_problem.icon("server", 400, 170, 0.6, fill="paper")
tu_problem.note(470, 220, "the order system is right there, unreachable", "red")

tu_analogy = Doodle(760, 250, "Doodle of a manager and a personal assistant. The manager cannot dial the phone herself in this story. She says 'please look up order 9001', the assistant does it and reads back the result, and the manager then decides what to tell the customer.",
                    "The manager decides what to look up. The assistant does the lookup and reads it back.")
tu_analogy.icon("crown", 40, 60, 1.2, fill="y")
tu_analogy.note(80, 150, "model: asks", "pen")
tu_analogy.arrow(150, 90, 330, 90, label="“look up order 9001”", lx=240, ly=70)
tu_analogy.icon("phone", 340, 60, 1.2, fill="green")
tu_analogy.note(380, 150, "your code: does", "pen")
tu_analogy.arrow(330, 120, 150, 120, label="“shipped, due Thursday”", lx=240, ly=142, dash=True)
tu_analogy.note(540, 100, "the model never touches the system", "green")

tu_how = Doodle(760, 290, "Tool use. The request includes the question and a list of tool definitions with names, descriptions and JSON parameter schemas. The model replies with a tool call, get_order with order_id 9001. Your code validates and runs it, then sends the result back as a tool result. The model reads the result and writes the final answer.",
                "The model asks in JSON. Your code runs it. The result goes back in.")
tu_how.box(14, 40, 170, 70, "prompt + tool list", "blue", sub="name · description · schema", size=17, subsize=12)
tu_how.arrow(190, 75, 262, 75)
tu_how.box(268, 40, 140, 70, "model", "y", size=22)
tu_how.arrow(414, 75, 486, 75, label="tool call", lx=450, ly=58)
tu_how.box(492, 30, 250, 90, "get_order(order_id=9001)", "paper", sub="your code: validate, then run", size=17, subsize=13)
tu_how.arrow(616, 126, 616, 178, label="result", lx=660, ly=156)
tu_how.box(492, 184, 250, 60, "{status: shipped, due: Thu}", "green", size=16)
tu_how.arrow(486, 214, 340, 130, curve=(380, 200))
tu_how.note(190, 200, "model reads the result,", "pen")
tu_how.note(190, 224, "then answers the customer", "pen")

TU = dict(
    slug="tool-use",
    kicker="a.k.a. “function calling”",
    tldr="A model can only write text. <b>Tool use</b> lets it ask your code to do things: you describe each function (name, purpose, JSON parameters), the model replies with a <b>structured call</b> instead of prose, your code validates and runs it, and the result goes back in for the model to read. The model never touches your systems; your code does, with your checks.",
    chips=[("Family", "making it do work"), ("Also called", "function calling"), ("Standard", "tool schemas in JSON; MCP for sharing tools"), ("Pairs with", "agent loop, structured output, human in the loop")],
    problem="""  <p class="lead">A customer asks <i>“where is order 9001?”</i> The model has no access to the order system. It does what language models do: it produces a believable sentence, <span class="hl-pink">“it should arrive in two to three working days”</span>, and the customer plans around it. The order system is one function call away and the model cannot reach it.</p>
  <ul>
    <li><b>Guessing facts it could look up</b>: live stock, status, prices.</li>
    <li><b>No actions</b>: it can describe a refund but not issue one.</li>
    <li><b>Copy-paste glue</b>: without tools, a person has to carry data between the model and the systems.</li>
  </ul>""",
    problem_figs=[tu_problem],
    analogy_side="manager and assistant",
    analogy="""  <p>A manager decides <i>what</i> needs doing; her assistant does the dialling and reads back what came of it. The manager doesn't need the phone, and the assistant doesn't decide company policy. That split is the whole idea: the model <b>chooses</b>, your code <b>acts</b>, and your code can say no.</p>
  <ul>
    <li>The assistant can refuse a request that makes no sense.</li>
    <li>The manager only knows what the assistant reads back.</li>
  </ul>""",
    analogy_figs=[tu_analogy],
    map=[("The manager's request", "A tool call: a name and JSON arguments"),
         ("The assistant's job list", "Tool definitions: name, description, parameter schema"),
         ("Dialling the phone", "Your code runs the function, with validation and permissions"),
         ("Reading it back", "The tool result, sent into the next call"),
         ("“That's not allowed”", "An error result the model can read and react to")],
    how_side="describe, call, run, return",
    how="""  <p>Each request lists the <b>tools</b> the model may use, each with a name, a plain-language description and a JSON Schema for its arguments. When the model decides a tool is needed, its reply is a structured <b>tool call</b> instead of text. Your code checks the arguments, checks that <i>this user</i> may do this, runs the function, and returns the output as a <b>tool result</b>. The model then continues, either calling another tool or answering.</p>""",
    how_figs=[tu_how],
    steps=[("Choose few tools", "Start with two or three the assistant really needs."),
           ("Describe each one well", "A clear name, when to use it, and each parameter explained: this is prompt writing."),
           ("Give strict schemas", "Types, enums and required fields, so bad calls are caught."),
           ("Run with your permissions", "Check the arguments and the user's rights in code, never trust the model's claim."),
           ("Return small, useful results", "Only the fields needed; clear error messages when it fails."),
           ("Log every call", "Name, arguments, result, time, who asked.")],
    vocab=[("Tool", "A function you expose to the model, with a name, description and parameter schema."),
           ("Tool call", "The model's structured request to run a tool."),
           ("Tool result", "What your code returns to the model after running it."),
           ("JSON Schema", "A format for describing what valid arguments look like."),
           ("MCP", "Model Context Protocol: a shared way for apps to offer tools to models."),
           ("Read tool / write tool", "One that only looks things up, versus one that changes something.")],
    code=dict(file="support/tools.py", note="Python · generic client", src="""
TOOLS = [{
    "name": "get_order",
    "description": "Look up one order by id. Returns status, items and delivery date. Read-only.",
    "parameters": {"type": "object", "required": ["order_id"],
                   "properties": {"order_id": {"type": "string", "pattern": "^[0-9]{4,8}$"}}},
}]

def run_tool(call, user):
    if call.name == "get_order":
        order = orders.get(call.args["order_id"])
        if order is None or order.customer_id != user.id:     # your rule, not the model's
            return {"error": "no such order for this customer"}
        return {"status": order.status, "due": order.due, "items": order.items[:5]}
    return {"error": f"unknown tool {call.name}"}
"""),
    tools="tools: provider tool-calling APIs (Anthropic, OpenAI, Google), JSON Schema and Pydantic, MCP servers for sharing tools, LangChain and LlamaIndex tool wrappers.",
    gains=["<b>Real facts</b>: live data instead of guesses.",
           "<b>Real actions</b>: refunds, bookings and lookups, through your code.",
           "<b>Your rules stay in control</b>: permissions are checked outside the model.",
           "<b>Reusable</b>: the same tool works for many prompts and flows."],
    losses=["<b>The model may pick the wrong tool</b> or invent arguments.",
            "<b>Write tools are risky</b>: a wrong call changes something real.",
            "<b>Tool results are untrusted input</b> and can carry injected text.",
            "<b>More tokens</b>: definitions and results sit in every call."],
    baseline="Each line compares <b>a model that answers from memory</b> to <b>a model that can call a read-only order lookup</b>.",
    ratings=[(5, 3, "Tool definitions, a dispatcher and a loop of two calls."),
             (2, 5, "Answers come from the order system."),
             (3, 4, "Facts come from one source; arguments are validated."),
             (3, 3, "Your code checks rights; the lookup adds a new surface."),
             (4, 3, "A round trip to the tool."),
             (4, 3, "Definitions and results add tokens."),
             (2, 4, "Tools are plain functions you can test."),
             (2, 5, "Every call is a logged, structured event."),
             (2, 4, "A new tool is a new function and a description.")],
    pitfalls=[("Vague descriptions", "The model picks “search_orders” for a product question.", "write what each tool is for and when not to use it; test with real questions."),
              ("Trusting the model's arguments", "It asks for order 9002, someone else's, and your code returns it.", "check the user's rights in code on every call."),
              ("Giant tool results", "A list_orders call dumps 300 rows into the context.", "limit, filter and trim at the tool."),
              ("Write tools without a gate", "The model issues a €400 refund from one angry message.", "limit the amount and require approval above it (see human in the loop).")],
    use=["Answers depend on live data or private systems.",
         "The assistant must take actions, not just talk.",
         "The same functions serve several prompts or apps."],
    skip=["Facts that are static and fit in the prompt or a retrieval index.",
          "A task a fixed chain can do: call the function yourself in code.",
          "Actions that can't be undone and can't be gated by a person or a limit."],
    related=["<b>The agent loop</b>", "<b>Structured output</b>", "<b>Human in the loop</b>", "<b>Prompt injection defence</b>", "<b>Least privilege</b> (Vol. 5)"],
    quiz=[("Who actually runs the function in tool use?", "Your code. The model only returns a structured request to run it."),
          ("Where should permission checks happen?", "In your code, on every call, using the real user's rights, not the model's claim."),
          ("Why is a tool's description important?", "The model chooses tools from the descriptions, so it is effectively a prompt."),
          ("Why trim tool results?", "They go back into the context, so big results cost tokens and bury the answer.")],
    quiz_sit=[("The model calls get_order with an id from the customer's message, and it belongs to another customer. The call succeeds. What went wrong, and what do you fix?",
               "The tool didn't check ownership. Add a check that the order belongs to the signed-in customer inside the function, return a plain “no such order”, and add this case to the eval set as a test.")],
    try_it="Give a model one read-only tool for a toy database (orders or books). Write the description, ask ten questions, including two it should refuse to look up, and read the logged calls to see where the wrong arguments came from.",
    remember="The model <span class=\"hl\">asks</span>. Your code <span class=\"hl\">does</span>, after checking.",
    sources=["Anthropic, “Building effective agents” (2024), on tools and the agent-computer interface.",
             "Anthropic and OpenAI tool-use documentation.",
             "Model Context Protocol specification, modelcontextprotocol.io.",
             "OWASP, “Top 10 for LLM Applications”: excessive agency."],
)

# ------------------------------------------------------------------ 08 The agent loop
ag_problem = Doodle(760, 260, "Doodle of a fixed chain meeting a request it was not built for. A customer writes: my order arrived with one mug broken and I also want to change the address on the next order. The chain handles exactly one intent and misses half of the message.",
                    "The chain handles one intent. The customer brought two, and a problem that needs looking into.")
ag_problem.box(20, 60, 300, 90, "broken mug + new address", "blue", sub="two requests in one message", size=19, subsize=13)
ag_problem.arrow(326, 105, 396, 105)
ag_problem.box(402, 50, 180, 110, "chain", "y", sub="one intent, fixed 3 steps", size=22, subsize=14)
ag_problem.arrow(588, 105, 648, 105)
ag_problem.box(654, 70, 90, 70, "half", "pink", size=22)
ag_problem.note(380, 215, "how many steps? which tools? depends on what it finds", "red")

ag_analogy = Doodle(760, 250, "Doodle of a detective. She looks at the evidence, decides what to check next, checks it, looks again, and stops when the case is solved or when the chief says she has used her hours.",
                    "A detective: look, decide the next check, do it, look again, stop when solved or out of time.")
ag_analogy.icon("magnifier", 50, 50, 1.4, fill="y")
ag_analogy.box(240, 40, 150, 56, "look", "blue", size=19)
ag_analogy.arrow(396, 68, 450, 68)
ag_analogy.box(456, 40, 150, 56, "decide", "green", size=19)
ag_analogy.arrow(530, 102, 530, 138)
ag_analogy.box(456, 142, 150, 56, "do", "pink", size=19)
ag_analogy.arrow(450, 170, 320, 170, curve=(380, 215))
ag_analogy.note(330, 232, "repeat until solved, or out of hours", "pen")
ag_analogy.note(650, 120, "the chief sets the limit", "red")

ag_how = Doodle(760, 290, "The agent loop. The model receives the goal, tools and a step budget. At each step it either calls a tool, whose result is appended to the history, or returns a final answer. Code runs the tool, checks permissions, counts steps and tokens, and stops the loop at a limit and hands over to a person.",
                "Call a tool or finish. Repeat. Code holds the limits.")
ag_how.box(14, 40, 150, 70, "goal + tools", "blue", sub="+ budget: 8 steps", size=19, subsize=13)
ag_how.arrow(170, 75, 236, 75)
ag_how.box(242, 40, 150, 70, "model", "y", sub="tool or answer?", size=21, subsize=13)
ag_how.arrow(398, 62, 470, 62, label="tool call", lx=434, ly=44)
ag_how.box(476, 30, 160, 60, "run + check", "paper", sub="your code", size=18, subsize=13)
ag_how.arrow(556, 96, 556, 150, label="result", lx=600, ly=130)
ag_how.box(476, 156, 160, 56, "history grows", "green", size=17)
ag_how.arrow(470, 186, 320, 118, curve=(360, 190))
ag_how.arrow(317, 116, 317, 214, dash=True)
ag_how.box(242, 218, 150, 50, "final answer", "pink", size=17)
ag_how.box(540, 224, 210, 44, "limit hit → a person", "pink", size=16)
ag_how.arrow(646, 214, 646, 222, dash=True)

AG = dict(
    slug="agent-loop",
    kicker="a.k.a. “let the model drive”",
    tldr="An <b>agent</b> is a model calling tools in a loop and choosing each next step from what it has seen, until it decides it is done. It handles work where the steps can't be known in advance. It is also the most expensive, slowest and hardest to test pattern in the book, so it needs <b>hard limits</b> (steps, tokens, money, time), narrow tools and a way out to a person. Reach for it after a chain fails, not before.",
    chips=[("Family", "making it do work"), ("Origin", "ReAct: reasoning and acting, Yao et al., 2022"), ("Lives in", "a loop in your code, or an agent SDK"), ("Pairs with", "tool use, context management, human in the loop")],
    problem="""  <p class="lead">A customer writes: <i>“A mug arrived broken, and can you change the address on my next order?”</i> The three-step chain handles one intent. The real job needs the order looked up, the damage checked against the policy, a replacement offered, the second order found and its address changed. <span class="hl-pink">How many steps, and in which order, depends on what turns up</span>.</p>
  <ul>
    <li><b>Unknown length</b>: two lookups for one customer, six for another.</li>
    <li><b>Branching on findings</b>: the next call depends on the last result.</li>
    <li><b>Too many paths to draw</b>: a chain for every combination would never end.</li>
  </ul>""",
    problem_figs=[ag_problem],
    analogy_side="a detective",
    analogy="""  <p>A <b>detective</b> doesn't follow a script. She looks at what she has, decides the next thing to check, checks it, and looks again. She stops when the case is solved, or when the chief tells her time is up. The method is flexible, and the limit is what keeps it from running all year at your expense.</p>
  <ul>
    <li>She works well when the case is open-ended, and wastes time on a parking ticket.</li>
    <li>She keeps notes, which is the history that grows each turn.</li>
  </ul>""",
    analogy_figs=[ag_analogy],
    map=[("The case", "The goal in the first prompt"),
         ("Checking the evidence", "Calling a tool and reading the result"),
         ("The detective's notes", "The growing message history"),
         ("“Case closed”", "The model returns an answer instead of a tool call"),
         ("The chief's deadline", "Step, token, money and time limits in your code")],
    how_side="loop with limits",
    how="""  <p>Give the model a goal, a small set of tools and a budget. On each turn it either returns a <b>tool call</b>, which your code checks and runs and whose result is added to the history, or a <b>final answer</b>, which ends the loop. Your code, not the model, counts steps, tokens and cost, and stops the loop at the limit, returning what was found and handing over to a person.</p>""",
    how_figs=[ag_how],
    steps=[("Define done", "What counts as finished, and what the answer must contain."),
           ("Give a few sharp tools", "Read tools first; each does one thing and returns a little."),
           ("Set hard limits", "Maximum steps (for example 8), tokens, money and seconds."),
           ("Run the loop", "Call, run tools with permission checks, append results, repeat."),
           ("Detect stuck loops", "Same tool, same arguments twice means stop or change approach."),
           ("End safely", "On any limit, return the partial work and hand over to a person.")],
    vocab=[("Agent", "A model that picks its own next step by calling tools in a loop."),
           ("ReAct", "Reason, then act, then observe the result, and repeat."),
           ("Step budget", "The maximum number of loop turns allowed."),
           ("Trajectory", "The full record of one run: every thought, call and result."),
           ("Stop condition", "What ends the loop: a final answer or a limit."),
           ("Autonomy", "How much the agent may do without asking.")],
    code=dict(file="support/agent.py", note="Python · generic client", src="""
def run_agent(goal: str, user, max_steps: int = 8, max_cost: float = 0.50):
    history = [system(AGENT_RULES), user_msg(goal)]
    spent = 0.0
    for step in range(max_steps):
        reply = llm(history, tools=TOOLS)
        spent += reply.cost
        if spent > max_cost:
            break                                         # money limit, enforced by us
        if not reply.tool_calls:
            return reply.text                             # the model says it is done
        history.append(reply)
        for call in reply.tool_calls:
            history.append(tool_result(call, run_tool(call, user)))   # checked in run_tool
    return hand_to_person(goal, history)                  # out of steps or budget
"""),
    tools="tools: agent SDKs (Anthropic Agent SDK, OpenAI Agents SDK), LangGraph, LlamaIndex agents, Temporal for durable runs; or the loop above.",
    gains=["<b>Handles the unexpected</b>: the path follows what is found.",
           "<b>One design for many tasks</b>: new tools extend what it can do.",
           "<b>Less up-front flow design</b>: you describe the goal, not every branch.",
           "<b>Good for open-ended work</b> such as research and multi-step fixes."],
    losses=["<b>Cost and delay vary</b> from run to run.",
            "<b>Errors compound</b>: a wrong early step leads to more wrong steps.",
            "<b>Hard to test</b>: no two runs follow the same path.",
            "<b>Riskier</b>: more freedom, more ways to do the wrong thing."],
    baseline="Each line compares <b>a fixed three-step chain</b> to <b>an agent loop with tools, limits and a handover</b>.",
    ratings=[(4, 2, "The path is chosen at run time."),
             (3, 4, "Copes with cases the chain can't."),
             (4, 2, "Different path each run."),
             (3, 2, "More freedom to do the wrong thing."),
             (4, 2, "Several round trips of unknown number."),
             (4, 2, "Cost varies with the path; limits cap it."),
             (4, 2, "Hard to test with a fixed set of cases."),
             (3, 4, "Needs full traces; with them, easy to see."),
             (2, 4, "Add a tool, not a branch.")],
    pitfalls=[("No limits", "A loop retries a failing tool 200 times overnight.", "cap steps, tokens, money and time in code, and alert on hits."),
              ("Too many tools", "Twenty overlapping tools confuse the model.", "start with three to five; merge or remove overlapping ones."),
              ("Agent where a chain would do", "The task has three fixed steps but pays for a loop.", "write the chain first; move to an agent only when it can't cope."),
              ("No trace", "A bad run can't be explained or reproduced.", "log every call and result (see tracing).")],
    use=["The number and order of steps can't be known up front.",
         "The task needs several tools and branching on results.",
         "A chain has failed on too many real cases."],
    skip=["The steps are fixed: use a prompt chain.",
          "Errors are very costly and can't be gated: keep a person in the loop.",
          "Latency or cost must be predictable."],
    related=["<b>Tool use</b>", "<b>Prompt chaining</b>", "<b>Orchestrator and workers</b>", "<b>Human in the loop</b>", "<b>Tracing &amp; observability</b>"],
    quiz=[("What decides the next step in an agent loop?", "The model, from the goal and what the tools have returned so far."),
          ("Who should enforce the step and cost limits?", "Your code; never rely on the model to stop itself."),
          ("When should you prefer a prompt chain to an agent?", "When the steps are known and fixed; a chain is cheaper, faster and easier to test."),
          ("What should happen when the limit is reached?", "Return the partial work and hand over to a person.")],
    quiz_sit=[("An agent run for a refund request costs €2 and 40 seconds, because it calls search_orders six times with slightly different arguments. What do you do?",
               "Read the trace to find why: usually a vague tool description or a bloated result. Merge the tools, return fewer fields, add a rule to stop on repeated calls, and lower the step budget. If most runs are simple, route them to a fixed chain.")],
    try_it="Build the loop above with two read-only tools. Run ten tasks, five easy and five open-ended, and record steps, cost and success. Then solve the easy five with a three-step chain and compare.",
    remember="A <span class=\"hl\">detective</span> with a deadline: look, act, look again, and stop when the chief says so.",
    sources=["Shunyu Yao et al., “ReAct: Synergizing Reasoning and Acting in Language Models” (2022).",
             "Anthropic, “Building effective agents” (2024).",
             "Chip Huyen, <i>AI Engineering</i> (2025), on agents.",
             "OWASP, “Top 10 for LLM Applications”: excessive agency and unbounded consumption."],
)

# ------------------------------------------------------------------ 09 Orchestrator and workers
ow_problem = Doodle(760, 260, "Doodle of one agent asked to compare delivery charges across six countries. Its context fills with six sets of pages and tool output, it loses track of the first countries, and the answer drifts.",
                    "One agent, six countries: by country four, its desk is a mess.")
ow_problem.box(20, 40, 480, 170, None, "pink")
ow_problem.head(260, 72, "ONE AGENT'S CONTEXT", size=19)
for i, c in enumerate(["NL pages", "BE pages", "DE pages", "FR pages", "ES pages", "IT pages"]):
    ow_problem.note(140 + (i % 2) * 200, 112 + (i // 2) * 30, c, "")
ow_problem.arrow(506, 125, 576, 125)
ow_problem.box(582, 80, 160, 90, "mixes DE + FR", "y", size=15)
ow_problem.note(380, 240, "slow, one thing at a time, and it forgets", "red")

ow_analogy = Doodle(760, 250, "Doodle of a project lead with a team. The lead reads the brief, splits it into pieces, gives each team member one piece and a clean desk, and then reads their short reports and writes the summary. Members never see each other's mess.",
                    "A lead splits the brief. Each person works on a clean desk and reports back in a page.")
ow_analogy.icon("crown", 40, 50, 1.2, fill="y")
ow_analogy.note(80, 140, "lead", "pen")
for i in range(3):
    ow_analogy.arrow(150, 90, 330, 50 + i * 60)
    ow_analogy.box(336, 26 + i * 60, 160, 48, f"member {i + 1}", "blue", size=18)
    ow_analogy.arrow(502, 50 + i * 60, 600, 120, dash=True)
ow_analogy.box(606, 90, 130, 60, "summary", "green", size=19)
ow_analogy.note(380, 235, "short reports back, not full desks", "green")

ow_how = Doodle(760, 290, "Orchestrator and workers. The orchestrator model reads the request and plans subtasks at run time: one per country. It starts workers in parallel, each a fresh model call or small agent with only its own task, tools and a short instruction. Each returns a structured summary of a few lines. The orchestrator checks them and writes the final answer.",
                "The orchestrator plans at run time. Workers each get one task and a clean context.")
ow_how.box(14, 100, 140, 80, "orchestrator", "y", sub="plans subtasks", size=19, subsize=13)
for i, c in enumerate(["worker: NL", "worker: DE", "worker: FR"]):
    y = 30 + i * 80
    ow_how.arrow(160, 140, 250, y + 28)
    ow_how.box(256, y, 170, 56, c, "blue", sub="own tools, clean context", size=17, subsize=12)
    ow_how.arrow(432, y + 28, 520, 140, dash=True)
ow_how.box(526, 100, 220, 80, "check + combine", "green", sub="orchestrator writes answer", size=18, subsize=13)
ow_how.note(380, 270, "workers return a few lines, not their whole transcript", "pen")

OW = dict(
    slug="orchestrator-workers",
    kicker="a.k.a. “lead and team”",
    tldr="An <b>orchestrator</b> model reads a big task, splits it into subtasks <b>at run time</b>, and gives each to a <b>worker</b> with its own clean context. Workers run in parallel and send back short, structured reports, and the orchestrator combines them. It helps when a task is too wide for one context or has many independent parts, and it costs several times the tokens of a single agent, so use it only when the width pays for that.",
    chips=[("Family", "making it do work"), ("Also called", "multi-agent, subagents, map-reduce with models"), ("Differs from parallelisation", "the subtasks aren't known until the orchestrator plans them"), ("Pairs with", "agent loop, context management, tracing")],
    problem="""  <p class="lead">A buyer asks the assistant to compare the shop's delivery charges and return rules across six countries. One agent works through all six, and by country four its context is stuffed with pages and tool output. It <span class="hl-pink">mixes up Germany and France</span>, and it did six jobs one after another, taking minutes.</p>
  <ul>
    <li><b>Context overload</b>: all the research from every part sits in one window.</li>
    <li><b>Serial work</b>: independent parts wait in a queue.</li>
    <li><b>One mind on everything</b>: there is no check, and an early mistake taints the rest.</li>
  </ul>""",
    problem_figs=[ow_problem],
    analogy_side="lead and team",
    analogy="""  <p>A project lead reads the brief, decides the pieces, and gives each team member <b>one piece and a clean desk</b>. Members work at the same time and report back in a page. The lead reads the reports, spots conflicts and writes the summary. The lead never reads every member's raw notes, and that is the point.</p>
  <ul>
    <li>Briefing each member well is the lead's main skill.</li>
    <li>Splitting a small job among six people is slower, not faster.</li>
  </ul>""",
    analogy_figs=[ow_analogy],
    map=[("The lead", "The orchestrator model that plans and combines"),
         ("Splitting the brief", "Planning subtasks at run time"),
         ("A member on a clean desk", "A worker: a fresh call or small agent with its own context"),
         ("A one-page report", "A structured summary returned to the orchestrator"),
         ("The lead's summary", "The final answer, built from reports")],
    how_side="plan, fan out, report, combine",
    how="""  <p>The orchestrator receives the request and writes a <b>plan</b>: a list of subtasks, each with a clear instruction and the output format wanted. Your code starts a <b>worker</b> for each, often in parallel; each worker has only its own task, its own tools and a fresh context, so it can't be confused by the others. Workers return <b>short structured results</b>. The orchestrator checks them, asks for a redo where needed, and writes the answer.</p>""",
    how_figs=[ow_how],
    steps=[("Check it needs this", "Would a single agent or a plain parallel map do? Try those first."),
           ("Let the orchestrator plan", "Return a list of subtasks as JSON, each with goal, inputs and output format."),
           ("Brief each worker fully", "A worker knows nothing else: give it the goal, the limits and what “done” looks like."),
           ("Run workers with limits", "Parallel, each with its own step and cost budget."),
           ("Return summaries, not transcripts", "A few lines of structured results; keep the raw trace in logs."),
           ("Combine and verify", "The orchestrator checks gaps and conflicts before answering.")],
    vocab=[("Orchestrator", "The model that plans the work and combines the results."),
           ("Worker / subagent", "A model call or small agent that does one subtask."),
           ("Fan-out / fan-in", "Starting many workers, then collecting their results."),
           ("Clean context", "A fresh window with only what the worker needs."),
           ("Handoff", "Passing a task from one agent to another with its brief."),
           ("Parallelisation", "Running known independent subtasks at once, without a planning model.")],
    code=dict(file="support/orchestrate.py", note="Python · generic client", src="""
import asyncio

async def compare_countries(request: str):
    plan = llm_json(PLAN, request)       # {"tasks": [{"country": "DE", "goal": "..."}, ...]}
    tasks = plan["tasks"][:8]            # we cap the fan-out, not the model

    async def worker(t):
        brief = f"Find delivery charges and return rules for {t['country']}. Reply in 5 lines of JSON."
        return await run_agent_async(brief, tools=[get_policy_page], max_steps=5)

    results = await asyncio.gather(*(worker(t) for t in tasks))
    return llm(COMBINE, {"request": request, "reports": results})   # one short call to write it up
"""),
    tools="tools: Anthropic Agent SDK subagents, OpenAI Agents SDK handoffs, LangGraph supervisors, Temporal or Celery for the fan-out; asyncio for a start.",
    gains=["<b>Clean contexts</b>: each worker sees only its own piece.",
           "<b>Parallel speed</b>: independent subtasks finish together.",
           "<b>Scales to wide tasks</b>: more workers, not a bigger window.",
           "<b>Isolation</b>: one worker's mistake doesn't taint the others."],
    losses=["<b>Many times the tokens</b> of a single agent.",
            "<b>Briefing is hard</b>: a thin brief gives a useless worker.",
            "<b>Harder to trace and debug</b>: many parallel runs.",
            "<b>Fan-out can run away</b> without a cap."],
    baseline="Each line compares <b>one agent doing six countries in turn</b> to <b>an orchestrator with parallel workers</b>.",
    ratings=[(4, 2, "A planner, workers and a combiner."),
             (3, 4, "Each piece gets focused attention."),
             (3, 3, "Plans differ between runs; reports are structured."),
             (3, 4, "Workers get narrow tools and little context."),
             (2, 4, "Parallel workers finish sooner."),
             (4, 1, "Several times the tokens."),
             (3, 3, "Workers can be tested alone; the plan can't."),
             (3, 3, "Many traces, but each is small."),
             (3, 4, "Add a worker type or a tool.")],
    pitfalls=[("Multi-agent for a small job", "Four agents debate a three-line answer.", "try one agent first; split only when context or time demands it."),
              ("Thin briefs", "“Look up Germany” returns a rambling essay.", "state the goal, the limits and the exact output format."),
              ("Unbounded fan-out", "The planner returns 400 subtasks.", "cap the number of workers and the budget per worker in code."),
              ("Passing raw transcripts back", "The orchestrator's context fills with worker logs.", "workers return summaries; logs go to tracing.")],
    use=["The task is wide, with many independent parts.",
         "One context window can't hold all the material.",
         "Speed matters and parts can run in parallel.",
         "The subtasks can't be listed before the work starts."],
    skip=["The subtasks are known up front: plain parallelisation is simpler and cheaper.",
          "The parts depend on each other step by step.",
          "Token cost matters more than breadth."],
    related=["<b>The agent loop</b>", "<b>Context management</b>", "<b>Tracing &amp; observability</b>"],
    quiz=[("What makes an orchestrator different from plain parallel calls?", "The orchestrator decides the subtasks at run time; with plain parallelisation they are fixed in advance."),
          ("Why do workers get a clean context?", "So they aren't confused by other parts, and their windows stay small."),
          ("What should a worker send back?", "A short structured summary, not its whole transcript."),
          ("Who should cap the number of workers?", "Your code, not the model.")],
    quiz_sit=[("Your orchestrator run costs ten times a single agent and answers are only slightly better. What do you do?",
               "Compare on your eval set: if one agent with good context management does nearly as well, switch back. Keep the orchestrator only for the wide questions, and route simple ones away from it.")],
    try_it="Pick a question that needs three independent lookups. Solve it once with one agent and once with three parallel workers and a combiner. Compare tokens, time and correctness.",
    remember="A <span class=\"hl\">lead</span> briefs the team, and reads reports, not raw notes.",
    sources=["Anthropic, “How we built our multi-agent research system” (2025).",
             "Anthropic, “Building effective agents” (2024): orchestrator-workers.",
             "Cognition, “Don't build multi-agents” (2025), for the opposing view.",
             "LangGraph and OpenAI Agents SDK documentation on handoffs and supervisors."],
)

# ------------------------------------------------------------------ 10 Human in the loop
hl_problem = Doodle(760, 260, "Doodle of an angry customer message: 'this is the third time, give me my money back'. The agent has a refund tool and issues a refund of 400 euros on a delivery that has not even been shipped yet, with no one looking.",
                    "Angry message in, €400 refund out, and nobody looked.")
hl_problem.box(20, 50, 240, 90, "“third time! refund me!”", "blue", size=19)
hl_problem.arrow(266, 95, 356, 95)
hl_problem.box(362, 50, 150, 90, "agent", "y", sub="has refund tool", size=22, subsize=14)
hl_problem.arrow(518, 95, 598, 95)
hl_problem.box(604, 50, 140, 90, "refund €400", "pink", sub="order not shipped", size=19, subsize=14)
hl_problem.note(380, 190, "irreversible, unreviewed, wrong", "red")

hl_analogy = Doodle(760, 250, "Doodle of a bank cheque limit. Small cheques are cleared by the clerk. A cheque above the limit goes to the manager's desk with a note saying what it is for, and the manager signs, changes the amount or rejects it.",
                    "Small cheques clear at the counter. Large ones go to the manager's desk with a note.")
hl_analogy.icon("receipt", 40, 40, 1.3, fill="paper")
hl_analogy.note(80, 140, "request", "pen")
hl_analogy.arrow(140, 70, 290, 50, label="under €50", lx=215, ly=40)
hl_analogy.box(296, 26, 140, 50, "clerk clears", "green", size=18)
hl_analogy.arrow(140, 90, 290, 150, label="over €50", lx=215, ly=140)
hl_analogy.icon("crown", 300, 120, 0.9, fill="y")
hl_analogy.note(470, 170, "manager: sign · edit · reject", "pen")

hl_how = Doodle(760, 290, "Human in the loop. The agent proposes an action. A policy in code decides: reads and small actions run automatically; actions over a limit or marked irreversible stop and create an approval task with the evidence, the proposed action and a diff. A person approves, edits or rejects. The run resumes with the decision, and everything is logged.",
                "The agent proposes. Code decides who must approve. A person signs, edits or rejects.")
hl_how.box(8, 90, 162, 80, "agent proposes", "y", sub="refund €400", size=18, subsize=13)
hl_how.arrow(170, 130, 232, 130)
hl_how.box(238, 90, 140, 80, "policy", "blue", sub="in code", size=20, subsize=13)
hl_how.arrow(384, 110, 480, 50, label="small", lx=430, ly=60)
hl_how.box(486, 26, 160, 50, "runs now", "green", size=18)
hl_how.arrow(384, 150, 480, 200, label="risky", lx=428, ly=196)
hl_how.box(486, 176, 250, 76, "approval task", "pink", sub="evidence + proposed action", size=19, subsize=13)
hl_how.arrow(612, 258, 612, 272, dash=True)
hl_how.note(380, 280, "approve · edit · reject → run resumes → logged", "pen")

HITL = dict(
    slug="human-in-the-loop",
    kicker="a.k.a. “ask before you act”",
    tldr="<b>Human in the loop</b> puts a person between the model's proposal and anything risky or irreversible. A <b>policy in code</b> decides which actions run on their own and which stop for approval; the approver sees the evidence and the exact proposed action and can approve, edit or reject; the run then resumes. Autonomy is something you grant in steps, as the logs earn your trust.",
    chips=[("Family", "making it do work"), ("Also called", "approval gates, human review, escalation"), ("Triggers", "amount, irreversibility, low confidence, sensitive customer"), ("Pairs with", "tool use, agent loop, guardrails")],
    problem="""  <p class="lead">The assistant has a refund tool. A furious customer writes <i>“this is the third time, give me my money back”</i>. The agent reads the anger, finds an order, and refunds €400, on an order that <span class="hl-pink">hasn't even shipped</span>. Nobody saw it happen, and the money is gone.</p>
  <ul>
    <li><b>Irreversible actions</b>: money, emails, deleted data can't be taken back.</li>
    <li><b>Models are persuadable</b>: emotion and clever wording push them to say yes.</li>
    <li><b>No accountability</b>: when it goes wrong, no person decided anything.</li>
  </ul>""",
    problem_figs=[hl_problem],
    analogy_side="a cheque limit",
    analogy="""  <p>A bank clerk clears small cheques at the counter. Above a <b>limit</b>, the cheque goes to the manager's desk with a note saying who, how much and why. The manager signs, changes the amount or rejects it. The limit is a number the bank chose, not something the clerk feels like.</p>
  <ul>
    <li>Too low a limit and the manager drowns in cheques.</li>
    <li>A manager who signs everything without reading is no control at all.</li>
  </ul>""",
    analogy_figs=[hl_analogy],
    map=[("The cheque limit", "A policy in code: amounts, kinds of action, confidence"),
         ("The clerk clearing small ones", "Low-risk actions run automatically"),
         ("The note to the manager", "An approval task with the evidence and the exact action"),
         ("Sign, change or reject", "Approve, edit or reject"),
         ("The ledger", "An audit log of who decided what and when")],
    how_side="propose, gate, decide, resume",
    how="""  <p>The agent never runs a risky action directly. It <b>proposes</b> one. A <b>policy in code</b> classifies it: reads and small, reversible actions run; anything over a limit, irreversible, or low in confidence creates an <b>approval task</b> showing the evidence, the exact action and what it will change. A person approves, edits or rejects it, and the run resumes with that decision. Everything is logged, and the share that is auto-approved grows only as the logs show the model is right.</p>""",
    how_figs=[hl_how],
    steps=[("Sort actions by risk", "Read, reversible write, irreversible or costly write."),
           ("Write the policy in code", "For example: refunds over €50, any account closure, any message to a customer under 18."),
           ("Make the proposal reviewable", "Show who, what, how much and the evidence, as a diff."),
           ("Pause and resume", "Store the run's state; resume with the decision."),
           ("Let reviewers edit", "Approve, change the amount, or reject with a reason that goes back to the agent."),
           ("Review the review", "Track approval rate and reasons; loosen limits only where the model is nearly always right.")],
    vocab=[("Approval gate", "A point where a run waits for a person's decision."),
           ("Policy", "Rules in code that decide which actions need approval."),
           ("Escalation", "Handing the whole case to a person."),
           ("Rubber-stamping", "Approving without reading, often from too many requests."),
           ("Audit log", "A record of every proposal, decision, reviewer and time."),
           ("Graduated autonomy", "Raising the share of automatic actions as trust is earned.")],
    code=dict(file="support/approvals.py", note="Python · generic helpers", src="""
def needs_approval(action) -> bool:
    if action.kind == "refund":
        return action.amount > 50 or not action.order.shipped
    if action.kind in {"close_account", "change_email"}:
        return True
    return action.confidence < 0.7                   # unsure: ask

def execute(action, run):
    if not needs_approval(action):
        return do(action)
    task = approvals.create(run_id=run.id, action=action, evidence=run.evidence())
    run.pause(waiting_for=task.id)                   # resumes when a person decides
    # later: decision = approve | edit(amount=30) | reject(reason)
"""),
    tools="tools: Temporal or LangGraph interrupts for pausing and resuming, Slack or ticket systems for approval tasks, your admin UI; agent SDKs with permission callbacks.",
    gains=["<b>Stops the costly mistakes</b>: money and messages are checked first.",
           "<b>Accountability</b>: a named person decided.",
           "<b>Trust can grow</b>: widen automation as the logs prove it.",
           "<b>Training data</b>: edits and rejections show where the model is wrong."],
    losses=["<b>Slower</b>: a person is a queue.",
            "<b>Costs people's time</b> and attention.",
            "<b>Rubber-stamping</b> turns the gate into theatre.",
            "<b>State to keep</b>: runs must pause and resume reliably."],
    baseline="Each line compares <b>an agent with a refund tool and no checks</b> to <b>the same agent with an approval policy</b>.",
    ratings=[(4, 3, "A policy, a queue and a resume path."),
             (3, 4, "Edits fix the answers that matter."),
             (3, 4, "Risky actions follow the same rules."),
             (2, 5, "A person sees every risky action."),
             (4, 2, "Waiting for a person takes minutes or hours."),
             (4, 3, "Reviewer time is money, but errors cost more."),
             (3, 4, "Decisions become test cases."),
             (2, 5, "Every decision is logged with a name."),
             (3, 4, "Loosen or tighten the policy in one place.")],
    pitfalls=[("Approve everything", "Too many requests lead to blind clicking.", "approve only what the policy says, and make the common safe cases automatic."),
              ("No evidence shown", "The approver sees “refund €400?” and nothing else.", "show the order, history, rule and what will change."),
              ("Policy inside the prompt", "“Ask before refunding over €50” is a request, not a control.", "enforce the gate in code, outside the model."),
              ("Lost runs", "A paused run is never resumed and the customer waits.", "store state, set timeouts and alert on old tasks.")],
    use=["Actions are costly, irreversible or legally sensitive.",
         "A model's confidence is low.",
         "You are new to a task and want to see the model's decisions first."],
    skip=["Low-risk, reversible actions at high volume: sample and review afterwards.",
          "Real-time paths where waiting isn't possible: use limits and after-the-fact review.",
          "No one is available to review: don't give the agent the tool yet."],
    related=["<b>Tool use</b>", "<b>The agent loop</b>", "<b>Guardrails</b>", "<b>Prompt injection defence</b>"],
    quiz=[("Where should the “ask before refunding over €50” rule live?", "In code, outside the model; a rule in the prompt is only a request."),
          ("What should an approval task show?", "The evidence, the exact proposed action and what it will change."),
          ("What is rubber-stamping, and how do you avoid it?", "Approving without reading; avoid it by sending only risky cases and making safe ones automatic."),
          ("How does autonomy grow safely?", "Review logs of approvals and rejections, then automate the kinds where the model is nearly always right.")],
    quiz_sit=[("Reviewers approve 98 percent of refund proposals in under three seconds. What does that tell you, and what do you do?",
               "Either the gate is too sensitive or reviewers are rubber-stamping. Sample a hundred approvals to see whether any were wrong. If not, raise the limit and make those cases automatic; keep review for the rest, with more evidence shown.")],
    try_it="Give an agent a fake “refund” tool. Write a policy function with two rules and a pause. Run ten angry messages through it and record how many it stops, and how many of those stops a person would reject.",
    remember="Small <span class=\"hl\">cheques</span> clear at the counter. Big ones wait for a signature.",
    sources=["Anthropic, “Building effective agents” (2024): checkpoints and human feedback.",
             "OWASP, “Top 10 for LLM Applications”: excessive agency.",
             "LangGraph documentation on human-in-the-loop interrupts.",
             "Chip Huyen, <i>AI Engineering</i> (2025), on guardrails and human oversight."],
)

NOTES = [PC, RT, TU, AG, OW, HITL]
