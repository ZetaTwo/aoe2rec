"""Differences between genie's world layout and ours that nothing explains.

Usage:
    cargo run -q -p dump-layout -- --json <genie world.rs> > genie.json
    cargo run -q -p dump-layout -- --json crates/aoe2rec/src/world > ours.json
    python3 scripts/genie_diff.py genie.json ours.json

Sorts every difference, field by field, into the kinds AGENT.md documents (version gates,
`unknown_before_*` fields, genie's magics and asserts removed, `ver`/`build` passed down
and the read's arguments passed on write too, fixed counts read into arrays, counts
computed or asserted on write, gates checked on write, genie's `if(count > 0)` on a list
dropped, `aoe2rec:` notes) and prints the rest.
Exits with 1 when something is unexplained.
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
    """`.unwrap_or(0)` on gated counts, the `ver`/`build` arguments passed down, and the
    write's imports and arguments (they pass on what the read's pass)."""
    out = []
    for attr in attrs:
        if attr.startswith(("bw(import(", "bw(args(")):
            continue
        attr = attr.replace(".unwrap_or(0)", "")
        attr = re.sub(r"\bbuild(: u32)?, ", "", attr)
        attr = re.sub(r", build(: u32)?\b", "", attr)
        attr = re.sub(r",\s*args \{ inner: \(ver,\) \}", "", attr)
        attr = re.sub(r",\s*args\(ver\)", "", attr)
        if attr in ("br(args(ver))", "br(import(ver: u32))", "br()"):
            continue
        out.append(attr)
    return out


COUNT = re.compile(r"(,\s*)?\bcount = (\d+)(,\s*)?")
# serde and `Default` stop at 32 elements; longer fixed counts stay `Vec`s.
MAX_ARRAY = 32


def as_array(genie, ours):
    """genie's field with a fixed `count = N` (N up to 32) as the array we read it into, or
    None when it has none or ours is not an array."""
    gtype = genie["type"]
    m = re.fullmatch(r"(Option<)?Vec<(.*?)>(>)?", gtype)
    if not m or "[" not in ours["type"]:
        return None
    attrs, n = [], None
    for attr in genie["attrs"]:
        c = COUNT.search(attr) if attr.startswith("br(") else None
        if c and n is None:
            n = int(c.group(2))
            sep = ", " if c.group(1) and c.group(3) else ""
            attr = attr[: c.start()] + sep + attr[c.end() :]
            attr = re.sub(r"args \{ inner: (\([^)]*\)) \}", r"args\1", attr)
            attr = attr.replace("args((ver,))", "args(ver)").replace("(ver,)", "(ver)")
            if attr == "br()":
                continue
        attrs.append(attr)
    if n is None or n > MAX_ARRAY:
        return None
    ty = f"[{m.group(2)}; {n}]"
    return {**genie, "type": f"Option<{ty}>" if m.group(1) else ty, "attrs": attrs}


def without_len_assert(ours):
    """Our field without the write asserts on its lengths (its own, or its entries' against
    a count beside it), or None when it has none."""
    name = re.escape(ours["name"])
    check = re.compile(rf"bw\(assert\({name}\.(?!is_some\(\) == ).*\)\)")
    attrs = [a for a in ours["attrs"] if not check.fullmatch(a)]
    return {**ours, "attrs": attrs} if len(attrs) < len(ours["attrs"]) else None


def without_gate_assert(ours):
    """Our field without the write assert that it is present exactly where its read gate
    holds, or None when it has none."""
    check = re.compile(rf"bw\(assert\({re.escape(ours['name'])}\.is_some\(\) == .*\)\)")
    attrs = [a for a in ours["attrs"] if not check.fullmatch(a)]
    return {**ours, "attrs": attrs} if len(attrs) < len(ours["attrs"]) else None


def without_computed_count(ours):
    """Our field without `temp` and the write's `try_calc` from a list's length, or None
    when it is not such a count."""
    calc = re.compile(r"bw\(try_calc = .*(\.len\(\)|Vec::len).*\)")
    attrs, removed = [], 0
    for attr in ours["attrs"]:
        if calc.fullmatch(attr):
            removed += 1
            continue
        if attr == "br(temp)" or attr.startswith("br(temp, "):
            removed += 1
            attr = attr.replace("temp, ", "", 1) if attr != "br(temp)" else ""
        if attr:
            attrs.append(attr)
    return {**ours, "attrs": attrs} if removed == 2 else None


POSITIVE = re.compile(
    r"!\((\w+) < 1\)|(\w+)(?:\.unwrap_or(?:_default)?\((?:0)?\))? (?:> 0|!= 0)"
)


def tests_count(part, name):
    """Whether `part` of a condition only tests the field `name` for being positive."""
    m = POSITIVE.fullmatch(part)
    return bool(m and name and name in m.groups())


def without_count_gate(genie):
    """genie's list without the part of its `if` that only tests its count for being
    positive (an empty list reads the same), or None when it has no such part."""
    attrs, changed = [], False
    for attr in genie["attrs"]:
        if attr.startswith("br(if("):
            depth, end = 0, 0
            for end in range(5, len(attr)):
                depth += {"(": 1, ")": -1}.get(attr[end], 0)
                if depth == 0:
                    break
            cond, rest = attr[6:end], attr[end + 1 : -1].removeprefix(", ")
            count = re.search(r"count = \(?(\w+)", rest)
            name = count.group(1) if count else None
            parts = [p for p in cond.split(" && ") if not tests_count(p, name)]
            if len(parts) < len(cond.split(" && ")):
                changed = True
                attr = (
                    f"br(if({' && '.join(parts)}), {rest})" if parts else f"br({rest})"
                )
        attrs.append(attr)
    if not changed:
        return None
    gtype = genie["type"]
    if not any(a.startswith("br(if(") for a in attrs):
        gtype = re.sub(r"^Option<(.*)>$", r"\1", gtype)
    return {**genie, "type": gtype, "attrs": attrs}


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
            if ungated := without_gate_assert(field):
                kinds["gate checked on write"] += 1
                field = ungated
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
            elif (array := as_array(theirs_f, field)) and (
                array["type"] == field["type"]
                and array["attrs"] == field["attrs"]
                or explain(array, field)
            ):
                kinds["genie's fixed-count Vec, our array"] += 1
            elif (asserted := without_len_assert(field)) and (
                asserted["type"] == theirs_f["type"]
                and asserted["attrs"] == theirs_f["attrs"]
                or explain(theirs_f, asserted)
            ):
                kinds["list length asserted on write"] += 1
            elif (computed := without_computed_count(field)) and (
                computed["type"] == theirs_f["type"]
                and computed["attrs"] == theirs_f["attrs"]
                or explain(theirs_f, computed)
            ):
                kinds["count computed on write"] += 1
            elif (ungated := without_count_gate(theirs_f)) and (
                ungated["type"] == field["type"]
                and ungated["attrs"] == field["attrs"]
                or explain(ungated, field)
            ):
                kinds["genie's if(count > 0) on a list dropped"] += 1
            else:
                rest.append(
                    f"{name}.{fname}:\n    genie {theirs_f['type']} {theirs_f['attrs']}"
                    f"\n    ours  {field['type']} {field['attrs']}"
                )
        names = {f["name"] for f in item["fields"]}
        notes = " ".join(f.get("note") or "" for f in item["fields"])
        for fname, field in their_fields.items():
            if fname in names:
                continue
            if f"`{fname}`" in notes:
                kinds["aoe2rec: note (genie's field folded into ours)"] += 1
            else:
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
