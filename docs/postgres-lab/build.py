#!/usr/bin/env python3
"""Expands {{sql:file}} (lab/file, html-escaped) and {{out:file}} (out/file) in the chapter sources and writes the chapters."""
import re, html, pathlib, sys
src = pathlib.Path('/var/tmp/pglab/book'); lab = pathlib.Path('/var/tmp/pglab/lab'); out = pathlib.Path('/var/tmp/pglab/out')
dest = pathlib.Path('/home/user/oni-alien/content/handbooks/postgres')
def sub(m):
    kind, name = m.group(1), m.group(2)
    p = (lab if kind == 'sql' else out) / name
    return html.escape(p.read_text().rstrip('\n'), quote=False)
for f in sorted(list(src.glob('[0-9][0-9]-*.html')) + list(src.glob('appendix-*.html'))):
    t = re.sub(r'\{\{(sql|out):([^}]+)\}\}', sub, f.read_text())
    (dest / f.name).write_text(t)
    print('wrote', f.name, len(t))
