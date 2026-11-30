#!/usr/bin/env python3
"""Summarize `aoe2rec-tools world` output: chapter headers per save version and failure place.

Usage: aoe2rec-tools world <recs> | scripts/world_summary.py
"""

import collections
import re
import sys


def main():
    totals = collections.Counter()
    for line in sys.stdin:
        m = re.match(r"([\d.]+): (\d+) chapter headers: (.*)", line.strip())
        if not m:
            continue
        version, count, outcome = m.group(1), int(m.group(2)), m.group(3)
        # Keep the error kind and the innermost field; drop offsets and found bytes.
        place = re.search(r"\((.*?) in (.*)\)$", outcome)
        if place:
            kind = re.sub(r" at 0x[0-9a-f]+(: \[.*\])?", "", place.group(1))
            innermost = place.group(2).split(" < ")[-1]
            outcome = f"{kind} in {innermost}"
        totals[(version, outcome)] += count
    for (version, outcome), count in sorted(totals.items()):
        print(f"{version:>5} {count:4} {outcome}")


if __name__ == "__main__":
    main()
