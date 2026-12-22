"""Handbook 4: fill each template's {{FILE:name}} markers with the lab files, exactly as they are on disk.

Every content/handbooks/kubernetes/<page>.tmpl becomes <page>.html (Appendix C, and chapters that print lab files).

    python3 scripts/gen_lab_appendix.py      # then python3 scripts/build_notes.py

Edit a lab file in content/handbooks/kubernetes/lab/, or a .tmpl, never the generated .html.
"""
import html
import re
from pathlib import Path

BOOK = Path(__file__).resolve().parent.parent / "content" / "handbooks" / "kubernetes"


def esc(text):
    return html.escape(text, quote=False)


def line(code):
    """Escape one line and mark its comment: a whole-line '#', or a trailing one after two or more spaces."""
    if code.lstrip().startswith("#"):
        return f'<span class="c">{esc(code)}</span>'
    m = re.search(r"\s{2,}(?=#\s)", code)
    if m:
        return esc(code[:m.end()]) + f'<span class="c">{esc(code[m.end():])}</span>'
    return esc(code)


def block(name):
    text = (BOOK / "lab" / name).read_text().rstrip("\n")
    return "<pre><code>" + "\n".join(line(c) for c in text.split("\n")) + "</code></pre>"


for template in sorted(BOOK.glob("*.tmpl")):
    out = re.sub(r"\{\{FILE:([^}]+)\}\}", lambda m: block(m.group(1)), template.read_text())
    template.with_suffix(".html").write_text(out)
    print(f"{template.with_suffix('.html').name}: {len(out):,} characters")
