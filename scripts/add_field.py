#!/usr/bin/env python3
"""Insert a field into a struct of crates/aoe2rec/src/world/ (and its manual Default).

Usage: scripts/add_field.py <struct> <after field> <new field> <rust type> <gate> [doc]

The new field is `#[br(if(<gate>))] pub <new field>: Option<<rust type>>`, after <after field>.
"""

import re
import sys
from pathlib import Path

WORLD = Path("crates/aoe2rec/src/world")


def main():
    struct, after, field, rust_type, gate = sys.argv[1:6]
    doc = sys.argv[6] if len(sys.argv) > 6 else f"aoe2rec: present when {gate}."
    paths = [
        p
        for p in sorted(WORLD.glob("*.rs"))
        if f"pub struct {struct} {{" in p.read_text()
    ]
    if len(paths) != 1:
        sys.exit(f"{struct} is defined in {len(paths)} files")
    path = paths[0]
    s = path.read_text()
    start = s.index(f"pub struct {struct} {{")
    end = s.index("\n}\n", start) + 1  # keep the last field's newline
    body = s[start:end]
    m = re.search(rf"^    pub {after}: [^\n]*\n", body, re.MULTILINE)
    if not m:
        sys.exit(f"{struct} has no field {after}")
    new = (
        f"    /// {doc}\n    #[br(if({gate}))]\n    pub {field}: Option<{rust_type}>,\n"
    )
    body = body[: m.end()] + new + body[m.end() :]
    s = s[:start] + body + s[end:]
    impl = f"impl Default for {struct} {{"
    if impl in s:
        start = s.index(impl)
        end = s.index("\n}\n", start) + 1  # keep the last field's newline
        block = s[start:end]
        m = re.search(rf"^            {after}: [^\n]*\n", block, re.MULTILINE)
        block = (
            block[: m.end()]
            + f"            {field}: Default::default(),\n"
            + block[m.end() :]
        )
        s = s[:start] + block + s[end:]
    path.write_text(s)
    print(path)


if __name__ == "__main__":
    main()
