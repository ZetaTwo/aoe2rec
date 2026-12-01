#!/usr/bin/env python3
"""Check that each command's `num` field matches the number of ids in its word tail.

Usage: scripts/check_counts.py <rec dirs...>

A word tail absorbs any 4-byte shift in the fixed part, so a layout that is wrong for
some save versions still "fits". This prints, per command and save version, how often
`num` equals the id count, which exposes such shifts. The layouts are the ones in
crates/aoe2rec/src/commands.rs, read with `dump-layout --json` (built with cargo).
"""

import collections
import json
import os
import re
import struct
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import recwalk

ROOT = Path(__file__).resolve().parent.parent
COMMANDS = ROOT / "crates/aoe2rec/src/commands.rs"
FORMATS = {"u8": "B", "i8": "b", "u16": "H", "i16": "h", "u32": "I", "i32": "i"}
SIZES = {"u8": 1, "i8": 1, "u16": 2, "i16": 2, "u32": 4, "i32": 4, "f32": 4}


def field_type(field):
    """The integer type a field is read as: `Option<T>` unwrapped, `map`ped enums as their repr."""
    for attr in field["attrs"]:
        if m := re.match(r"br\(map = \|value: (\w+)\|", attr):
            return m.group(1)
    m = re.fullmatch(r"Option<(.+)>", field["type"])
    return m.group(1) if m else field["type"]


def field_size(field):
    t = field_type(field)
    m = re.fullmatch(r"\[u8; (\d+)\]", t)
    return int(m.group(1)) if m else SIZES[t]


def gate(field):
    """The `major` condition of a version-gated field, if it has one."""
    for attr in field["attrs"]:
        if m := re.fullmatch(r"br\(if\((.*)\)\)", attr):
            return m.group(1)
    return None


def layouts():
    """command byte -> (name, offset of num, its format, fixed length, [(size, gate)])."""
    dump = subprocess.run(
        ["cargo", "run", "-q", "-p", "dump-layout", "--", "--json", str(COMMANDS)],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    )
    items = {item["name"]: item for item in json.loads(dump.stdout)}
    out = {}
    for variant in items["Command"]["fields"]:
        command = items.get(variant["type"])
        byte = re.search(r"command == (0x[0-9a-f]+)", " ".join(variant["attrs"]))
        if not command or not byte or "FIXED" not in command["consts"]:
            continue
        *fixed, tail = command["fields"]
        if tail["type"] != "Vec<i32>":
            continue
        offset, num, gated = 4, None, []
        for field in fixed[2:]:  # after commp_id and size, in the packet header
            if field["name"] == "num" and field_type(field) in FORMATS:
                num = (offset, FORMATS[field_type(field)])
            if condition := gate(field):
                gated.append((field_size(field), condition))
            offset += field_size(field)
        if num:
            out[int(byte.group(1), 16)] = (
                command["name"],
                *num,
                int(command["consts"]["FIXED"], 16),
                gated,
            )
    return out


def main():
    layouts_by_byte = layouts()
    results = collections.defaultdict(collections.Counter)
    for path in recwalk.rec_files(sys.argv[1:]):
        data = Path(path).read_bytes()
        for major, _, packet in recwalk.packets(data):
            layout = layouts_by_byte.get(packet[0])
            if not layout:
                continue
            name, at, fmt, fixed, gated = layout
            for size, condition in gated:
                if not eval(condition, {"major": major}):
                    fixed -= size
            if len(packet) < fixed or (len(packet) - fixed) % 4:
                results[(name, major)]["misfit"] += 1
                continue
            (num,) = struct.unpack_from("<" + fmt, packet, at)
            ids = (len(packet) - fixed) // 4
            if num == ids:
                outcome = "ok"
            elif num == (1 << (8 * struct.calcsize(fmt))) - 1 and ids == 0:
                outcome = "num=-1, no ids"
            else:
                outcome = f"num-ids={num - ids}"
            results[(name, major)][outcome] += 1
    for (name, major), counter in sorted(results.items()):
        flag = "" if set(counter) <= {"ok", "num=-1, no ids"} else "  <--"
        print(f"{name:22} {major}: {dict(counter)}{flag}")


if __name__ == "__main__":
    main()
