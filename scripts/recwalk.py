"""Minimal rec walker for diagnostics: yields (version, build, operation type, payload).

Frames operations the same way the Rust parser does (see AGENT.md, "Format"), without
interpreting command packets. Import it from other scripts in this directory.
"""

import os
import struct
import zlib

END_MARKER = bytes.fromhex("cea459b105db7b43")


def header_info(raw):
    """(major, minor, build) from an inflated chapter header."""
    nul = raw.index(b"\0")
    # After the game string: f32 save, u16 minor (scaled by 6553.6), u16 major, u32 build.
    minor_scaled, major, build = struct.unpack_from("<HHI", raw, nul + 5)
    return major, round(minor_scaled / 6553.6), build


def postgame_len(data, pos):
    """Length of a PostGame payload starting at pos."""
    start = pos
    pos += 12
    (count,) = struct.unpack_from("<I", data, pos)
    pos += 4
    for _ in range(count):
        pos += 6
        (players,) = struct.unpack_from("<I", data, pos)
        pos += 4 + 12 * players
    return pos + 16 - start


def walk(data):
    """Yield (major, build, op_type, payload) for every operation; op_type -1 is the end marker."""
    chapter = 0
    while True:
        header_end, next_chapter = struct.unpack_from("<II", data, chapter)
        raw = zlib.decompressobj(-15).decompress(data[chapter + 8 : header_end], 64)
        major, _, build = header_info(raw)
        end = next_chapter or len(data)
        pos = header_end
        while pos < end:
            if data[pos : pos + 8] == END_MARKER:
                yield major, build, -1, b""
                pos += 8
                continue
            (kind,) = struct.unpack_from("<I", data, pos)
            pos += 4
            if kind == 0:
                n = 356
            elif kind == 1:
                n = 4 + struct.unpack_from("<I", data, pos)[0] + 4
            elif kind == 2:
                n = 4
            elif kind == 3:
                n = 12
            elif kind == 4:
                n = 8 + struct.unpack_from("<I", data, pos + 4)[0]
            elif kind == 5:
                n = 28
            elif kind == 6:
                n = postgame_len(data, pos)
            else:
                raise ValueError(f"unknown operation {kind} at {pos - 4:#x}")
            yield major, build, kind, data[pos : pos + n]
            pos += n
        if not next_chapter:
            return
        chapter = next_chapter


def packets(data):
    """Yield (major, build, packet) for every action's command packet."""
    for major, build, kind, payload in walk(data):
        if kind == 1:
            yield major, build, payload[4:-4]


def rec_files(dirs):
    for d in dirs:
        for name in sorted(os.listdir(d)):
            if name.endswith(".aoe2record"):
                yield os.path.join(d, name)
