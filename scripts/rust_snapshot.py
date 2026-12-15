#!/usr/bin/env python3
"""Copies the till's source as it is now into rust/book2/chNN/snapshot/, so a chapter can quote and readers can
browse the code exactly as it was at the end of that chapter (Book 2 grows one app; see docs/PLAN-rust.md).

    python3 scripts/rust_snapshot.py book2-ch03

Copies the source files only: no node_modules, no built pages, no generated schemas, no icons.
Chapters quote a snapshot with {{listing rust/crates/pos-till/<file>#anchor@book2-ch03}}.
"""
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TILL = ROOT / "rust" / "crates" / "pos-till"
SKIP = {"node_modules", "dist", "gen", "icons", "target"}


def main(ref):
    book, chapter = ref.split("-")  # book2-ch03
    dest = ROOT / "rust" / book / chapter / "snapshot"
    if dest.exists():
        shutil.rmtree(dest)
    for f in sorted(TILL.rglob("*")):
        rel = f.relative_to(TILL)
        if f.is_dir() or SKIP & set(rel.parts) or f.name == "package-lock.json":
            continue
        (dest / rel).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(f, dest / rel)
    (dest / "README.md").write_text(
        f"# The till at the end of {book.replace('book', 'Book ')}, chapter {int(chapter[2:])}\n\n"
        "A copy of `rust/crates/pos-till`'s source as it compiled at the end of this chapter, for reading and for "
        "the book's listings. It isn't built on its own: the live code is in `rust/crates/pos-till`.\n",
        encoding="utf-8")
    print(f"wrote {dest.relative_to(ROOT)} ({sum(1 for _ in dest.rglob('*') if _.is_file())} files)")


if __name__ == "__main__":
    main(sys.argv[1])
