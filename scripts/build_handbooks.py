#!/usr/bin/env python3
"""Builds Series 3, Jef's Handbooks: long-form books with chapters (see docs/HANDOFF-handbooks.md).

Each book lives in content/handbooks/<key>/:
  - book.py defines BOOK (metadata, parts → chapters, appendices, and which chapters are written)
  - <nn>-<slug>.html is a written chapter's body (plain HTML using the classes in public/assets/book.css)
Output: public/handbooks/<key>/index.html (title page + contents), all.html (every written chapter, for the PDF)
and one page per written chapter.

Cross-references inside a chapter are written as href="#chN"; they become links to chapter N's page when it is
written, or to its entry on the contents page when it isn't yet.

Series 7, The Rust Workshop (docs/PLAN-rust.md), uses the same machinery: its books live in content/rust/<key>/ and
are written to public/rust/<key>/ (RUST_BOOKS, build_rust()). A book's optional fields: label ("Book" instead of
"Handbook"), body_class (a theme class on <body>), pdf_name. Rust chapters can also include, on a line of their own:
  {{listing rust/<path>.rs#anchor}}  the lines between `// ANCHOR: anchor` and `// ANCHOR_END: anchor` (no #: whole file);
                                     add @book2-chNN to quote the till's committed snapshot
                                     for that chapter (scripts/rust_snapshot.py)
  {{output ch05-name}}               content/rust/<key>/out/ch05-name.txt, made by scripts/rust_outputs.py

Run by scripts/build_notes.py (which also puts the books on the landing page and in journals.json for the PDFs),
or alone: python3 scripts/build_handbooks.py [--css-href PATH] [--out DIR]
  (the two options build a copy with another stylesheet path, e.g. for a standalone preview)
"""
import argparse
import hashlib
import importlib.util
import re
import sys
from html import escape as esc
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PUBLIC = ROOT / "public"
CONTENT = ROOT / "content" / "handbooks"
AUTHOR = "Jefrey Romel Tagunicar"
RUST_CONTENT = ROOT / "content" / "rust"
RUST_BOOKS = ["ground-up", "desktop", "web", "one-core"]
BOOKS = ["cloud-networking", "cloud-identity", "linux", "kubernetes", "terraform", "cloudflare", "postgres", "observability"]
FONTS = ("https://fonts.googleapis.com/css2?family=Archivo:wght@400;600;700;800&"
         "family=JetBrains+Mono:wght@400;600&family=Literata:ital,opsz,wght@0,7..72,400;0,7..72,600;1,7..72,400&display=swap")


def load_book(key, root=CONTENT):
    spec = importlib.util.spec_from_file_location(f"book_{root.name}_{key.replace('-', '_')}", root / key / "book.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return dict(mod.BOOK, _dir=root / key)


def book_dir(book):
    return book.get("_dir") or CONTENT / book["key"]


def label(book):
    return book.get("label", "Handbook")


def chapters(book):
    for part in book["parts"]:
        for ch in part["chapters"]:
            yield part, ch


def page_name(book, num):
    slug = next(ch[1] for _, ch in chapters(book) if ch[0] == num)
    return f"{num:02d}-{slug}.html"


def default_css_href(depth):
    digest = hashlib.sha256((PUBLIC / "assets" / "book.css").read_bytes()).hexdigest()[:10]
    return "../" * depth + f"assets/book.css?v={digest}"


def head(title, desc, css_href, depth, body_class="handbook"):
    icon = "../" * depth + "assets/favicon.svg"
    return f'''<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<meta name="claude:viewport-fit-sides" content="cover">
<title>{esc(title)}</title>
<meta name="description" content="{esc(desc)}">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link rel="stylesheet" href="{FONTS}">
<link rel="stylesheet" href="{css_href}">
<link rel="icon" href="{icon}" type="image/svg+xml">
</head>
<body class="{body_class}">'''


def runhead(book, right, home):
    draft = ' · <span class="draft">draft for review</span>' if book.get("draft") else ""
    return (f'<header class="runhead"><span><a href="{home}">{esc(book["series"])} · {book["no"]}</a> · '
            f'<a href="index.html">{esc(book["title"])}</a>{draft}</span><span>{right}</span></header>')


def colophon(book):
    return (f'<footer class="colophon"><span>{esc(book["series"])} · {label(book)} {book["no"]} · {esc(book["title"])}</span>'
            f'<span>by {AUTHOR}</span></footer>')


def written(book):
    """Chapter number → file, for every <nn>-<slug>.html in the book's content folder."""
    out = {}
    for f in sorted(book_dir(book).glob("[0-9][0-9]-*.html")):
        out[int(f.name[:2])] = f.name
    return out


def link_chapters(html, book):
    done = written(book)

    def repl(m):
        n = int(m.group(1))
        return f'href="{page_name(book, n)}"' if n in done else f'href="index.html#ch{n}"'
    html = re.sub(r'href="#ch(\d+)"', repl, html)
    apps = {a["letter"]: a for a in appendices(book) if a["available"]}

    def arepl(m):
        a = apps.get(m.group(1))
        return f'href="{a["page"]}"' if a else f'href="index.html#app{m.group(1)}"'
    return re.sub(r'href="#app([A-Z])"', arepl, html)


# ---------------------------------------------------------------- appendices
def appendices(book):
    """Each appendix: written by hand (content/…/appendix-<x>-<slug>.html) or generated from the chapters."""
    out = []
    for letter, slug, title, desc in book["appendices"]:
        page = f"appendix-{letter.lower()}-{slug}.html"
        hand = book_dir(book) / page
        gen = GENERATED.get(slug)
        out.append(dict(letter=letter, slug=slug, title=title, desc=desc, page=page,
                        available=hand.exists() or (gen is not None and bool(written(book))),
                        hand=hand if hand.exists() else None, gen=gen))
    return out


def _strip_tags(html):
    return re.sub(r"<[^>]+>", "", html)


def appendix_opener(letter, title, promise):
    return (f'<header class="opener">\n  <p class="eyebrow">Appendix</p>\n  <p class="chno">{letter}</p>\n'
            f'  <h1>{esc(title)}</h1>\n  <p class="promise">{promise}</p>\n</header>')


def glossary_body(book):
    """Appendix D: every key term from every written chapter, alphabetically, with the chapter it's defined in."""
    seen, rows = set(), []
    for num, f in written(book).items():
        text = (book_dir(book) / f).read_text(encoding="utf-8")
        for dl in re.findall(r'<dl class="terms">(.*?)</dl>', text, flags=re.S):
            for dt, dd in re.findall(r"<dt>(.*?)</dt><dd>(.*?)</dd>", dl, flags=re.S):
                key = _strip_tags(dt).strip().lower()
                if key in seen:
                    continue
                seen.add(key)
                rows.append((_strip_tags(dt).strip(), dt, dd, num))
    rows.sort(key=lambda r: re.sub(r"[^a-z0-9]", "", r[0].lower()))
    groups = {}
    for plain, dt, dd, num in rows:
        first = plain[0].upper()
        groups.setdefault(first if first.isalpha() else "#", []).append((dt, dd, num))
    parts = [appendix_opener("D", "Glossary", f"All {len(rows)} key terms from the book's chapters, in one place. Each entry links to the chapter that explains it properly.")]
    nav = " · ".join(f'<a href="#gloss-{g}">{g}</a>' for g in groups)
    parts.append(f'<p class="glossary-nav">{nav}</p>')
    for g, items in groups.items():
        lis = "".join(f'<dt>{dt}</dt><dd>{dd} <a class="ref" href="#ch{num}">Ch. {num}</a></dd>' for dt, dd, num in items)
        parts.append(f'<h2 class="sec" id="gloss-{g}"><span class="n"></span>{g}</h2>\n<dl class="terms">{lis}</dl>')
    return "\n".join(parts)


def answers_body(book):
    """Appendix E: every 'check your understanding' question with its answer, chapter by chapter."""
    titles = {c[0]: c[2] for _, c in chapters(book)}
    parts = [appendix_opener("E", "Answers to the exercises", "Every “check your understanding” question in the book, with its worked answer. Try each question in its chapter first; come here to check.")]
    for num, f in written(book).items():
        text = (book_dir(book) / f).read_text(encoding="utf-8")
        quiz = re.search(r'<ol class="quiz">(.*?)</ol>', text, flags=re.S)
        if not quiz:
            continue
        items = []
        for li in re.findall(r"<li>(.*?)</li>", quiz.group(1), flags=re.S):
            q = re.search(r"<p>(.*?)</p>", li, flags=re.S).group(1)
            q = re.sub(r'\s*<span class="lvl">.*?</span>', "", q)
            a = re.search(r"<details><summary>.*?</summary>(.*?)</details>", li, flags=re.S)
            items.append(f'<li><p class="q">{q}</p>{a.group(1) if a else ""}</li>')
        parts.append(f'<h2 class="sec" id="ans{num}"><span class="n">{num}</span><a href="#ch{num}">{esc(titles[num])}</a></h2>\n'
                     f'<ol class="answers">{"".join(items)}</ol>')
    return "\n".join(parts)


GENERATED = {"glossary": glossary_body, "answers": answers_body}


def appendix_body(book, a):
    if a["hand"]:
        body = a["hand"].read_text(encoding="utf-8")
        body = re.sub(r"^<!--.*?-->\s*", "", body, flags=re.S)
        body = expand(body, book)
    else:
        body = a["gen"](book)
    return link_chapters(body, book)


def render_appendix(book, a, css_href, home):
    return "\n".join([
        head(f"Appendix {a['letter']}: {a['title']} · {book['title']}", a["desc"], css_href, 2, book.get('body_class', 'handbook')),
        runhead(book, f"Appendix {a['letter']}", home),
        '<main class="page">',
        appendix_body(book, a),
        f'<nav class="next" aria-label="Chapters"><div><span>Contents</span><a href="index.html">{esc(book["title"])}</a></div></nav>',
        '</main>',
        colophon(book),
        '</body>', '</html>', ''])


def listing(spec):
    """{{listing rust/<path>#anchor}} → the code between the ANCHOR markers, with its file path as the title."""
    spec, _, ref = spec.partition("@")  # rust/…/file.rs#anchor@book2-ch03: the file as it was at that git tag
    path, _, anchor = spec.partition("#")
    if ref:  # a committed snapshot of the till: rust/book2/chNN/snapshot/ (scripts/rust_snapshot.py)
        book_no, chapter = ref.split("-")
        if path.startswith(".github/"):  # a workflow as that chapter left it (Book 4, chapter 13 merged them)
            snap = ROOT / "rust" / book_no / chapter / "snapshot" / path
            crate = rel = None
        elif book_no == "book4":  # the whole system, laid out as rust/ is: rust/book4/chNN/snapshot/<path under rust/>
            snap = ROOT / "rust" / book_no / chapter / "snapshot" / Path(path).relative_to("rust")
            crate = rel = None
        else:
            crate, rel = Path(path).relative_to("rust/crates").parts[0], Path(*Path(path).parts[3:])
        if crate is None:
            pass
        elif crate == {"book2": "pos-till", "book3": "back-office"}[book_no]:  # the book's app (rust_snapshot.MAIN)
            snap = ROOT / "rust" / book_no / chapter / "snapshot" / rel
        else:  # the till's other crates, from chapter 9: rust/book2/chNN/crates/<name>/
            snap = ROOT / "rust" / book_no / chapter / "crates" / crate / rel
        if not snap.exists():
            raise SystemExit(f"listing {spec}@{ref}: {snap} is missing; run scripts/rust_snapshot.py {ref}")
        lines = snap.read_text(encoding="utf-8").splitlines()
    else:
        lines = (ROOT / path).read_text(encoding="utf-8").splitlines()
    if anchor:
        try:
            # `// ANCHOR: x` in code; `<!-- ANCHOR: x -->` in HTML or Svelte markup; `# ANCHOR: x` in YAML and TOML;
            # `-- ANCHOR: x` in SQL
            marks = lambda kind: (f"// {kind}: {anchor}", f"<!-- {kind}: {anchor} -->", f"# {kind}: {anchor}",
                                  f"-- {kind}: {anchor}")
            start = next(i for i, l in enumerate(lines) if l.strip() in marks("ANCHOR"))
            end = next(i for i, l in enumerate(lines) if l.strip() in marks("ANCHOR_END"))
        except StopIteration:
            raise SystemExit(f"listing {spec}: anchor not found")
        lines = lines[start + 1:end]
    lines = [l for l in lines if not re.match(r"\s*(//|<!--|#|--) ANCHOR(_END)?: ", l)]
    indent = min((len(l) - len(l.lstrip()) for l in lines if l.strip()), default=0)
    code = "\n".join(l[indent:] for l in lines).strip("\n")
    shown = path.removeprefix("rust/")
    if not path.endswith(".rs"):  # SQL migrations, TOML and so on: shown as they are
        return (f'<p class="code-title"><span>{esc(shown)}</span><span>from the repository</span></p>\n'
                f'<pre><code>{esc(code)}</code></pre>')
    status = "does not compile (on purpose)" if "/broken/" in path else "compiles"
    return (f'<p class="code-title"><span>{esc(shown)}</span><span>{status}</span></p>\n'
            f'<pre><code class="lang-rust">{highlight_rust(code)}</code></pre>')


RUST_TOKENS = re.compile(r'(?P<c>//[^\n]*)|(?P<s>"(?:\\.|[^"\\])*")|(?P<m>#\[[^\]]*\]|\b\w+!)|(?P<k>\b(?:fn|let|mut|pub|struct|impl|enum|use|for|in|if|else|match|return|self|Self|mod|const|static|where|trait|loop|while|move|ref|as|crate|super|type|true|false|Some|None|Ok|Err)\b)')


def highlight_rust(code):
    """Light highlighting with book.css's classes: comments .c, strings .s, macros and attributes .m, keywords .k."""
    out, pos = [], 0
    for m in RUST_TOKENS.finditer(code):
        out.append(esc(code[pos:m.start()]))
        out.append(f'<span class="{m.lastgroup}">{esc(m.group())}</span>')
        pos = m.end()
    out.append(esc(code[pos:]))
    return "".join(out)


def output(book, name, lines=None):
    """{{output ch05-name}} → a saved run (scripts/rust_outputs.py): program output or a compiler error.
    {{output ch05-name lines=8}} shows only the first 8 lines, then a marker that the rest is cut."""
    f = book_dir(book) / "out" / f"{name}.txt"
    if not f.exists():
        raise SystemExit(f"output {name}: {f} is missing; run scripts/rust_outputs.py")
    text = f.read_text(encoding="utf-8").rstrip("\n")
    if lines:
        kept = text.splitlines()
        if len(kept) > lines:
            text = "\n".join(kept[:lines]) + f"\n[… {len(kept) - lines} more lines …]"
    return f'<pre class="output"><code>{esc(text)}</code></pre>'


def expand(body, book):
    body = re.sub(r"^\s*\{\{listing ([^}]+)\}\}\s*$", lambda m: listing(m.group(1).strip()), body, flags=re.M)
    return re.sub(r"^\s*\{\{output ([\w-]+)(?: lines=(\d+))?\}\}\s*$",
                  lambda m: output(book, m.group(1), int(m.group(2)) if m.group(2) else None), body, flags=re.M)


def chapter_body(book, num):
    body = (book_dir(book) / written(book)[num]).read_text(encoding="utf-8")
    body = re.sub(r"^<!--.*?-->\s*", "", body, flags=re.S)
    return link_chapters(expand(body, book), book)


def render_chapter(book, num, css_href, home):
    part, ch = next((p, c) for p, c in chapters(book) if c[0] == num)
    return "\n".join([
        head(f"{ch[2]} · {book['title']}", ch[3], css_href, 2, book.get('body_class', 'handbook')),
        runhead(book, f"Part {part['no']} · Chapter {num}", home),
        '<main class="page">',
        chapter_body(book, num),
        '</main>',
        colophon(book),
        '</body>', '</html>', ''])


def render_all(book, css_href, home):
    """Every written chapter on one page (for the whole-book PDF). Each chapter is an article.sheet."""
    arts = []
    for num in written(book):
        body = chapter_body(book, num)
        body = re.sub(r'href="(\d\d-[a-z0-9-]+)\.html"', r'href="#chapter-\1"', body)
        body = re.sub(r'href="(appendix-[a-z]-[a-z0-9-]+)\.html"', r'href="#\1"', body)
        body = re.sub(r'<nav class="next".*?</nav>', "", body, flags=re.S)
        arts.append(f'<article class="sheet chapter" id="chapter-{page_name(book, num)[:-5]}">\n{body}\n</article>')
    for a in appendices(book):
        if a["available"]:
            body = appendix_body(book, a)
            body = re.sub(r'href="(\d\d-[a-z0-9-]+)\.html"', r'href="#chapter-\1"', body)
            body = re.sub(r'href="(appendix-[a-z]-[a-z0-9-]+)\.html"', r'href="#\1"', body)
            arts.append(f'<article class="sheet chapter" id="{a["page"][:-5]}">\n{body}\n</article>')
    return "\n".join([
        head(f"{book['title']} · the whole book", book["promise"], css_href, 2, book.get('body_class', 'handbook')),
        runhead(book, "the whole book", home),
        '<main class="page">',
        f'<header class="opener"><p class="eyebrow">{esc(book["series"])} · {label(book)} {book["no"]}</p>'
        f'<h1>{esc(book["title"])}</h1><p class="promise">{esc(book["subtitle"])}</p></header>',
        "\n".join(arts),
        '</main>',
        colophon(book),
        '</body>', '</html>', ''])


def start_html(book, done, complete, pdf):
    """The 'where to start' line of a contents page; an unstarted book (no chapter written yet) says so instead."""
    if not done:
        nxt = f' The first to be written is <a href="#ch{book["next"]}">Chapter {book["next"]}</a>.' if book.get("next") else ""
        return (f'<p>This book is being written. No chapters are finished yet; the contents below show every planned '
                f'chapter and the topics it will cover.{nxt}</p>')
    return (f'<p>Start at <a href="{page_name(book, min(done))}">Chapter {min(done)}</a>, or <a href="all.html">read '
            f'{"the whole book" if complete else "every written chapter"} on one page</a> (also as a <a href="{pdf}">PDF</a>).'
            f'{"" if complete else " Chapters marked “coming” are planned; the topics they will cover are listed."}</p>')


def render_index(book, css_href, home):
    done = written(book)
    n_ch = sum(1 for _ in chapters(book))
    parts_html = []
    for part in book["parts"]:
        items = []
        for num, slug, title, summary, covers in part["chapters"]:
            if num in done:
                t, cls = f'<a href="{page_name(book, num)}">{esc(title)}</a>', ""
            elif num == book.get("next"):
                t, cls = f'{esc(title)}<span class="badge badge--soon">next up</span>', ' class="planned"'
            else:
                t, cls = f'{esc(title)}<span class="badge badge--soon">coming</span>', ' class="planned"'
            items.append(f'''      <li id="ch{num}"{cls}><span class="cn">{num}</span><div>
        <h3>{t}</h3>
        <p>{esc(summary)}</p>
        <p class="covers">{esc(covers)}</p>
      </div></li>''')
        parts_html.append(f'''  <section class="toc-part" aria-labelledby="part-{part['no']}">
    <header><span class="pn">Part {part['no']}</span><h2 id="part-{part['no']}">{esc(part['title'])}</h2><p>{esc(part['blurb'])}</p></header>
    <ol class="toc-ch">
{chr(10).join(items)}
    </ol>
  </section>''')
    apps = "\n".join(
        (f'      <li id="app{a["letter"]}"><span class="cn">{a["letter"]}</span><div><h3><a href="{a["page"]}">{esc(a["title"])}</a></h3><p>{esc(a["desc"])}</p></div></li>'
         if a["available"] else
         f'      <li id="app{a["letter"]}" class="planned"><span class="cn">{a["letter"]}</span><div><h3>{esc(a["title"])}<span class="badge badge--soon">coming</span></h3><p>{esc(a["desc"])}</p></div></li>')
        for a in appendices(book))
    n_apps = sum(1 for a in appendices(book) if a["available"])
    complete = len(done) == n_ch and n_apps == len(book["appendices"])
    pdf = f'pdf/{pdf_name(book)}'
    return "\n".join([
        head(f"{book['title']} · {book['series']}", book["promise"], css_href, 2, book.get('body_class', 'handbook')),
        runhead(book, f"{n_ch} chapters · {n_apps} appendices" if complete else f"{len(done)} of {n_ch} chapters written", home),
        '<main class="page">',
        f'''<header class="opener">
  <p class="eyebrow">{esc(book['series'])} · {label(book)} {book['no']}</p>
  <h1>{esc(book['title'])}</h1>
  <p class="promise">{esc(book['subtitle'])}</p>
</header>
<section class="chapter-card" aria-label="About this book">
  <div><h2>Who it's for</h2><p>{esc(book['audience'])}</p></div>
  <div><h2>How it's built</h2><p>{esc(book['promise'])}</p></div>
  <div><h2>The running example</h2><p>{book['example']}</p></div>
</section>
{start_html(book, done, complete, pdf)}
<h2 class="sec" id="contents"><span class="n">§</span>Contents</h2>''',
        "\n".join(parts_html),
        f'''  <section class="toc-part" aria-labelledby="appendices">
    <header><span class="pn">Back</span><h2 id="appendices">Appendices</h2><p>Reference material to keep open while you work.</p></header>
    <ol class="toc-ch">
{apps}
    </ol>
  </section>''',
        '</main>',
        colophon(book),
        '</body>', '</html>', ''])


def pdf_name(book):
    return book.get("pdf_name") or f'{book["key"]}-handbook.pdf'


def build(out_root=None, css_href=None, home="../../index.html"):
    """Render every handbook; return (books, journals.json entries) for scripts/build_notes.py."""
    return build_books(BOOKS, CONTENT, "handbooks", out_root, css_href, home)


def build_rust(out_root=None, css_href=None, home="../../index.html#rust"):
    """Render Series 7, The Rust Workshop, into public/rust/<key>/."""
    return build_books(RUST_BOOKS, RUST_CONTENT, "rust", out_root, css_href, home)


def build_books(keys, root, url_base, out_root=None, css_href=None, home="../../index.html"):
    books, listing = [], []
    for key in keys:
        book = load_book(key, root)
        done = written(book)
        out = Path(out_root) / key if out_root else PUBLIC / url_base / key
        out.mkdir(parents=True, exist_ok=True)
        css = css_href or default_css_href(2)
        (out / "index.html").write_text(render_index(book, css, home), encoding="utf-8")
        if done:  # an unstarted book has only its contents page: no whole-book page, PDF or journals entry yet
            (out / "all.html").write_text(render_all(book, css, home), encoding="utf-8")
        for num in done:
            (out / page_name(book, num)).write_text(render_chapter(book, num, css, home), encoding="utf-8")
        apps = [a for a in appendices(book) if a["available"]]
        for a in apps:
            (out / a["page"]).write_text(render_appendix(book, a, css, home), encoding="utf-8")
        img = book_dir(book) / "img"  # screenshots (Book 2): copied as they are
        if img.is_dir():
            for f in sorted([*img.glob("*.png"), *img.glob("*.svg")]):
                (out / "img").mkdir(exist_ok=True)
                (out / "img" / f.name).write_bytes(f.read_bytes())
        lab = book_dir(book) / "lab"  # lab files readers download (Handbook 4's appendix C prints the same files)
        if lab.is_dir():
            for f in sorted(lab.rglob("*")):
                if f.is_file() and "__pycache__" not in f.parts:
                    target = out / "lab" / f.relative_to(lab)
                    target.parent.mkdir(parents=True, exist_ok=True)
                    target.write_bytes(f.read_bytes())
        print(f"[{url_base}/{key}] index + {len(done)} chapter(s) + {len(apps)} appendices")
        books.append(dict(book, written=done, n_chapters=sum(1 for _ in chapters(book))))
        if not done:
            continue
        base = f"{url_base}/{key}"
        listing.append(dict(key=base, title=book["title"], all=f"{base}/all.html", pdf=f"{base}/pdf/{pdf_name(book)}",
                            notes=[dict(num=n, slug=page_name(book, n)[3:-5], title=next(c[2] for _, c in chapters(book) if c[0] == n),
                                        page=f"{base}/{page_name(book, n)}", pdf=f"{base}/pdf/{page_name(book, n)[:-5]}.pdf")
                                   for n in done]
                                  + [dict(num=100 + i, slug=a["page"][:-5], title=f"Appendix {a['letter']}: {a['title']}",
                                          page=f"{base}/{a['page']}", pdf=f"{base}/pdf/{a['page'][:-5]}.pdf")
                                     for i, a in enumerate(apps)]))
    return books, listing


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--css-href", help="stylesheet href to use instead of ../../assets/book.css?v=…")
    ap.add_argument("--home", default="../../index.html", help="link for the series name in the running header")
    ap.add_argument("--out", help="output root instead of public/handbooks/")
    args = ap.parse_args()
    build(args.out, args.css_href, args.home)
    build_rust(args.out, args.css_href)


if __name__ == "__main__":
    sys.exit(main())
