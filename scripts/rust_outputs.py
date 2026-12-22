#!/usr/bin/env python3
"""Runs the Rust Workshop's chapter examples and saves what they print, so the books only show real output.

For each chapter crate in rust/book<N>/ch<NN>/:
  - every examples/<name>.rs is run with `cargo run --example <name>` (with --release if the file contains a
    `// run: --release` line); stdout is saved
  - every broken/<name>.rs is compiled with rustc (it must fail); the error message is saved
  - `cargo test` is run on the crate; its output is saved as ch<NN>-cargo-test.txt
  - every session/<name>.sh is replayed line by line in a fresh empty folder, as a terminal transcript
    ("$ command" then its output, stdout and stderr together). `cd` lines move the session; a line starting with
    "! " is expected to fail (a compiler error shown on purpose); a line starting with "@ " is run but left out of the
    transcript (setup, such as writing a file). The folder appears as ~/workshop. Its bin/ folder is on PATH, and
    $WORKSHOP_RUST is the rust/ workspace, so a hidden setup line can build a workshop binary and link it there.
    In Book 2, whose chapters grow one app (crates/pos-till), $WORKSHOP_RUST is instead a copy of the workspace in
    which pos-till is the chapter's snapshot/, so each chapter's output shows the till as it was in that chapter.
Saved to content/rust/<book key>/out/ch<NN>-<name>.txt. The chapters include them with {{output ch05-<name>}}.

    python3 scripts/rust_outputs.py           # run everything and save
    python3 scripts/rust_outputs.py --check   # run everything; fail if any saved output is out of date

Needs cargo and rustc (the toolchain the outputs were made with is written to out/TOOLCHAIN). Timings in cargo's
output ("finished in 0.41s") and thread ids in panics differ on every run; --check ignores them.
"""
import argparse
import os
import re
import subprocess
import sys
import shutil
import tempfile
from contextlib import contextmanager
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RUST = ROOT / "rust"
BOOKS = {"book1": "ground-up", "book2": "desktop", "book3": "web", "book4": "one-core"}  # rust/<folder> → content/rust/<key>


# Parts of cargo's and the runtime's output that change on every run: timings, the thread id in a panic, and the
# hashed name of a build script's folder in target/, and the date header of an HTTP response.
NOISE = re.compile(r"(in|took) [0-9]+(\.[0-9]+)?m?s\b|thread '[^']+' \(\d+\)|(?<=/build/)[\w-]+-[0-9a-f]{16}(?=/)|[Dd]ate: \w{3}, \d{2} \w{3} \d{4} [\d:]{8} GMT")


def quiet(text):
    """The text without what changes between runs: timings, thread ids, and the order of `test … ok` lines
    (tests run in parallel, so they finish in a different order each time)."""
    lines, block, out = NOISE.sub("", text).splitlines(), [], []
    for line in lines + [""]:
        if line.startswith("test ") and " ... " in line:
            block.append(line)
            continue
        out.extend(sorted(block))
        block = []
        out.append(line)
    return "\n".join(out)


def run(cmd, cwd):
    return subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, env={**os.environ, "CARGO_TERM_COLOR": "never"})


@contextmanager
def snapshot_workspace(snapshot, app="pos-till"):
    """A temporary rust/ workspace whose crates/pos-till is `snapshot` (Book 2's till as one chapter left it), and
    whose other till crates are the chapter's copies in crates/ next to it, when it has them. Everything else is
    linked to the real workspace, and builds share its target/ folder."""
    with tempfile.TemporaryDirectory() as tmp:
        ws = Path(tmp) / "rust"
        ws.mkdir()
        for entry in RUST.iterdir():
            if entry.name in ("crates", "target"):
                continue
            if entry.name == "Cargo.lock":
                shutil.copy(entry, ws / entry.name)  # cargo may rewrite it
            elif entry.name == "Cargo.toml":
                # Books 2 and 3's crates were written when the workspace's sqlx dependency named the SQLite driver;
                # Book 4, chapter 1 moved it into the till's own manifest, so their snapshots get it back here.
                text = entry.read_text(encoding="utf-8")
                old = 'features = ["runtime-tokio", "macros", "migrate"] }'
                assert old in text, "the workspace's sqlx line changed: update snapshot_workspace"
                (ws / entry.name).write_text(text.replace(old, 'features = ["sqlite", "runtime-tokio", "macros", "migrate"] }'),
                                             encoding="utf-8")
            else:
                (ws / entry.name).symlink_to(entry)
        (ws / "crates").mkdir()
        others = snapshot.parent / "crates"  # the chapter's copies of the till's other crates, from chapter 9
        for crate in (RUST / "crates").iterdir():
            if crate.name == app:
                continue
            if (others / crate.name).is_dir():
                shutil.copytree(others / crate.name, ws / "crates" / crate.name, copy_function=shutil.copy)
                if (crate / "fonts").is_dir():
                    (ws / "crates" / crate.name / "fonts").symlink_to(crate / "fonts")
            else:
                (ws / "crates" / crate.name).symlink_to(crate)
        till, live = ws / "crates" / app, RUST / "crates" / app
        # Copies get the current time as their modification time (shutil.copy, not copy2): cargo decides what to
        # rebuild by comparing times, and builds of every chapter share target/, so an old time could make it reuse
        # another chapter's build.
        shutil.copytree(snapshot, till, copy_function=shutil.copy)
        for shared in ("icons", "ui/node_modules"):  # the till's: too big to copy per chapter
            if (live / shared).exists():
                (till / shared).symlink_to(live / shared)
        yield ws


@contextmanager
def system_workspace(snapshot):
    """Book 4: a temporary rust/ workspace made of one chapter's snapshot of the whole system (its Cargo.toml,
    Cargo.lock and crates/), with everything else (the other books' chapter crates) linked to the real workspace.
    Builds share the real target/ folder."""
    with tempfile.TemporaryDirectory() as tmp:
        ws = Path(tmp) / "rust"
        ws.mkdir()
        for entry in RUST.iterdir():
            if entry.name not in ("crates", "target", "Cargo.toml", "Cargo.lock"):
                (ws / entry.name).symlink_to(entry)
        for name in ("Cargo.toml", "Cargo.lock"):
            shutil.copy(snapshot / name, ws / name)
        # shutil.copy, not copy2: fresh modification times, as in snapshot_workspace
        shutil.copytree(snapshot / "crates", ws / "crates", copy_function=shutil.copy)
        for shared in ("pos-till/icons", "pos-till/ui/node_modules", "pos-till/ui/dist", "pos-till/gen",
                       "pos-till-slint/fonts", "pos-till-egui/fonts"):  # not in snapshots: too big, or built
            live = RUST / "crates" / shared
            if live.exists() and not (ws / "crates" / shared).exists():
                (ws / "crates" / shared).symlink_to(live)
        yield ws


def session(script, workspace=RUST):
    """Replays a session/<name>.sh file in a fresh folder and returns the transcript."""
    lines = []
    with tempfile.TemporaryDirectory() as tmp:
        cwd = Path(tmp)
        for raw in script.read_text(encoding="utf-8").splitlines():
            if not raw.strip() or raw.lstrip().startswith("#"):
                continue
            hidden = raw.startswith("@ ")
            expect_fail = raw.startswith("! ")
            cmd = raw[2:] if expect_fail or hidden else raw
            if not hidden:
                lines.append(f"$ {cmd}")
            if cmd.startswith("cd "):
                target = cmd[3:].strip().replace("$WORKSHOP_RUST", str(workspace))
                cwd = (cwd / target).resolve()
                continue
            env = {**os.environ, "CARGO_TERM_COLOR": "never", "WORKSHOP_RUST": str(workspace),
                   "PATH": f"{Path(tmp) / 'bin'}:{os.environ['PATH']}"}
            if workspace != RUST:  # a snapshot workspace builds into the real target/ folder
                env["CARGO_TARGET_DIR"] = str(RUST / "target")
            r = subprocess.run(["bash", "-c", cmd], cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                               env=env)
            if (r.returncode != 0) != expect_fail:
                sys.exit(f"{script}: `{cmd}` exited with {r.returncode}:\n{r.stdout}")
            out = r.stdout.replace(str(Path(tmp).resolve()), "~/workshop").replace(tmp, "~/workshop")
            out = out.replace(str(workspace), "~/oni-alien/rust").replace(str(RUST), "~/oni-alien/rust").rstrip("\n")
            if out and not hidden:
                lines.append(out)
    return "\n".join(lines) + "\n"


def outputs():
    """Yield (path of the saved file, text) for every example and broken file."""
    for folder, key in BOOKS.items():
        out_dir = ROOT / "content" / "rust" / key / "out"
        version = run(["rustc", "--version"], RUST).stdout.strip()
        yield out_dir / "TOOLCHAIN", version + "\n"
        for ch in sorted((RUST / folder).glob("ch[0-9][0-9]")):
            if not (ch / "Cargo.toml").exists():  # Book 2's chapters grow one app: sessions only
                scripts = sorted((ch / "session").glob("*.sh"))
                if scripts and (ch / "snapshot").is_dir() and folder == "book4":
                    with system_workspace(ch / "snapshot") as ws:
                        texts = [session(sh, ws) for sh in scripts]
                elif scripts and (ch / "snapshot").is_dir():
                    app = {"book2": "pos-till", "book3": "back-office"}[folder]  # rust_snapshot.MAIN
                    with snapshot_workspace(ch / "snapshot", app) as ws:
                        texts = [session(sh, ws) for sh in scripts]
                else:
                    texts = [session(sh) for sh in scripts]
                for sh, text in zip(scripts, texts):
                    yield out_dir / f"{ch.name}-{sh.stem}.txt", text
                continue
            package = run(["cargo", "pkgid"], ch).stdout.strip().split("#")[1].split("@")[0]
            for ex in sorted((ch / "examples").glob("*.rs")):
                # an example that measures speed says so with a `// run: --release` line, and runs optimised
                release = ["--release"] if "// run: --release" in ex.read_text(encoding="utf-8") else []
                r = run(["cargo", "run", "--quiet", *release, "--package", package, "--example", ex.stem], RUST)
                if r.returncode != 0:
                    sys.exit(f"example {ex} failed:\n{r.stderr}")
                yield out_dir / f"{ch.name}-{ex.stem}.txt", r.stdout
            r = run(["cargo", "test", "--package", package], RUST)
            if r.returncode != 0:
                sys.exit(f"tests of {package} failed:\n{r.stdout}{r.stderr}")
            yield out_dir / f"{ch.name}-cargo-test.txt", r.stdout
            for bad in sorted((ch / "broken").glob("*.rs")):
                with tempfile.TemporaryDirectory() as tmp:
                    r = run(["rustc", "--edition", "2024", "--color", "never", "--emit", "metadata",
                             "--out-dir", tmp, f"broken/{bad.name}"], ch)
                if r.returncode == 0:
                    sys.exit(f"{bad} was meant not to compile, but it did")
                yield out_dir / f"{ch.name}-{bad.stem}.txt", r.stderr
            for sh in sorted((ch / "session").glob("*.sh")):
                yield out_dir / f"{ch.name}-{sh.stem}.txt", session(sh)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true", help="fail if a saved output differs from a fresh run")
    args = ap.parse_args()
    stale = []
    for path, text in outputs():
        if not args.check and path.exists() and quiet(path.read_text(encoding="utf-8")) == quiet(text):
            continue  # unchanged apart from timings: keep the saved run

        if args.check:
            if not path.exists() or quiet(path.read_text(encoding="utf-8")) != quiet(text):
                stale.append(path)
            continue
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        print(f"wrote {path.relative_to(ROOT)}")
    if stale:
        print("out of date (run scripts/rust_outputs.py):", *[str(p.relative_to(ROOT)) for p in stale], sep="\n  ")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
