#!/usr/bin/env python3
"""Expands markers in the chapter sources (book/) and writes the chapters to content/handbooks/observability/.
{{src:file}} = lab/file, html-escaped; {{out:file}} = out/file, html-escaped; {{raw:file}} = out/file, as is (SVG);
{{warn}} and {{labicon}} = the label icons."""
import re, html, pathlib
base = pathlib.Path('/var/tmp/obslab'); src = base / 'book'; lab = base / 'lab'; out = base / 'out'
dest = pathlib.Path('/home/user/oni-alien/content/handbooks/observability')
WARN = '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 1 15 14H1z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/><path d="M8 6v4M8 11.5v.5" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/></svg>'
LAB = '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M6 1.5h4M6.8 1.5v4.2L2.5 13a1.2 1.2 0 0 0 1 1.8h9a1.2 1.2 0 0 0 1-1.8L9.2 5.7V1.5" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/></svg>'
def sub(m):
    kind, name = m.group(1), m.group(2)
    if kind == 'src': return html.escape((lab / name).read_text().rstrip('\n'), quote=False)
    if kind == 'out': return html.escape((out / name).read_text().rstrip('\n'), quote=False)
    return (out / name).read_text().rstrip('\n')
for f in sorted(list(src.glob('[0-9][0-9]-*.html')) + list(src.glob('appendix-*.html'))):
    t = re.sub(r'\{\{(src|out|raw):([^}]+)\}\}', sub, f.read_text()).replace('{{warn}}', WARN).replace('{{labicon}}', LAB)
    (dest / f.name).write_text(t)
    print('wrote', f.name, len(t))
