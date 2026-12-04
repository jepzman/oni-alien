#!/usr/bin/env python3
"""AWS Cert Prep (Series 6): four Field Manuals inside one shared shell.

    python3 scripts/build_aws.py        # writes public/aws/ (also run by build_notes.py)

Input   content/aws/<key>/   imported once from the artifacts by scripts/import_aws.py (study content kept verbatim)
Output  public/aws/index.html            the hub: four manuals, progress read from this browser
        public/aws/<key>/index.html      one manual: app bar, contents sidebar, hero, dashboard, topic cards, practice
        public/aws/<key>/{content.css,study.js,pool.js,practice.js}   the manual's own pieces
Shared  public/assets/aws.css, aws.js    the shell and UI layer (accordion topics, dashboard, theme, runner polish)
"""
import html
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CONTENT = ROOT / "content" / "aws"
PUBLIC = ROOT / "public"
OUT = PUBLIC / "aws"
ORDER = ["saa", "dva", "scs", "dop"]
BLURB = {
    "saa": "Design secure, resilient, fast and cheap architectures. The broadest map of AWS, and the usual first cert.",
    "dva": "Build, secure, deploy and debug applications on AWS: Lambda, data stores, APIs, auth and CI/CD.",
    "scs": "Detection, incident response, identity, data protection and governance, at specialty depth.",
    "dop": "Pipelines, deployments, infrastructure as code, observability and incident automation at professional depth.",
}
FONTS = "https://fonts.googleapis.com/css2?{}&display=swap"
esc = html.escape


def load(key):
    d = CONTENT / key
    m = json.loads((d / "meta.json").read_text(encoding="utf-8"))
    m["dir"] = d
    m["questions"] = len(re.findall(r'\{id:"', (d / "pool.js").read_text(encoding="utf-8")))
    em = re.search(r"light-dark\((#[0-9a-fA-F]+),(#[0-9a-fA-F]+)\)", m["palette"]["em"])
    m["accent"] = (em.group(1), em.group(2))
    return m


def asset(rel, up=2):
    """Relative asset URL with a cache-busting hash, like build_notes.asset() (not imported: build_notes imports this file)."""
    import hashlib
    p = PUBLIC / "assets" / rel
    v = f"?v={hashlib.sha1(p.read_bytes()).hexdigest()[:8]}" if p.exists() else ""
    return "../" * up + f"assets/{rel}{v}"


# ------------------------------------------------------------------ sidebar
def nav_groups(m):
    """Group the manual's own tab labels: orientation / numbered study phases / review. 'next' is dropped."""
    items = [(i, l) for i, l in m["nav"] if i not in ("start", "next")]
    first = next((k for k, (_, l) in enumerate(items) if re.match(r"\d+ ·", l)), len(items))
    last = max((k for k, (_, l) in enumerate(items) if re.match(r"\d+ ·", l)), default=-1)
    return [("Start here", [("start", "Overview")] + items[:first]),
            ("Study phases", items[first:last + 1]),
            ("Review and practice", items[last + 1:])]


def sidebar(m):
    out = ['<nav class="sidebar" id="toc" aria-label="Contents">',
           '  <div class="sb-head"><b>Contents</b><button type="button" class="ib sb-close" id="tocClose" aria-label="Close contents">✕</button></div>']
    for title, items in nav_groups(m):
        if not items:
            continue
        out.append(f'  <p class="sb-group">{title}</p>')
        for sid, label in items:
            num, _, rest = label.partition(" · ")
            lab = f'<span class="tn">{esc(num)}</span><span class="tl">{esc(rest)}</span>' if rest else f'<span class="tl">{esc(label)}</span>'
            out.append(f'  <a class="ti" href="#{sid}" data-sec="{sid}">{lab}<span class="tc" hidden></span><i class="tb" hidden><b></b></i></a>')
    out.append(f'  <p class="sb-group">Other manuals</p>')
    for k in ORDER:
        if k != m["key"]:
            out.append(f'  <a class="ti ti-ext" href="../{k}/index.html"><span class="tl">{CODES[k]}</span></a>')
    out.append('  <a class="ti ti-ext" href="../index.html"><span class="tl">All AWS cert prep</span></a>')
    out.append("</nav>")
    return "\n".join(out)


CODES = {}

RUNNER = """<div class="runner" id="runner" tabindex="-1" role="dialog" aria-modal="true" aria-label="Practice session">
 <div class="rbar">
  <div class="rwrap">
   <span class="rmode" id="rMode">Quick quiz</span>
   <span class="rpos" id="rPos"></span>
   <span class="rtime" id="rTime"></span>
   <button type="button" class="ib" id="rGrid" aria-label="Question list">List</button>
   <button type="button" class="ib" id="rClose" aria-label="Close">Close</button>
  </div>
  <div class="rprog" aria-hidden="true"><i id="rProg"></i></div>
 </div>
 <div class="rbody"><div class="rwrap" id="rBody"></div></div>
 <div class="rfoot"><div class="rwrap" id="rFoot"></div></div>
</div>"""

DASH = """<section class="dash" id="dash" aria-label="Your progress">
 <div class="wrap">
  <div class="dash-grid">
   <div class="dtile dtile-ring">
    <div class="ring" id="dRing" style="--p:0" role="img" aria-label="Topics studied"><b id="dRingTxt">0%</b></div>
    <div><p class="dl">Topics studied</p><p class="dv"><b id="dStudied">0</b> <span id="dTotal">of 0</span></p><p class="dn" id="dQuizNote"></p></div>
   </div>
   <div class="dtile"><p class="dl">Practice accuracy</p><p class="dv"><b id="dAcc">–</b></p><p class="dn" id="dAccNote">Answer a few questions to start</p></div>
   <div class="dtile"><p class="dl">Question bank seen</p><p class="dv"><b id="dSeen">0</b> <span id="dBank">of 0</span></p><div class="bar"><i id="dSeenBar" style="width:0"></i></div></div>
   <div class="dtile"><p class="dl">Latest mock exam</p><p class="dv"><b id="dMock">–</b></p><p class="dn" id="dMockNote">No mock exams yet</p></div>
  </div>
  <div class="dash-cta">
   <button type="button" class="btn" id="dContinue" hidden>Continue</button>
   <button type="button" class="btn ghost" id="dNext" hidden>Next topic</button>
   <a class="btn ghost" href="#practice">Practice</a>
  </div>
  <div class="dash-dom" id="dDom" hidden><p class="dl">Accuracy by exam domain</p><div class="dom" id="dDomRows"></div></div>
 </div>
</section>"""


def recall_html(x):
    """The “Remember it” block for one topic card, from content/aws/<key>/extras.py (rule, picture, nums, scen)."""
    nums = "".join(f"<li><b>{label}</b><span>{val}</span></li>" for label, val in x["nums"])
    sc = x["scen"]
    return (f'<div class="recall"><h4>Remember it</h4>'
            f'<p class="rule"><b>Rule</b> {x["rule"]}</p>'
            f'<p class="pic"><b>Picture</b> {x["picture"]}</p>'
            f'<h4>Numbers to know</h4><ul class="nums">{nums}</ul>'
            f'<h4>Worked scenario</h4>'
            f'<details class="scen"><summary>{sc["q"]}</summary>'
            f'<p><b>Answer</b> {sc["a"]}</p><p><b>Why not the others</b> {sc["why"]}</p></details></div>\n    ')


def add_recall(d, secs):
    """Insert each card's Remember-it block before its “Check yourself” quizzes (cards without extras are left alone)."""
    f = d / "extras.py"
    if not f.exists():
        return secs
    import importlib.util
    spec = importlib.util.spec_from_file_location(f"aws_extras_{d.name}", f)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    parts = re.split(r'(?=<article class="topic)', secs)
    out = [parts[0]]
    for part in parts[1:]:
        m = re.match(r'<article class="topic"\s+id="([^"]+)"', part)
        x = mod.EXTRAS.get(m.group(1)) if m else None
        if x and "<h4>Check yourself</h4>" in part:
            part = part.replace("<h4>Check yourself</h4>", recall_html(x) + "<h4>Check yourself</h4>", 1)
        out.append(part)
    return "".join(out)


def page(m):
    k = m["key"]
    d = m["dir"]
    fams = "&".join(f"family={f}" for f in m["fonts"])
    hero = (d / "hero.html").read_text(encoding="utf-8")
    secs = add_recall(d, (d / "sections.html").read_text(encoding="utf-8"))
    practice = (d / "practice.html").read_text(encoding="utf-8")
    kind = {"saa": "Associate", "dva": "Associate", "scs": "Specialty", "dop": "Professional"}[k]
    return f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<title>{esc(m['code'])} Field Manual · AWS Cert Prep · Jef’s Notes</title>
<meta name="description" content="{esc(m['lead'])}">
<meta name="theme-color" content="{m['accent'][0]}">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="{FONTS.format(fams)}" rel="stylesheet">
<script>try{{var t=localStorage.getItem('aws-theme');if(t)document.documentElement.dataset.theme=t}}catch(e){{}}document.documentElement.classList.add('js')</script>
<link rel="stylesheet" href="content.css">
<link rel="stylesheet" href="{asset('aws.css')}">
<script>new MutationObserver(()=>{{for(const c of document.querySelectorAll('.stack td:not([data-l])')){{let i=0,p=c;while(p=p.previousElementSibling)i+=p.colSpan;c.dataset.l=c.closest('table').rows[0].cells[i]?.textContent||''}}}}).observe(document,{{childList:true,subtree:true}})</script>
</head>
<body class="aws" data-cert="{k}" data-code="{esc(m['code'])}" data-bank="{m['bank_key']}" data-study="{esc(m['study_key'])}" data-kind="{m['study_kind']}">
<a class="skip" href="#main">Skip to content</a>
<header class="appbar">
 <button type="button" class="ib ab-menu" id="menuBtn" aria-label="Open contents" aria-controls="toc" aria-expanded="false">☰</button>
 <a class="ab-home" href="../index.html" title="All AWS cert prep"><span class="ab-aws">AWS</span></a>
 <div class="brand"><b>{esc(m['code'])}</b><span class="brand-t">Field Manual</span></div>
 <div class="prog" id="prog" aria-live="polite">0 of 0 studied</div>
 <label class="search"><span class="hide">Search topics</span><input id="q" type="search" placeholder="Search topics, e.g. KMS, SCP, WAF" autocomplete="off"><kbd aria-hidden="true">/</kbd></label>
 <button type="button" class="ib" id="themeBtn" aria-label="Colour theme: auto" title="Colour theme">Auto</button>
 <a class="btn ab-cta" href="#practice">Practice</a>
 <div class="readbar" aria-hidden="true"><i id="readBar"></i></div>
</header>
<div class="scrim" id="scrim" hidden></div>
<div class="shell">
{sidebar(m)}
<main id="main">
<section class="hero" id="start">
{hero}
</section>
{DASH}
<div class="nohit" id="nohit">No topic matches that search. Try a service name or an exam keyword.</div>
{secs}
<section class="part" id="practice">{practice}</section>
<footer class="foot"><div class="wrap">{esc(m['footer'])} Part of <a href="../index.html">AWS Cert Prep</a>, independent study notes on <a href="../../index.html">Jef’s Notes</a>.</div></footer>
</main>
</div>
<nav class="dock" aria-label="Quick actions">
 <button type="button" id="dockToc">☰<span>Contents</span></button>
 <button type="button" id="dockGo">▶<span>Continue</span></button>
 <a href="#practice" id="dockPractice">✎<span>Practice</span></a>
 <button type="button" id="dockTop">↑<span>Top</span></button>
</nav>
{RUNNER}
<script>window.AWS={json.dumps(dict(key=k, code=m['code'], level=kind, domains={str(x['n']): x['name'] for x in m['domains']}), ensure_ascii=False)}</script>
<script src="study.js"></script>
<script src="pool.js"></script>
<script src="practice.js"></script>
<script src="{asset('aws.js')}"></script>
</body>
</html>
"""


# ------------------------------------------------------------------ hub
def hub(ms):
    cards = []
    for m in ms:
        k = m["key"]
        a_l, a_d = m["accent"]
        doms = "".join(f'<li><span>{esc(x["name"])}</span><b>{x["pct"]}%</b><i style="width:{x["pct"] * 3.2:.0f}%"></i></li>' for x in m["domains"])
        facts = "".join(f"<div><b>{esc(b)}</b><small>{esc(s)}</small></div>" for b, s in m["facts"])
        cards.append(f"""  <article class="mcard" data-cert="{k}" data-topics="{m['topics']}" data-bank="{m['bank_key']}" data-study="{esc(m['study_key'])}" data-kind="{m['study_kind']}" data-qs="{m['questions']}" style="--acc:light-dark({a_l},{a_d})">
   <div class="mc-top"><span class="lvl">{m['level']}</span><span class="code">{esc(m['code'])}</span></div>
   <h2><a href="{k}/index.html">{esc(m['name'])}</a></h2>
   <p class="mc-blurb">{esc(BLURB[k])}</p>
   <ul class="mc-dom" aria-label="Exam domain weights">{doms}</ul>
   <div class="mc-facts">{facts}</div>
   <div class="mc-stats">
    <div><b class="s-studied">0</b><small>of {m['topics']} topics studied</small></div>
    <div><b class="s-seen">0</b><small>of {m['questions']} questions seen</small></div>
    <div><b class="s-mock">–</b><small>latest mock</small></div>
   </div>
   <div class="mc-bar"><i></i></div>
   <p class="mc-actions"><a class="btn" href="{k}/index.html" data-open>Open the manual</a><a class="btn ghost" href="{k}/index.html#practice">Practice</a></p>
  </article>""")
    return f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<title>AWS Cert Prep · Jef’s Notes</title>
<meta name="description" content="Four AWS certification field manuals with topic cards, drills, a question bank and timed mock exams. Progress stays in your browser.">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family=Schibsted+Grotesk:wght@400;600;800&display=swap" rel="stylesheet">
<script>try{{var t=localStorage.getItem('aws-theme');if(t)document.documentElement.dataset.theme=t}}catch(e){{}}document.documentElement.classList.add('js')</script>
<link rel="stylesheet" href="{asset('aws.css', 1)}">
</head>
<body class="aws hub">
<a class="skip" href="#main">Skip to content</a>
<header class="appbar">
 <a class="ab-home" href="../index.html#aws" title="Back to the shelf">←<span class="ab-back"> Jef’s Notes</span></a>
 <div class="brand"><b>AWS</b><span class="brand-t">Cert Prep</span></div>
 <span class="ab-fill"></span>
 <button type="button" class="ib" id="themeBtn" aria-label="Colour theme: auto" title="Colour theme">Auto</button>
</header>
<main id="main" class="hub-main">
 <section class="hub-hero"><div class="wrap">
  <p class="kicker">Series 6 · AWS Cert Prep</p>
  <h1>Four manuals, one study desk.</h1>
  <p class="lead">Every AWS service on a card: what it does, when to reach for it and the trap the exam sets. Each manual has topic quizzes, a question bank of about {sum(m['questions'] for m in ms)} original questions and timed mock exams. Progress stays in this browser.</p>
  <p class="hub-last" id="hubLast" hidden></p>
 </div></section>
 <section class="hub-cards"><div class="wrap">
{chr(10).join(cards)}
 </div></section>
 <section class="hub-how"><div class="wrap">
  <h2>How to use them</h2>
  <ol class="steps">
   <li><b>Read a few cards a day.</b> Open a topic, read the label, tick “studied”. Each card ends with a quick question.</li>
   <li><b>Quiz daily.</b> Ten minutes of quick quizzes; switch the focus to “Missed before” twice a week.</li>
   <li><b>Mock exams late.</b> From about week eight, take a timed mock every few days and review every wrong and “sure but wrong” answer.</li>
   <li><b>Book when two mocks in a row reach 80%.</b> The questions are original practice items, written in the exam’s style; AWS reports a scaled score, not a percentage.</li>
  </ol>
  <p class="fine">Independent study notes, not affiliated with AWS. Facts were checked against the linked AWS pages on Nov 20, 2026; AWS changes often, so the linked docs win.</p>
 </div></section>
</main>
<script src="{asset('aws.js', 1)}"></script>
</body>
</html>
"""


# ------------------------------------------------------------------ landing-page integration
def landing_items(ms):
    out = []
    for m in ms:
        k = m["key"]
        out.append(f'''    <li class="book book--handbook book--aws book--aws-{k}">
      <a class="book-cover" href="aws/{k}/index.html" aria-label="Open the {esc(m['code'])} field manual">
        <span class="book-band" aria-hidden="true"></span>
        <span class="book-label"><small>aws · {m['level'].lower()}</small><b>{esc(m['code'])} {esc(m['name'])}</b><i>{m['topics']} topics · {m['questions']} questions</i></span>
      </a>
      <div class="book-meta">
        <p>{esc(BLURB[k])}</p>
        <p class="book-actions"><a class="btn" href="aws/{k}/index.html">Open manual</a><a class="btn btn--ghost" href="aws/{k}/index.html#practice">Practice</a></p>
      </div>
    </li>''')
    return "\n".join(out)


def build():
    ms = [load(k) for k in ORDER]
    CODES.update({m["key"]: m["code"] for m in ms})
    OUT.mkdir(parents=True, exist_ok=True)
    for m in ms:
        k = m["key"]
        out = OUT / k
        out.mkdir(exist_ok=True)
        for f in ("content.css", "study.js", "pool.js", "practice.js"):
            (out / f).write_text((m["dir"] / f).read_text(encoding="utf-8"), encoding="utf-8")
        (out / "index.html").write_text(page(m), encoding="utf-8")
        print(f"[aws] wrote {k} ({m['topics']} topics, {m['questions']} questions)")
    (OUT / "index.html").write_text(hub(ms), encoding="utf-8")
    return dict(items=landing_items(ms), manuals=len(ms), topics=sum(m["topics"] for m in ms), questions=sum(m["questions"] for m in ms),
                classes=[f"book--aws-{m['key']}" for m in ms], accents={m["key"]: m["accent"] for m in ms})


if __name__ == "__main__":
    build()
