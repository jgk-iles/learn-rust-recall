#!/usr/bin/env python3
"""Generate exercises/chNN/src/*.rs from solutions/chNN/src/*.rs.

In a solution file, a block like

    // ✂ hint for the learner
    ...solution code...
    // ✂ end

becomes `todo!("hint for the learner")` in the exercise. Files without any
markers are left alone (some chapters, like 07, have hand-written starters).

Usage:
    tools/make_exercises.py          write the exercise files
    tools/make_exercises.py --check  fail if any exercise file is out of date
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
START = re.compile(r"^(\s*)// ✂ (?!end\b)(.*)$")
END = re.compile(r"^\s*// ✂ end\s*$")
HEADER = "#![allow(unused_variables, unused_mut, unused_imports, dead_code)]\n"


def convert(text: str) -> str:
    out, in_block = [], False
    for line in text.splitlines(keepends=True):
        if in_block:
            if END.match(line):
                in_block = False
            continue
        m = START.match(line)
        if m:
            indent, hint = m.groups()
            hint = hint.strip().replace("\\", "\\\\").replace('"', '\\"')
            # todo!() treats its message as a format string.
            hint = hint.replace("{", "{{").replace("}", "}}")
            out.append(f'{indent}todo!("{hint}")\n')
            in_block = True
        else:
            out.append(line)
    if in_block:
        raise ValueError("unterminated ✂ block")
    body = "".join(out)
    # The allow goes after the leading //! doc comment.
    lines = body.splitlines(keepends=True)
    i = 0
    while i < len(lines) and lines[i].startswith("//!"):
        i += 1
    head = "".join(lines[:i])
    rest = "".join(lines[i:]).lstrip("\n")
    return (head + "\n" if head else "") + HEADER + "\n" + rest


def main() -> int:
    check = "--check" in sys.argv
    stale = []
    for sol in sorted((ROOT / "solutions").glob("ch*/src/**/*.rs")):
        text = sol.read_text()
        if "// ✂ " not in text:
            continue
        rel = sol.relative_to(ROOT / "solutions")
        ex = ROOT / "exercises" / rel
        new = convert(text)
        if ex.exists() and ex.read_text() == new:
            continue
        if check:
            stale.append(str(ex.relative_to(ROOT)))
        else:
            ex.parent.mkdir(parents=True, exist_ok=True)
            ex.write_text(new)
            print(f"wrote {ex.relative_to(ROOT)}")
    if stale:
        print("out of date (run tools/make_exercises.py):\n  " + "\n  ".join(stale))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
