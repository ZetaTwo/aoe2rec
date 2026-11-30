#!/usr/bin/env python3
"""Check that each command's `num` field matches the number of ids in its word tail.

Usage: scripts/check_counts.py <genie generated.rs> <rec dirs...>

A word tail absorbs any 4-byte shift in the fixed part, so a layout that is wrong for
some save versions still "fits". This prints, per command and save version, how often
`num` equals the id count, which exposes such shifts.
"""

import collections
import os
import struct
import sys
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gen_commands
import recwalk

FORMATS = {"u8": "B", "i8": "b", "u16": "H", "i16": "h", "u32": "I", "i32": "i"}


def main():
    layouts = {}
    for c in gen_commands.parse(Path(sys.argv[1]).read_text()):
        if c["tail"] != "Words":
            continue
        num = [f for f in c["fields"] if f[1] == "num" and f[2] in FORMATS]
        if num:
            gated = [
                (gen_commands.type_size(f[2]), gen_commands.GATES[(c["name"], f[1])])
                for f in c["fields"]
                if (c["name"], f[1]) in gen_commands.GATES
            ]
            layouts[c["byte"]] = (
                c["name"],
                int(num[0][0], 16),
                FORMATS[num[0][2]],
                c["fixed"],
                gated,
            )
    results = collections.defaultdict(collections.Counter)
    for path in recwalk.rec_files(sys.argv[2:]):
        data = Path(path).read_bytes()
        for major, _, packet in recwalk.packets(data):
            layout = layouts.get(packet[0])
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
