#!/usr/bin/env python3
"""Generate crates/aoe2rec/src/commands.rs from genie's command layouts.

Usage: scripts/gen_commands.py <genie generated.rs> > crates/aoe2rec/src/commands.rs
       scripts/gen_commands.py <genie generated.rs> --bt > patterns/aoe2commands.bt

The input is genie-rec's `src/de/command/generated.rs`
(https://github.com/librematch/genie/blob/main/crates/formats/genie-rec/src/de/command/generated.rs).
Every packet is: command byte, `commp_id`, `u16` size (packet length - 4), the fields of
the fixed part in offset order, then a tail (nothing, i32 words, or bytes) whose length
follows from the size.
"""

import re
import sys
from pathlib import Path

# Layouts the corpus contradicts, replacing genie's: name -> (fixed, tail, fields).
# Field docs use genie's format: (offset, name, type); the tail field's offset ends in "..".
OVERRIDES = {
    # genie: a 12-byte gap and a byte tail, which does not fit 12-byte packets. Every
    # packet is a u32 count at 0x04, from 64 a u32 (0x99/0x9a in the corpus, likely the
    # unit kind), then `num` object ids.
    "TransformObjects": (
        0x0C,
        "Words",
        [
            ("0x01", "commp_id", "u8"),
            ("0x04", "num", "u32"),
            ("0x08", "field_0x08", "u32"),
            ("0x0c..", "ids", "Vec<i32>"),
        ],
    ),
}

# Fields that older save versions do not have: (command, field) -> condition on `major`.
# The field becomes Option<T>; the fixed part is shorter by its size when absent.
GATES = {
    # Unload packets are 24 + 4n bytes up to 64.3 (build 147949) and 25 + 4n from 66.3
    # (build 153015).
    ("Unload", "field_0x18"): "major >= 66",
    # Up to 64 `num` is one more than the id count unless this field is left out.
    ("MultiQueue", "button_location_id"): "major >= 66",
    ("TransformObjects", "field_0x08"): "major >= 64",
}

# Names for genie placeholder fields, from aoe2rec's earlier hand-written actions where the
# offset matches: (command, genie field) -> name.
RENAMES = {
    # Always equals the number of building ids in the corpus.
    ("Research", "field_0x08"): "selected",
    ("Game", "field_0x04"): "subcommand",
}

# Fields read as a named enum; values without a name fall back to `Unknown(n)`, so the
# round trip stays lossless: (command, genie field) -> enum name.
FIELD_ENUMS = {
    ("Game", "field_0x04"): "GameSubcommand",
    ("UnitOrder", "action"): "OrderType",
}

# enum name -> (repr type, [(value, variant)]). Names from aoe2rec's earlier actions.
ENUMS = {
    "GameSubcommand": (
        "u16",
        [
            (0, "Diplomacy"),
            (1, "Speed"),
            (2, "InstantBuild"),
            (4, "QuickBuild"),
            (5, "AlliedVictory"),
            (6, "Cheat"),
            (10, "Spy"),
            (13, "FarmQueue"),
            (14, "FarmUnqueue"),
            (16, "FarmAutoqueue"),
            (17, "FishtrapQueue"),
            (18, "FishtrapUnqueue"),
            (19, "FishtrapAutoqueue"),
            (20, "DefaultStance"),
        ],
    ),
    "OrderType": ("u8", [(1, "Pack"), (2, "Unpack"), (4, "Unqueue"), (6, "Garrison")]),
}

# Commands genie has no layout for, named after aoe2rec's earlier actions. Kept as raw
# bytes after the packet header.
EXTRA_COMMANDS = [(0x0F, "Spec"), (0x35, "AiCommand"), (0xFF, "Achievements")]

TYPE_SIZES = {"u8": 1, "i8": 1, "u16": 2, "i16": 2, "u32": 4, "i32": 4, "f32": 4}


def type_size(rust_type):
    if rust_type in ENUMS:
        rust_type = ENUMS[rust_type][0]
    if rust_type in TYPE_SIZES:
        return TYPE_SIZES[rust_type]
    m = re.fullmatch(r"\[u8; (\d+)\]", rust_type)
    if m:
        return int(m.group(1))
    raise ValueError(f"unknown type {rust_type}")


def parse(source):
    commands = []
    for block in re.split(r"\n(?=/// `0x[0-9a-f]+` `)", source):
        head = re.match(r"/// `(0x[0-9a-f]+)` `(\w+)`(.*)\n", block)
        if not head:
            continue
        byte, symbol, rest = head.groups()
        name = re.search(r"pub struct (\w+)", block).group(1)
        fixed = int(re.search(r"FIXED: usize = (0x[0-9a-f]+)", block).group(1), 16)
        tail = re.search(r"Tail::(\w+)", block).group(1)
        body = re.search(r"pub struct \w+ \{\n(.*?)\n\}", block, re.DOTALL).group(1)
        fields = []
        for doc, field, rust_type in re.findall(
            r"    /// `\+(0x[0-9a-f]+(?:\.\.)?)`[^\n]*\n    pub (\w+): ([^,]+),", body
        ):
            fields.append((doc, field, rust_type))
        if name in OVERRIDES:
            fixed, tail, fields = OVERRIDES[name]
        fields = [
            (
                doc,
                RENAMES.get((name, field), field),
                FIELD_ENUMS.get((name, field), rust_type),
            )
            for doc, field, rust_type in fields
        ]
        commands.append(
            {
                "byte": int(byte, 16),
                "symbol": symbol,
                "doc": rest.strip(" ()."),
                "name": name,
                "fixed": fixed,
                "tail": tail,
                "fields": fields,
            }
        )
    return commands


def emit_command(c):
    gates = [
        (f, GATES[(c["name"], f[1])]) for f in c["fields"] if (c["name"], f[1]) in GATES
    ]
    out = []
    if c["symbol"]:
        out.append(f"/// `{c['byte']:#04x}` `{c['symbol']}`.")
    else:
        out.append(
            f"/// `{c['byte']:#04x}`, not in genie; raw bytes after the packet header."
        )
    out.append("#[binrw]")
    out.append("#[derive(Serialize, Debug, Clone, PartialEq)]")
    if gates:
        out.append("#[br(import(major: u16))]")
    out.append(f"pub struct {c['name']} {{")
    fields = c["fields"]
    fixed_read = "Self::fixed(major)" if gates else "Self::FIXED"
    # On write, the fixed part is shorter by the size of every absent gated field.
    fixed_write = "Self::FIXED" + "".join(
        f" - {f[1]}.map_or({type_size(f[2])}, |_| 0)" for f, _ in gates
    )
    assert fields[0][1] == "commp_id" and fields[0][0] == "0x01", c["name"]
    out.append("    pub commp_id: u8,")

    tail_field = None
    if c["tail"] != "None":
        tail_field = fields[-1]
        assert tail_field[0].endswith(".."), c["name"]
        fields = fields[:-1]

    if c["tail"] == "None":
        tail_len = "0"
        check = f"usize::from(size) + 4 == {fixed_read}"
    elif c["tail"] == "Words":
        tail_len = f"self_{tail_field[1]}.len() * 4"
        check = f"tail_len(size, {fixed_read}).is_some_and(|n| n % 4 == 0)"
    else:
        tail_len = f"self_{tail_field[1]}.len()"
        check = f"tail_len(size, {fixed_read}).is_some()"
    calc = f"packet_size({fixed_write}, {tail_len})"
    if tail_field:
        calc = calc.replace(f"self_{tail_field[1]}", tail_field[1])
    out.append("    #[br(temp, assert(" + check + "))]")
    out.append(f"    #[bw(try_calc = {calc})]")
    out.append("    size: u16,")

    offset = 4
    for doc, field, rust_type in fields[1:]:
        at = int(doc, 16)
        if at != offset:
            raise ValueError(
                f"{c['name']}.{field}: expected offset {offset:#x}, got {at:#x}"
            )
        if field.startswith("gap_"):
            # Bytes no game code reads; kept for the round trip, left out of JSON.
            out.append("    #[serde(skip_serializing)]")
        gate = GATES.get((c["name"], field))
        if rust_type in ENUMS:
            repr_type = ENUMS[rust_type][0]
            out.append(
                f"    #[br(map = |value: {repr_type}| {rust_type}::from(value))]"
            )
            out.append(
                f"    #[bw(map = |value: &{rust_type}| {repr_type}::from(*value))]"
            )
        if gate:
            out.append(f"    #[br(if({gate}))]")
            out.append(f"    pub {field}: Option<{rust_type}>,")
        else:
            out.append(f"    pub {field}: {rust_type},")
        offset += type_size(rust_type)
    if offset != c["fixed"]:
        raise ValueError(
            f"{c['name']}: fields end at {offset:#x}, fixed part is {c['fixed']:#x}"
        )

    if tail_field:
        _, field, rust_type = tail_field
        per_item = " / 4" if c["tail"] == "Words" else ""
        out.append(
            f"    #[br(count = tail_len(size, {fixed_read}).unwrap_or(0){per_item})]"
        )
        out.append(f"    pub {field}: {rust_type},")
    out.append("}")
    out.append("")
    out.append(f"impl {c['name']} {{")
    out.append(
        "    /// The length of the fixed part, including the 4-byte packet header."
    )
    out.append(f"    pub const FIXED: usize = {c['fixed']:#04x};")
    if gates:
        out.append("")
        out.append("    /// The length of the fixed part in save version `major`.")
        out.append("    pub fn fixed(major: u16) -> usize {")
        out.append(
            "        Self::FIXED"
            + "".join(
                f" - if {cond} {{ 0 }} else {{ {type_size(f[2])} }}"
                for f, cond in gates
            )
        )
        out.append("    }")
    out.append("")
    out.append("    /// The length of the whole packet.")
    out.append("    pub fn packet_len(&self) -> usize {")
    fixed_self = "Self::FIXED" + "".join(
        f" - self.{f[1]}.map_or({type_size(f[2])}, |_| 0)" for f, _ in gates
    )
    if c["tail"] == "None":
        out.append(f"        {fixed_self}")
    elif c["tail"] == "Words":
        out.append(f"        {fixed_self} + self.{tail_field[1]}.len() * 4")
    else:
        out.append(f"        {fixed_self} + self.{tail_field[1]}.len()")
    out.append("    }")
    out.append("}")
    return "\n".join(out)


def emit_enum(name):
    """A plain enum converted from and to its integer; fields read it with `map`."""
    repr_type, variants = ENUMS[name]
    out = ["#[derive(Serialize, Debug, Clone, Copy, PartialEq)]", f"pub enum {name} {{"]
    for _, variant in variants:
        out.append(f"    {variant},")
    out.append("    /// A value without a known name.")
    out.append(f"    Unknown({repr_type}),")
    out.append("}")
    out.append("")
    out.append(f"impl From<{repr_type}> for {name} {{")
    out.append(f"    fn from(value: {repr_type}) -> Self {{")
    out.append("        match value {")
    for value, variant in variants:
        out.append(f"            {value} => Self::{variant},")
    out.append("            value => Self::Unknown(value),")
    out.append("        }")
    out.append("    }")
    out.append("}")
    out.append("")
    out.append(f"impl From<{name}> for {repr_type} {{")
    out.append(f"    fn from(value: {name}) -> Self {{")
    out.append("        match value {")
    for value, variant in variants:
        out.append(f"            {name}::{variant} => {value},")
    out.append(f"            {name}::Unknown(value) => value,")
    out.append("        }")
    out.append("    }")
    out.append("}")
    return "\n".join(out)


def all_commands(source):
    """genie's layouts with overrides applied, plus EXTRA_COMMANDS, by command byte."""
    commands = parse(source)
    for byte, name in EXTRA_COMMANDS:
        assert all(c["byte"] != byte for c in commands), name
        commands.append(
            {
                "byte": byte,
                "symbol": None,
                "doc": "",
                "name": name,
                "fixed": 4,
                "tail": "Bytes",
                "fields": [("0x01", "commp_id", "u8"), ("0x04..", "data", "Vec<u8>")],
            }
        )
    commands.sort(key=lambda c: c["byte"])
    return commands


BT_TYPES = {
    "u8": "ubyte",
    "i8": "byte",
    "u16": "uint16",
    "i16": "int16",
    "u32": "uint32",
    "i32": "int32",
    "f32": "float",
}


def bt_field(rust_type, name):
    """A 010 Editor declaration for a fixed-part field."""
    m = re.fullmatch(r"\[u8; (\d+)\]", rust_type)
    if m:
        return f"ubyte {name}[{m.group(1)}];"
    if rust_type in ENUMS:
        return f"{rust_type} {name};"
    return f"{BT_TYPES[rust_type]} {name};"


def emit_bt(commands):
    """The command packets as an 010 Editor template include (patterns/aoe2commands.bt)."""
    out = [
        "// Generated by scripts/gen_commands.py --bt from genie-rec's de/command/generated.rs",
        "// (https://github.com/librematch/genie). Do not edit by hand.",
        "//",
        "// Fields that older save versions lack depend on VERSION_MAJOR, which the including",
        "// template defines (the chapter header holding the version is compressed).",
        "",
    ]
    for name, (repr_type, variants) in ENUMS.items():
        out.append(f"enum <{BT_TYPES[repr_type]}> {name} {{")
        out.extend(f"    {variant} = {value}," for value, variant in variants)
        out.append("};")
        out.append("")
    for c in commands:
        fields = c["fields"][1:]  # commp_id is in the packet header
        tail = None
        if c["tail"] != "None":
            tail, fields = fields[-1], fields[:-1]
        gates = [
            (f, GATES[(c["name"], f[1])]) for f in fields if (c["name"], f[1]) in GATES
        ]
        if not fields and not tail:
            continue
        out.append(f"// {c['byte']:#04x}")
        out.append(f"struct {c['name']} (uint16 size) {{")
        if tail:
            out.append(f"    local int fixed = {c['fixed']:#04x};")
            for f, cond in gates:
                out.append(
                    f"    if (!({cond.replace('major', 'VERSION_MAJOR')})) fixed -= {type_size(f[2])};"
                )
        for _, field, rust_type in fields:
            gate = GATES.get((c["name"], field))
            if gate:
                out.append(
                    f"    if ({gate.replace('major', 'VERSION_MAJOR')}) {bt_field(rust_type, field)}"
                )
            else:
                out.append(f"    {bt_field(rust_type, field)}")
        if tail:
            _, field, _ = tail
            if c["tail"] == "Words":
                out.append(
                    f"    if (size + 4 > fixed) int32 {field}[(size + 4 - fixed) / 4];"
                )
            else:
                out.append(
                    f"    if (size + 4 > fixed) ubyte {field}[size + 4 - fixed];"
                )
        out.append("};")
        out.append("")
    out.append("struct Command {")
    out.append("    ubyte command <format=hex>;")
    out.append("    ubyte commp_id;")
    out.append("    uint16 size;")
    out.append("    switch (command) {")
    for c in commands:
        fields = c["fields"][1:]
        if fields:
            out.append(
                f"        case {c['byte']:#04x}: {c['name']} {c['name'].lower()}(size); break;"
            )
        else:
            out.append(f"        case {c['byte']:#04x}: break; // {c['name']}")
    out.append("        default: if (size > 0) ubyte data[size]; break;")
    out.append("    }")
    out.append("};")
    return "\n".join(out)


def main():
    commands = all_commands(Path(sys.argv[1]).read_text())
    if sys.argv[2:] == ["--bt"]:
        print(emit_bt(commands))
        return
    print(
        "// Generated by scripts/gen_commands.py from genie-rec's de/command/generated.rs"
    )
    print("// (https://github.com/librematch/genie). Do not edit by hand.")
    print()
    print("use binrw::binrw;")
    print("use serde::Serialize;")
    print()
    print(
        "/// Bytes after the fixed part of a packet whose size field is `size`, if it fits."
    )
    print("fn tail_len(size: u16, fixed: usize) -> Option<usize> {")
    print("    (usize::from(size) + 4).checked_sub(fixed)")
    print("}")
    print()
    print("/// The size field of a packet with `tail` bytes after the fixed part.")
    print(
        "fn packet_size(fixed: usize, tail: usize) -> Result<u16, std::num::TryFromIntError> {"
    )
    print("    u16::try_from(fixed + tail - 4)")
    print("}")
    print()
    print("/// A command packet, the payload of an action operation.")
    print("#[binrw]")
    print("#[derive(Serialize, Debug, Clone, PartialEq)]")
    print("///")
    print(
        "/// Read with the command byte already consumed (`command`), so choosing a variant"
    )
    print("/// never needs to rewind the reader.")
    print("#[br(import(command: u8, major: u16))]")
    print("#[allow(clippy::large_enum_variant)]")
    print("pub enum Command {")
    for c in commands:
        print(f"    #[br(pre_assert(command == {c['byte']:#04x}))]")
        print(f"    #[bw(magic = {c['byte']:#04x}u8)]")
        if any((c["name"], f[1]) in GATES for f in c["fields"]):
            print(f"    {c['name']}(#[br(args(major))] {c['name']}),")
        else:
            print(f"    {c['name']}({c['name']}),")
    print(
        "    /// A command byte without a known layout, or a packet that does not fit its layout."
    )
    print("    Unknown(#[br(args(command))] UnknownCommand),")
    print("}")
    print()
    print("impl Command {")
    print("    /// The length of the whole packet.")
    print("    pub fn packet_len(&self) -> usize {")
    print("        match self {")
    for c in commands:
        print(f"            Self::{c['name']}(command) => command.packet_len(),")
    print("            Self::Unknown(command) => command.packet_len(),")
    print("        }")
    print("    }")
    print("}")
    print()
    print("/// A packet kept as raw bytes.")
    print("#[binrw]")
    print("#[derive(Serialize, Debug, Clone, PartialEq)]")
    print("#[br(import(command: u8))]")
    print("pub struct UnknownCommand {")
    print("    #[br(calc = command)]")
    print("    pub command: u8,")
    print("    pub commp_id: u8,")
    print("    #[br(temp)]")
    print("    #[bw(try_calc = u16::try_from(data.len()))]")
    print("    size: u16,")
    print("    #[br(count = size)]")
    print("    pub data: Vec<u8>,")
    print("}")
    print()
    print("impl UnknownCommand {")
    print("    /// The length of the whole packet.")
    print("    pub fn packet_len(&self) -> usize {")
    print("        4 + self.data.len()")
    print("    }")
    print("}")
    for name in ENUMS:
        print()
        print(emit_enum(name))
    for c in commands:
        print()
        print(emit_command(c))


if __name__ == "__main__":
    main()
