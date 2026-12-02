"""Differences between genie's world layout and ours that nothing explains.

Usage:
    cargo run -q -p dump-layout -- --json <genie world.rs> > genie.json
    cargo run -q -p dump-layout -- --json crates/aoe2rec/src/world > ours.json
    python3 scripts/genie_diff.py genie.json ours.json

Sorts every difference, field by field, into the kinds AGENT.md documents (version gates,
`unknown_before_*` fields, genie's magics and asserts removed, `ver`/`build` passed down,
`aoe2rec:` notes) and prints the rest. Exits with 1 when something is unexplained.
"""

import collections
import json
import re
import sys

GATE = re.compile(
    r"\b(ver|build|new_save_game_version|game_build_number)\b\s*(>=|<|>|<=|==)\s*(SAVE_|BUILD_)\w+"
    r"|\((SAVE_|BUILD_)\w+\.\.(SAVE_|BUILD_)\w+\)\.contains"
)
# genie's value shapes are in layout_shapes.rs, not world.rs.
SHAPES = {"LenString16", "LenString32", "SigString", "LenVec32<T>", "Positioned<T>"}


def remove_gate(attr):
    """`attr` without its `if(...)` argument when that tests the version or build."""
    start = attr.find("if(")
    if start < 0:
        return attr
    depth, end = 0, start + 2
    for end in range(start + 2, len(attr)):
        depth += {"(": 1, ")": -1}.get(attr[end], 0)
        if depth == 0:
            break
    if not GATE.search(attr[start : end + 1]):
        return attr
    rest = attr[end + 1 :]
    rest = rest.removeprefix(", ")
    return attr[:start] + rest


def without_gates(attrs):
    """`br(if(...))` gates on the version or build removed."""
    out = []
    for attr in attrs:
        attr = remove_gate(attr)
        if attr not in ("br()", ""):
            out.append(attr)
    return out


def without_genie_only(attrs):
    """genie's `magic` and `assert` attributes removed (we read them as fields)."""
    out = []
    for attr in attrs:
        attr = re.sub(r"(,\s*)?magic\s*=\s*b?\"[^\"]*\"", "", attr)
        attr = re.sub(r"(,\s*)?magic\s*=\s*[^,)]+", "", attr)
        attr = re.sub(r"(,\s*)?assert\([^)]*\)", "", attr)
        attr = attr.replace("(, ", "(")
        if attr not in ("brw()", "br()", "bw()"):
            out.append(attr)
    return out


def mechanical(attrs):
    """`.unwrap_or(0)` on gated counts and the `ver`/`build` arguments passed down."""
    out = []
    for attr in attrs:
        attr = attr.replace(".unwrap_or(0)", "")
        attr = re.sub(r"\bbuild(: u32)?, ", "", attr)
        attr = re.sub(r", build(: u32)?\b", "", attr)
        attr = re.sub(r",\s*args \{ inner: \(ver,\) \}", "", attr)
        attr = re.sub(r",\s*args\(ver\)", "", attr)
        if attr in ("br(args(ver))", "br(import(ver: u32))", "br()"):
            continue
        out.append(attr)
    return out


def explain(genie, ours):
    """The kind of difference between two versions of a field, or None."""
    gtype, otype = genie["type"], ours["type"]
    gattrs, oattrs = genie["attrs"], ours["attrs"]
    bare = re.sub(r"^Option<(.*)>$", r"\1", otype)
    gated = any(GATE.search(a) for a in oattrs)
    same_attrs = mechanical(without_gates(oattrs)) == mechanical(
        without_genie_only(gattrs)
    )
    if same_attrs and (gtype == otype or (gated and bare == gtype)):
        if gated:
            return "version gate"
        if without_genie_only(gattrs) != gattrs:
            return "genie's magic/assert removed"
        return "ver/build passed down, unwrap_or"
    if any("magic" in a for a in gattrs) and re.fullmatch(r"\[u8; \d+\]", bare):
        return "magic read as bytes"
    return None


def main():
    with open(sys.argv[1]) as f:
        genie = {item["name"]: item for item in json.load(f)}
    with open(sys.argv[2]) as f:
        ours = {item["name"]: item for item in json.load(f)}
    kinds = collections.Counter()
    rest = []
    for name, item in ours.items():
        theirs = genie.get(name)
        if theirs is None:
            if item.get("note"):
                kinds["aoe2rec: note"] += 1
            elif name in SHAPES:
                kinds["value shape (genie's layout_shapes.rs)"] += 1
            else:
                rest.append(f"new item {name}")
            continue
        if mechanical(item["attrs"]) != mechanical(theirs["attrs"]) and not item.get(
            "note"
        ):
            rest.append(f"item {name}: genie {theirs['attrs']}, ours {item['attrs']}")
        their_fields = {f["name"]: f for f in theirs["fields"]}
        for field in item["fields"]:
            fname = field["name"]
            theirs_f = their_fields.get(fname)
            if (
                theirs_f
                and theirs_f["type"] == field["type"]
                and theirs_f["attrs"] == field["attrs"]
            ):
                continue
            if field.get("note"):
                kinds["aoe2rec: note"] += 1
            elif fname.startswith("unknown_before_") or re.match(r"unknown_\d", fname):
                kinds["unknown_before_* / unknown_N"] += 1
            elif theirs_f is None:
                if any(GATE.search(a) for a in field["attrs"]):
                    kinds["new gated field"] += 1
                else:
                    rest.append(
                        f"{name}.{fname}: new field {field['type']} {field['attrs']}"
                    )
            elif kind := explain(theirs_f, field):
                kinds[kind] += 1
            else:
                rest.append(
                    f"{name}.{fname}:\n    genie {theirs_f['type']} {theirs_f['attrs']}"
                    f"\n    ours  {field['type']} {field['attrs']}"
                )
        names = {f["name"] for f in item["fields"]}
        for fname, field in their_fields.items():
            if fname not in names:
                rest.append(f"{name}.{fname}: only in genie ({field['type']})")
    rest += [f"only in genie: {name}" for name in genie if name not in ours]
    for kind, count in kinds.most_common():
        print(f"{count:5d}  {kind}")
    print(f"{len(rest)} unexplained")
    for line in rest:
        print(line)
    sys.exit(1 if rest else 0)


if __name__ == "__main__":
    main()
