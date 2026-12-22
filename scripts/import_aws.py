#!/usr/bin/env python3
"""One-time import of the four AWS Field Manual artifacts into content/aws/<key>/.

    python3 scripts/import_aws.py <dir-with-one-folder-per-artifact>

Each artifact is an index.html (hero, ~60 topic cards, practice panel, two inline scripts) plus pool.js (the question
bank). This splits it into pieces the build (scripts/build_aws.py) reassembles inside the shared AWS shell, so the
study content stays verbatim and only the page around it is new:

    meta.json       title, nav labels, hero text, exam facts, domain weights, storage keys
    content.css     the manual's own stylesheet (content classes: .topic, .fig, .quiz, .drill, svg colours ...)
    hero.html       the hero's inner markup
    sections.html   every <section class="part"> except the hero, the practice panel and "what's next"
    practice.html   the practice panel (setup cards; the runner overlay lives in the shared template)
    study.js        topic checkboxes, topic quizzes and drills, search
    practice.js     the question-bank engine (quick quiz, mock exam)
    pool.js         the question bank (copied unchanged)
"""
import json
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CERTS = {  # key: (artifact slug, exam code, level, name)
    "saa": ("2f1f03ba-6e7a-4c15-a0bd-6cbf1b60068f", "SAA-C03", "Associate", "Solutions Architect"),
    "dva": ("ca4b4837-13d5-4cb3-9750-96510614144e", "DVA-C03", "Associate", "Developer"),
    "scs": ("40b61385-cb4a-4a03-89eb-7d02c72f1f5a", "SCS-C03", "Specialty", "Security"),
    "dop": ("3738aba7-ed55-4911-9b3e-10e3ab23f9c6", "DOP-C02", "Professional", "DevOps Engineer"),
}


def between(text, a, b, start=0):
    i = text.index(a, start) + len(a)
    return text[i:text.index(b, i)]


def strip_tags(s):
    return re.sub(r"\s+", " ", re.sub(r"<[^>]+>", "", s)).strip()


def sections(main):
    """Split <main> into (id, html) for each top-level <section>."""
    out, pos = [], 0
    while True:
        m = re.compile(r'<section class="(hero|part)" id="([\w-]+)"[^>]*>').search(main, pos)
        if not m:
            return out
        end = main.index("</section>", m.end()) + len("</section>")
        out.append((m.group(2), m.group(0), main[m.end():end - len("</section>")]))
        pos = end


def one(key, src):
    slug, code, level, name = CERTS[key]
    d = src / slug
    html = (d / "index.html").read_text(encoding="utf-8")
    dest = ROOT / "content" / "aws" / key
    dest.mkdir(parents=True, exist_ok=True)

    css = between(html, "<style>", "</style>")
    (dest / "content.css").write_text(css.strip() + "\n", encoding="utf-8")
    shutil.copy(d / "pool.js", dest / "pool.js")

    scripts = re.findall(r"<script>(.*?)</script>", html[html.index("</main>"):], re.S)
    assert len(scripts) == 2, (key, len(scripts))
    (dest / "study.js").write_text(scripts[0].strip() + "\n", encoding="utf-8")
    (dest / "practice.js").write_text(scripts[1].strip() + "\n", encoding="utf-8")

    main = between(html, "<main>", "</main>")
    secs = sections(main)
    keep, hero, practice = [], "", ""
    for sid, opener, inner in secs:
        if sid == "start":
            hero = between(inner, '<div class="wrap">', "</section>") if False else inner
        elif sid == "practice":
            practice = inner
        elif sid == "next":
            pass
        else:
            keep.append(f'<section class="part" id="{sid}">{inner}</section>')
    (dest / "hero.html").write_text(hero.strip() + "\n", encoding="utf-8")
    (dest / "practice.html").write_text(practice.strip() + "\n", encoding="utf-8")
    (dest / "sections.html").write_text("\n\n".join(keep) + "\n", encoding="utf-8")

    nav = [(a, strip_tags(b)) for a, b in re.findall(r'<a href="#([\w-]+)"[^>]*>(.*?)</a>', between(html, '<nav class="tabs"', "</nav>"))]
    h1 = strip_tags(between(hero, "<h1>", "</h1>"))
    lead = strip_tags(between(hero, '<p class="lead">', "</p>"))
    dose_title = strip_tags(between(hero, '<div class="hd"><span>', "</span>"))
    domains = []
    for row in re.findall(r'<div class="row"><span>(.*?)<b>(\d+)%</b></span><div class="bar"><i style="width:([\d.]+)%', hero):
        label = strip_tags(row[0])
        num, _, text = label.partition(" · ")
        domains.append(dict(n=int(num), name=text, pct=int(row[1])))
    facts = [(strip_tags(b), strip_tags(s)) for b, s in re.findall(r"<div><b>(.*?)</b><small>(.*?)</small></div>", hero)]
    fonts = re.findall(r'family=([^"&]+(?::wght@[\d;]+)?)', html)
    foot = strip_tags(between(html, '<footer class="foot"><div class="wrap">', "</div></footer>"))
    m = re.search(r"const KEY='([\w-]+)'", scripts[0])
    # saa, scs, dop keep {done:{id:1}} under one key; dva keeps 'dva03:done' as {id:bool}
    study_key, study_kind = (m.group(1), "blob") if m else (re.search(r"const K='([\w:-]+)'", scripts[0]).group(1), "prefix")
    bank_key = re.search(r"const BK='([\w-]+)'", scripts[1]).group(1)
    pal = {k: v for k, v in re.findall(r"--(em|pk|soft|bg):(light-dark\([^)]*\))", css)}
    kicker = strip_tags(between(hero, '<p class="kicker">', "</p>"))
    topics = len(re.findall(r'class="topic"', "".join(keep)))
    meta = dict(key=key, code=code, level=level, name=name, title=strip_tags(between(html, "<title>", "</title>")), h1=h1, lead=lead,
                kicker=kicker, dose_title=dose_title, domains=domains, facts=facts, nav=nav, fonts=fonts, footer=foot,
                study_key=study_key, study_kind=study_kind, bank_key=bank_key, palette=pal, topics=topics)
    (dest / "meta.json").write_text(json.dumps(meta, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"{key}: {len(keep)} sections, {topics} topics, nav {len(nav)}, domains {len(domains)}, facts {len(facts)}, keys {study_key} {bank_key}")


if __name__ == "__main__":
    src = Path(sys.argv[1])
    for k in CERTS:
        one(k, src)
