# AGENT.md

Notes for agents working on this repository. This fork (remote `origin`,
ZetaTwo/aoe2rec) deliberately diverges from upstream (remote `upstream`, aoe2ct/aoe2rec);
work happens on `main`.

## Goals

1. **Full round trip.** Every rec parses and writes back byte for byte (see
   [Round trip](#round-trip) for what that means for the compressed headers).
2. **Command reference.** Action (command) layouts follow genie:
   <https://github.com/librematch/genie/blob/main/crates/formats/genie-rec/src/de/command/generated.rs>
   (generated from build 158041's own command formatters). Use its names and offsets.
3. **No seeking.** No `seek_before`, `restore_position`, `pad_*`, `align_*`, `SeekFrom`
   or peeking ahead. If the parser needs to seek, the model of the format is wrong.
   Enforced: `Savegame::from_reader`, `write_to` and header (de)compression wrap the
   stream in `NoSeek`, which fails on any seek except to the current position. binrw
   rewinds after each failed variant of an enum with data, so such enums are read with
   the tag passed in and `#[br(pre_assert(tag == N))]` + `#[bw(magic = N)]` (a variant
   rejected before reading anything "rewinds" to where it is). Unit enums read their
   magic once; integer-valued enums with an `Unknown(n)` fallback use `map`.
   binrw also rewinds after every failed read; `NoSeek` refuses, and binrw then reports
   the seek. `without_rewinds` (`lib.rs`) undoes that at each parse entry point, so errors
   name the real cause (a bad magic, invalid UTF-8) and the field path.
4. **No magic constants.** A "magic" inside a struct is an unidentified value: read it as
   a field (`unknown*`, `#[serde(skip_serializing)]` is fine). Enum discriminants
   (operation type, command byte, subcommand) are not magics.
5. **API breaks are fine.** Do not go to lengths to keep compatibility with upstream.
6. **Prefer binrw features** (`count`, `temp` + `calc`/`try_calc`, `args`, `if`,
   `map`/`try_map`, `parse_with = until(..)`, enum `magic`) over hand-written
   parser/writer functions. Write a custom function only when binrw cannot express it.
7. **Keep `patterns/aoe2record.bt` (010 Editor) in sync** with every format change.
8. **Diagnostics are welcome.** Build scripts and `aoe2rec-tools` subcommands to check
   the corpus.

## Workflow

- Work in small steps; each step ends with the corpus fully parsing (and, once the
  round-trip check exists, not regressing in round-trip count).
- CI (`.github/workflows/ci.yaml`, stable Rust, Linux) must pass; run its steps before
  committing, ideally with stable (`rustup run stable ...`), whose clippy may be newer
  than nightly's:
  - rust: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked --
    -D warnings`, `cargo build --workspace --locked`, `cargo test --workspace --locked`
  - wasm: `cargo build -p aoe2rec-js --target wasm32-unknown-unknown --locked`,
    `wasm-pack test --node crates/aoe2rec-js` (`parseRec` on the repo recs in Node)
  - python (in `crates/aoe2rec-py`): `uvx ruff format --check python tests ../../scripts`,
    `uvx ruff check python tests ../../scripts`, `uv run --locked pytest`
  - dependencies: `cargo machete`, `cargo audit` (`chrono` is flagged unmaintained, a
    warning only)
- Stage files explicitly and check `git status` before committing; running the scripts
  creates `__pycache__/` (ignored).

## Tools and scripts

- `aoe2rec-tools check|roundtrip|commands <dirs|zips|files>`: parse, round-trip report
  (first differing header offset / operation per rec), and command decode stats (packets
  that fell back to `Command::Unknown`, by command byte and build).
- `aoe2rec-tools ints <dirs|zips|files>`: every 64-bit integer field of the model by
  path: range, how many values are above 2^53 (beyond JavaScript numbers), examples. Shows
  whether a u64 is a count, a timestamp or two 32-bit values. Directories are not read
  recursively: pass `corpus/*/`.
- `aoe2rec-tools json [--summary] <rec>`: a rec as JSON: the whole model (~30× the rec's
  size) or the match summary (`summary::MatchSummary`, fast). Replaces the former `aoe2js`
  CLI; the `aoe2js_api` HTTP server was removed with it.
- `aoe2rec-tools inflate <rec> <dir>`: each chapter's inflated header as
  `<dir>/<rec>.<chapter>.header`, for `patterns/aoe2header.bt` and byte dumps.
- `cargo run -p dump-layout -- [--sort] [--json] <files|dirs>`: the structs and enums of
  Rust layout files as text, one field per line (types, binrw attributes, genie's command
  offsets and `BYTE`/`FIXED`), parsed with `syn` and printed in one token style. Works on
  genie's files and ours alike. See "Following genie".
- `aoe2rec-tools edits <dirs|zips|files>`: applies the placeholder edits (`aoe2rec-edit`:
  civilizations, map, time, lobby ids, chat, length) to every one-chapter rec, writes it,
  reads it back and checks the civilizations, map, chat, outcome and operation times.
  2026-12-02: 13945 edited, the 6 that do not parse failed, 60 multi-chapter and 45 too
  short (under three checkpoints before the end) skipped; ~23 min on 16 threads.
- `scripts/recwalk.py`: Python operation/packet walker for ad-hoc diagnostics.
- `scripts/genie_diff.py <genie.json> <ours.json>`: the differences from genie's world
  layout that no documented kind explains (see "Following genie").
- `scripts/010/check.sh header|record <files>`: run a 010 template headless on files and
  check it read them cleanly (see "Testing the 010 templates").
- `scripts/check_counts.py <rec dirs>`: per command and save version, whether `num`
  matches the id count, for the layouts in `commands.rs` (read with `dump-layout --json`).
  A word tail absorbs 4-byte layout shifts, so this is how version differences show up.


### Testing the 010 templates

`scripts/010/check.sh header|record <files>...` runs a template headless on each file and
says whether it read cleanly: `header` takes inflated headers (`aoe2rec-tools inflate <rec>
<dir>`) and checks that `aoe2header.bt` reads to the end of the file; `record` takes recs,
sets `VERSION_MAJOR` from a `v<major>` file name prefix (else 68), and checks that every
chapter ends where the next starts and the last at the end marker. Both fail on `*ERROR` or
a warning in the output. Last run (2026-12-02): one corpus header and rec per save version
(63.0–68.9) and the 9-chapter test rec, all clean; a 63 rec read as 68 fails as it should.

010 Editor (`~/tools/010editor/010editor`, 16.0.2) is the user's GUI install: early runs
corrupted its config (lost license), reached the user's open instance and put popups on
their screen. `check.sh` handles most of this; the rules:

- Never run it in the sandbox (it rewrites its config there). The user has turned off the
  single-instance option (otherwise a running 010 receives the command) and the "large
  number of variables" popup (2026-12-02).
- `check.sh` copies `~/.config/SweetScape/010 Editor.ini` and
  `~/.local/share/SweetScape/010 Editor/010Editor160.cfg` and fails if they changed. Never
  write them, accept the EULA or enter a license.
- It runs under `env -u WAYLAND_DISPLAY QT_QPA_PLATFORM=xcb xvfb-run -a` with the real
  `HOME`: popups stay off the user's display and the license is the user's. A private
  `HOME` shows the License Agreement dialog instead. A popup on the hidden display blocks
  until `timeout`; to see it, pass `-s "-screen 0 1024x768x24 -fbdir <dir>"`, copy
  `<dir>/Xvfb_screen0` while 010 runs (it is removed on exit) and convert the XWD to PNG.
- Command: from the script's directory (the script name must be relative),
  `010editor <input> "-script:run.1sc:(<template.bt>,<out.txt>)" -noui`, under `timeout`.
  No `-exit`: it exits before the script runs. Without `-nowarnings` the output has 010's
  runtime warnings (`check.sh` ignores only "Empty structure": empty per-player lists).
- The scripts (`scripts/010/*.1sc`) run the template, print the coverage and save the output
  pane (`OutputPaneSave`). Template errors do not stop the script. `Warning()` goes to the
  status bar only, so the templates also `Printf("WARNING: ...")`.
- A crash in 0.5 s with no output (exit 139, or 0 under `timeout`) is a template that does
  not compile: 010 crashed on a field named `int` (a type keyword; now `int_`). Bisect by
  cutting the template at top-level items.
- Use `<optimize=true>` for arrays of fixed-size structs (only `VER`/`BUILD` conditions and
  constant lengths): far fewer variables.

## Following genie

`commands.rs` (with `patterns/aoe2commands.bt`) and `world/` started as one-time ports of
genie (commit `c3672cd`) and are maintained by hand; nothing is generated. To take over
what a newer genie (a new game build) changes, diff genie's old and new layouts and apply
the differences by hand:

```sh
# genie's commands (genie-rec) and world (genie-save) at one commit, outside the repo:
get() { gh api -H 'Accept: application/vnd.github.raw' \
  "repos/librematch/genie/contents/crates/formats/$1?ref=$2"; }
get genie-rec/src/de/command/generated.rs c3672cd9c911f5f89ba089c46d12129979926c6c > old/commands.rs
get genie-rec/src/de/command/generated.rs <new commit> > new/commands.rs
cargo run -q -p dump-layout -- old/commands.rs > old.txt
cargo run -q -p dump-layout -- new/commands.rs > new.txt
diff old.txt new.txt
```

The same goes for `genie-save/src/generated/world.rs`, and for the operations in
`genie-rec/src/de/body.rs` (hand-written there, compare by reading: `Pregame`,
`Checkpoint`, `TriggerSync`; ours differ only in reading the checkpoint's zero marker as
operation type 0).

Deliberate differences from genie (a type, a reading) carry a doc paragraph starting
`aoe2rec:` on the field, variant or item; `dump-layout` prints it as a trailing
`// aoe2rec: ...`, so in a diff against genie every intended difference shows its reason
and anything without one is unexplained. Version gates (`if(ver >= SAVE_xx)`) and
`unknown_before_*` fields explain themselves and need no note. `scripts/genie_diff.py`
does that sorting: given both layouts as `dump-layout --json`, it counts each documented
kind of difference (gates, `unknown_*` fields, genie's magics and asserts read as fields,
`ver`/`build` passed down, notes) and lists the rest; it exits with 1 if anything is
unexplained (0 since 2026-12-02):

```sh
cargo run -q -p dump-layout -- --json new/world.rs > genie.json
cargo run -q -p dump-layout -- --json crates/aoe2rec/src/world > ours.json
python3 scripts/genie_diff.py genie.json ours.json
```

`--sort` compares genie's `world.rs` with our `world/` modules (different item order);
`dump-layout <genie file>` against `dump-layout crates/aoe2rec/src/commands.rs` shows our
own changes to a layout (version gates, renames, magics turned into fields). genie is
AGPL-3.0/GPL-3.0; do not vendor its files here. This repo is MIT OR Apache-2.0. The ported
layouts are a small excerpt from genie's reverse engineering of the game; whether its GPL
can even apply to them is open, and the use is being discussed with genie's author
(2026-12). Until then they are treated as fine to use here.

## Corpus

- Real recs: `gs://aoe2-tournament-replays/<tournament>/*.zip` (13 folders, ~4600
  archives, builds from 2024-11 to 2026-11). Fetch a spread, e.g. 10 per folder.
- Fake recs (from aoe2-replay-packer) lack the end marker `CE A4 59 B1 05 DB 7B 43`:
  some end in `DUMMYREC`, some are zero-padded. Skip them. G1a/G1b may be duplicates.
- Also test the two recs in `crates/aoe2rec/` (64.3 single chapter; 9 chapters).
- `cargo run --release --bin aoe2rec-tools -- check <dirs|zips|files>` parses in
  parallel and reports failures; it skips recs without the end marker.

## Format

- File: chapters. Each chapter: `u32 header_end` (absolute), `u32 next_chapter`
  (absolute, 0 for the last), raw-deflate header up to `header_end`, then operations up
  to `next_chapter`; the last chapter's operations end with the end marker.
- Operation: `u32 type`, then
  - 0 Checkpoint: 8 lanes × `[u32; 11]` (one per lobby slot), `u32 world_time` (absolute);
    directly after every 500th sync (`checksum_interval`). genie reads the type word as a
    zero marker after the sync. Until 2026-12-02 it was read as `u32` + 8 × `[u32; 11]`,
    one word off.
  - 1 Action: `u32 length`, command packet (`length` bytes), `u32 world_time`
  - 2 Sync: `u32 time_increment`
  - 3 Viewlock: `f32 x, f32 y, u32 player_id`
  - 4 Chat: `i32 channel` (-1 in every rec), `u32 length`, JSON text (`player`, `channel`, `message`,
    `tauntNumber`, `messageAGP`, from 64 `destinationMap`). UTF-8, except that before 68
    a message rewritten by the profanity filter can be Windows-1252 (4 of 270000 in the
    corpus, all censored, 63.0 and 67.2; censored non-ASCII messages in 68.0 are UTF-8).
    No flag marks it: `ChatText` keeps the bytes and decodes with a fallback before 68.
  - 5 PreGame: 7 × `u32`, only as the rec's first operation (once per file, not per
    chapter; always `checksum_interval` 500). Any later type 5 is 8 bytes, `TriggerSync`
    (`i32 condition`, -1 or the condition's index in the trigger; `i32 trigger`): the
    outcome of a trigger condition the replay cannot recompute (AI signal, object
    visible), in the first tick of each second. Only in the three single-player campaign
    recs (63.0) in the corpus. genie-rec has the same rule and names.
  - 6 PostGame: `u32 game_length, u32, u32, u32 count`, `count` leaderboards
    (`u32 id, [u8; 2], u32 n, n × (i32 player, i32 rank, i32 elo)`), `[u32; 4]`
  - end marker: 8 bytes, no type word.
- Command packet (genie): `u8 command`, `u8 player`, `u16 size` (= packet length − 4),
  a fixed part, then a tail: nothing, `i32` words, or raw bytes. Game (0x67) packets are
  20 bytes with a subcommand byte at offset 4.
- More notes: `../aoe2-replay-compressor/AGENT.md` ("Replay format").

## World layout (`crates/aoe2rec/src/world/`)

- A one-time port (2026-11-30) of genie-save's `src/generated/world.rs` and
  `src/layout_shapes.rs` (`shapes.rs`; genie commit `c3672cd`, GPL-3.0): the whole chapter
  header (file header, world, map, players, objects) as binrw structs, generated from build
  158041's load code. Maintained by hand since, split by topic: `header` (file header, game
  options), `base` (`BaseWorld`, `World`), `player`, `tech`, `history`, `definitions` and
  `own_definitions` (unit definitions), `objects`, `actions`, `unit_ai`, `sprites`, `map`,
  `scenario`, `groups`, `triggers`, `ai*` and `xs`. Items keep genie's order within a file,
  and its expressions as written (hence the lint allows in `mod.rs`), so dumps compare
  cleanly; `SAVE_xx` constants are in `mod.rs`.
- As ported it reads every 66.6 header in the corpus (genie's own build). Changes so far:
  - Build-specific `assert`s (sub-structure versions such as `1122.0`) removed (goal 4).
  - Version gates for other saves, as `#[br(if(ver >= SAVE_xx))] field: Option<T>`, with
    `SAVE_xx` constants (16.16, the `ver` genie's gates compare). Found by comparing with
    aoe2rec's own header model, which already parses the start of every version, and by
    dumping bytes (see the civ name in `WorldPlayerBase`).
  - Its 89 `#[brw(magic)]` fields are explicit byte fields (`unknown_before_<field>`, or
    the `()` marker itself as `[u8; N]`). They had temporary asserts while the layout was
    adapted; those were removed once every corpus version read (goal 4). Their values are
    kept as data, so a new version that misaligns now fails later than at the marker.
  - Its manual `Default` impls encode 158041's constants; keep them in sync when adding
    fields (`scripts/add_field.py` does).
- `Savegame` parses every chapter header with it (`Chapter::header`, a `world::Save`);
  `Save` has the version, game string and lobby players.
- The 010 template `patterns/aoe2header.bt` mirrors it (a one-time port, 2026-12-01; keep
  in sync; tested in 010 Editor, see "Testing the 010 templates").
- Workflow: `aoe2rec-tools world <recs> | scripts/world_summary.py` lists, per save
  version, how many chapter headers parse and write back, and the innermost field where
  the rest fail. It locates chapters by the file's offsets, so it also works when
  `Savegame` does not parse. `scripts/add_field.py` inserts a gated field (and its
  `Default` entry).
- Finding a version difference: with `-v`, take a failing rec and the error's offset (binrw
  reports the position after the failing read); dump the inflated header's bytes there
  and compare with a 66.6 rec at the same structure. To see where each field starts,
  temporarily add `#[br(dbg)]` to the fields in question and parse one header from a
  scratch example (prints `offset 0x… field = value`); remove it again.
- Found so far: 67 adds a civ name string instead of `civ_id` (`WorldPlayerBase`) and two
  strings after the save name; 68 adds a byte per `WorldPlayerEntry1` and makes
  `TechTree.number_units` a u16; 68.9 adds a third string per `TechPlayerTree`.
- 67 appends 15 bytes to `UnitAiModule` (a byte, two f32 that look like a position, six
  zero bytes in the corpus; position within the struct inferred from zero runs, so
  check field values once more data parses) and one byte at the end of `World`.
- Before 66.6, `BaseScenarioEntry2` has u32 civilization and architecture instead of strings.
- Before 66: no civilization lists at the end of `GameOptions`; `TechPlayerTree` has 5 more
  bytes before `allow_multiple_research` and no locations/research building; 63 also has no
  `effect_override`. Unit definitions before 66: 4 bytes after
  `RgeMasterStaticObject.read_temp_5`; no sounds/levels/damage sprites before the name; no
  trail fields; no action sounds or run pattern; no weapon offsets; no train location list
  (2 unknown bytes before `volley_fire_amount`, 3 after `hero_flag`); combat definitions end
  after `special_sprite_id`, building definitions after `on_build_make_tile`.
  Objects before 66: no `curr_damage_percent`/`damaged_lately_timer`, no caption (ends after
  `caption_id`), buildings have no researched techs list. The trigger system has no
  `objectives_updated` (trigger version 4.1), and the world has no `water_def_index`.
  Own definitions before 66: an i32 after `help_page_id` (a string id), 5 bytes instead of
  the train location list. Tasks have no `enablement_resource_id`; production queue entries
  and make-object actions have no `train_time`/`button_location_id`; the static object's
  `attributes_size` u16 is not followed by entries.
- 63 (trigger version 3.9), compared with 64.3. Several placements are inside zero runs and
  marked "assumed" in the doc comments:
  - Unit definitions: no override description, no `object_task_flags` (assumed), no
    `friendly_fire_damage`/`interrupt_frame`/`temp_fight_sprite` (8 bytes, assumed; the same
    in own definitions), one fewer -1 sprite id in own tribe combat definitions (assumed).
  - Objects: one of the four flags before the pasture ids is missing; `select_object_flag`
    assumed (the third flag is 0 in 2318 of 2319 objects, like `temp_unit_group_removal`).
    No trigger flags, previous master, transform/ability timers; no charge attack fields
    (`hit_something_valid_for_charge_attack`, `is_charge_projectile`; missiles show only one
    u8 between `attack_count` and `max_range`). No `skip_volley_attack`; buildings have no
    available units list; attack actions end after `last_target_position`.
  - Trigger system: no decisions or attacked objects lists. It has `objectives_updated`
    (like 66+) but no `is_legacy_execution_order`, and triggers have no `mute_objectives`:
    found from the three 63.0 recs with triggers (2026-12-02). In recs without triggers the
    first two cancel out (the zeros in between read either way), so the earlier gates had
    them the wrong way round. 64 (trigger version 4.1) is unconfirmed: no 64 rec in the
    corpus has triggers. Their operations also hold type-5 `TriggerSync`s (see "Format").
- 61.5 and 62.0 have no `allowed_civs_option`/`antiquity_mode` at the end of `GameOptions`
  (the save name's signature follows `is_event_scenario`). That is as far as they go: 62.0
  then fails in gaia's unit definitions, 61.5 in a player's `WorldPlayerBase`; 60.1 fails
  earlier, in `GameOptions.custom_scenario_or_campaign_file`.
- 68.9 (unit definitions): 44 bytes after `RgeMasterStaticObject.name`, 5 after
  `RgeMasterMovingObject.obj_trail_spacing`, 1 after `RgeMasterActionObject.run_pattern`,
  19 at the end of `TribeMasterCombatObject`, 52 at the end of `TribeMasterBuildingObject`;
  8 before and 4 after `WorldPlayer.end_marker`, 1 after
  the `ActiveSpriteList` entries (not in `RgeStaticObject`: kind-10 objects without a sprite
  list do not have it), 4 before `RgeMovingObject.last_move_time_value`, 8 after
  `RgeCombatObject.processed_kill`.
  `scratchpad`-style helpers used: trace both versions with `#[br(dbg)]`, align the traces
  by field name, and dump the bytes where the offset delta changes.
- 68 drops `movement_wait_state`, `timer` and `default_wait_time` from `RgeActionMoveTo`
  (compared with the same kind-10/kind-1 actions in a 67.2 mid-game chapter).
- 68 (or 67) adds 8 bytes at the end of `TribeTacticalAiState`, before its end marker
  (found 2026-12-02 from `Ozz_vs_raudius_G3`, a single-player game: the only header in the
  corpus with a tactical AI module from 66.3 on; the 27 others are 63.0/64.3). All zero,
  so the position is assumed; gated on 68, the version seen. The rec had failed in the
  next field, the computer player's `BxsRuntime.name`.
- 68 adds 8 bytes after `RgeActionObject.speedup_value`, before the action list (game-start
  objects only show zeros between there and `capture_flag`; a moving unit in a later chapter
  pins it), and a byte after `TribeCombatObject.skip_volley_attack`.
- 67 appends an i32 to `RgeActionMissile` (the firing unit's id in the corpus). Found from
  two projectiles in different chapters, one with and one without a flying action; an
  earlier guess (2 bytes before the missile fields) fit only the one with the action.
- 67 adds a byte after `RgeMasterMovingObject.obj_trail_options` (found by byte-diffing the
  same unit definition, `string_id` 21090, in a 66.6 and a 67.2 header with difflib).
- Build 188329 adds 8 bytes after `BxsRuntime.debug_code` (`01 01 01 00 00 00 00 01`); the
  earlier 68.9 build 185872 does not, and both write runtime version 3, so the gate is on
  the build: `World` and the structs down to every `BxsRuntime` import `build` next to
  `ver` (`BUILD_xx` constants in `mod.rs`). Every 188329 rec in the corpus has an XS
  script, so the bytes could also belong to `World` after the runtime; a 188329 rec
  without XS settles it.
- genie reads `GameOptions.game_speed` as a u32; it is an f32 (1.69).
- `GameOptions.game_id`/`game_session_id` are GUIDs stored Windows-style (first three fields
  little-endian): read so, they are version 4 UUIDs (`Uuid::from_bytes_le`).
- 64-bit fields (2026-12-01, `aoe2rec-tools ints` over the corpus): genie reads several
  8-byte values as u64 that hold something else, and serde-wasm-bindgen rejects integers
  above 2^53, so `parseRec` failed in JS on every rec. Now: UMV words and the AI
  `unnamed_at_0x140b4f5a7/633` are two i32 (tile offsets; map coordinates), the unified
  visibility map two u32 masks per tile, `rl_profile_id` (-1 for an empty slot),
  `time_of_save` (Unix seconds) and the AI `unnamed_at_0x140b502e8/50326` (always -1) i64.
  Still u64, all small: `size_t` counts, `match_kind` (0–20), the workshop id
  (`PublishedFileId_t`). `equipped_skins` (i64) is always empty.
- The old header model's names map onto genie's: `color_id` is
  `PlayerInfo.scenario_player_index`, `civ_id` is
  `civilization_choice.specific_civilization_id`, the players are the first
  `num_players_excluding_gaia` of the 8 `player_info` slots, `rms_strings` were the three
  custom file paths. The bindings keep the old names for these.
- Serialization: every struct derives `Serialize` (strings as text, `Positioned` as its
  value, `unknown_before_*` skipped). A full dump is large (160 MB of JSON for a 5 MB rec:
  unit definitions, objects, map); match summaries use `summary::MatchSummary` instead.

## Round trip

- Operations and the *inflated* chapter header must round-trip byte for byte.
- The deflate stream itself cannot be reproduced byte for byte by re-compressing (the
  compressor project needs preflate for that). Writing re-compresses the header and
  recomputes `header_end` / `next_chapter`. The file stays valid; the check compares
  inflated headers and operation bytes.

## Plan

1. Round-trip diagnostic: `aoe2rec-tools roundtrip` writes each parsed rec back and
   reports, per section (each chapter header, operations), whether it matches and the
   first differing offset, plus a corpus summary.
2. Operations: make every operation writable (magics on both read and write, computed
   lengths with `temp` + `calc`), reaching a full operation round trip.
3. Commands: replace `ActionData` with genie's layouts (consider generating the binrw
   enum from genie's `generated.rs` with a script); every packet decodes into fixed fields +
   tail and writes back exactly.
4. Header: model the whole chapter header (done with the world layout, which replaced
   the hand-written `RecHeader`).
5. Chapter framing on write: compress headers, compute `header_end`/`next_chapter`.
6. Removed `minimal.rs`. Instead: small parsers for specific purposes and performance
   (e.g. only what a match result needs), on top of the full model.
7. Throughout: update the 010 templates, bindings (JS, Python) and tests.

## Status

- Done: forward operation parsing, Checksum op, exact-length actions, magics → unknown
  fields in `GameSettings`/`PlayerInit`/`DeString`, `aoe2rec-tools check`.
- Done: step 1 (`aoe2rec-tools roundtrip`). Baseline: 0/395 round-trip; operations fail at
  the first op (Pregame) in every rec, headers mostly at offset 0xc.
- Done: step 2. All 395 corpus recs round-trip their operations. Pregame flags are u32
  (`reveal_map` is 2 in a third of the corpus); version-gated fields are `Option`.
- Done: step 3. Commands were generated once from genie (`Command` enum, one struct per
  command, `Unknown` fallback) and are maintained by hand since. No packet in the corpus
  falls back to `Unknown`; operations still round-trip in all 395 recs. Version gates:
  `Unload.field_0x18`, `MultiQueue.button_location_id` (both from 66),
  `TransformObjects.field_0x08` (from 64). Open: `Patrol.num` (see "Future work").
  Differences from genie: `TransformObjects` (genie's layout does not fit the corpus),
  names from the old hand-written actions for genie placeholders only (genie's real names
  such as `tid`, `num`, `ids` stay), `GameSubcommand` and `OrderType` enums with an
  `Unknown(n)` fallback. 0x0f/0x35/0xff, which genie lacks, were kept as raw bytes
  (upstream's placeholders `Spec`, `AiCommand`, `Achievements`) until 2026-12-02; none
  occurs in the corpus, so they were removed and would now fall back to `Unknown`.
- Step 4, first part (since replaced): the hand-written `RecHeader` modeled the start of
  the header and kept the rest as raw bytes; with it all 395 corpus recs round-tripped.
- Done: step 5. `Savegame::to_bytes`/`write_to` write whole files; `write_chapters` (the
  one custom writer: offsets need the compressed header and operation sizes, which binrw
  can only get by seeking back) re-compresses headers and recomputes chapter offsets.
  `aoe2rec-tools roundtrip` also writes each rec, reads it back and compares headers and
  operations per chapter: all 395 pass. `it_writes_recs_back` covers the repo recs.
- Done: no seeking, enforced with `NoSeek` (see goal 3). `AIConfig` is a flag plus
  `Option<AIInfo>`; operations and commands dispatch on a pre-read tag; all 395 recs
  still round-trip.
- Done: the 010 template matches the Rust operation model and includes the
  command packets (`patterns/aoe2commands.bt`, `VERSION_MAJOR` selects version-gated
  fields). Reads one rec per save version in 010 Editor (`scripts/010/check.sh record`).
- Done: step 4. `Savegame` parses chapter headers with the world layout; `RecHeader` (the
  hand-written model with a raw `rest`), `minimal.rs` and the ImHex patterns are gone
  (new ImHex patterns can be derived from the 010 templates if needed). Parse time is
  unchanged (operations dominate), memory is up by a third for multi-chapter recs. Corpus
  (2026-12-01, 1055 recs with an end marker, 63.0–68.9): all parse and round-trip, every
  chapter header reads and writes back.
- Done: `patterns/aoe2header.bt`, the inflated chapter header for 010 Editor, and
  `aoe2rec-tools inflate` to produce its input. Reads one header per save version in 010
  Editor (`scripts/010/check.sh header`).
- Done: `summary::MatchSummary`, the match result read without the full model: the first
  header up to the recording player (the AI scripts before it when there are AI players),
  the other headers skipped uninflated, and from the operations only time, chat,
  resignations, action counts and the PostGame leaderboard. 11× (one chapter) to 24×
  (nine chapters) faster than a full parse (`cargo bench --bench parse`).
- Done: the Python and JS bindings share one API: `parse_rec_summary`/`parseRecSummary`
  (the summary classes, defined once in `summary.rs` and exposed through the `python` and
  `js` features: `pyclass(get_all)` / `wasm_bindgen(getter_with_clone)`, plus `to_dict()` /
  `toJSON()` in `bindings.rs`) and `parse_rec`/`parseRec` (the full model as plain data).
  Python stubs come from PyO3's `experimental-inspect` (`maturin build --generate-stubs`),
  TypeScript from wasm-bindgen. Keep the two bindings in step. (The digest and Python's
  mgz-style `RecSummary` were removed: two views of the same data.)
- Full corpus (2026-12-01, the whole bucket: 4570 archives, 14056 recs with an end marker,
  14194 chapter headers): every rec that parses round-trips; 9 headers do not read (see
  "Future work"), and two archives are broken (truncated; PPMd compression). Four more
  recs failed on Windows-1252 chat until 2026-12-02 (see "Format"). Since 2026-12-02 (63.0
  triggers and `TriggerSync`): 14049 of 14056 recs round-trip; the 5 others are the
  headers in "Future work". With the 68.0 tactical AI fix: 14050.

## Future work

- More purpose-specific parsers (see step 6) where the full model is too slow.
- Build profiles. Done (2026-12-01): release is `opt-level = 3`, `lto = "thin"`,
  `codegen-units = 1` (was `"s"`). Measured on the 68.9 set (`corpus/bench/68.9-50`): 3
  instead of "s" makes the full parse ~30% faster; one codegen unit makes the summary ~15×
  faster (0.8 against 11–14 ms); fat LTO is no faster than thin and takes the clean
  workspace build from ~65 s to 190 s.
  Wasm uses the same profile (`wasm-pack build --release`, wasm-pack 0.15.1, which fetches
  wasm-bindgen and wasm-opt itself). After wasm-opt, in Node 26, 50 recs of 68.9:
  | opt-level | `.wasm` | gzip -9 | `parseRecSummary` | `parseRec` (20 recs) |
  | --- | ---: | ---: | ---: | ---: |
  | 3 | 3.52 MB | 799 KB | 13.5 ms | 610–640 ms |
  | "s" | 3.28 MB | 698 KB | 16 ms | 690–725 ms |
  | "z" | 3.16 MB | 617 KB | 604 ms | – |
  So 3 for wasm too; no separate wasm profile: wasm32 already aborts on panic, release
  has no debug info, and wasm-bindgen strips the rest. The `parseRec` column was measured
  with 64-bit integers as BigInt, before the 64-bit fields were retyped.
  - Done (2026-12-02): `[profile.dev.package."*"] opt-level = 2`. `cargo test --workspace`
    (built) takes 8.3 s instead of 22.6 s, `rec_test` 9.3 instead of 24 s; rebuilding after
    touching a world file is unchanged (3.6 against 4.1–4.5 s). The inflate (miniz_oxide)
    and binrw's runtime are dependencies, so they are optimized.
  Not for native release: `panic = "abort"` (PyO3 needs unwinding).
- End-of-game statistics: DE recs have none. No 0xff (`Achievements`, the AoC/UserPatch
  packet) in the corpus; the only end-of-game data is the `PostGame` operation (game
  length, leaderboards). Its unknowns are nearly constant (`unknown1` 4, `unknown2` 1,
  `unknown3` (38, 2, 2, 1), once (120, 2, 2, 1) in 190 bench recs).
- Make the model unable to write a broken file (proposal, 2026-12-02). Writing back what
  was read is exact, but a `Save` built or edited in code can disagree with its own counts:
  - Done (2026-12-02): fixed counts (`count = N`, 52 world-layout fields). Up to 32 they
    are arrays `[T; N]` (40; serde and `Default` stop at 32, and longer arrays would be built
    on the stack while reading); a gated one is `Option<[T; N]>`, so nothing is written
    where the version has none (`sound_event_event_id`). The 12 longer ones stay `Vec`s with
    `#[bw(assert(field.len() == N))]`. `genie_diff.py` counts both as known kinds. The fixed
    text buffers `player_name` (256) and `game_version` (8) serialize as the text before the
    first NUL (`buffer_text`).
  - Done (2026-12-02): counts read from a field (`count = n`). Where the count field does
    nothing else it is `#[br(temp)]` + `#[bw(try_calc = ...)]`, computed from the list on
    write and gone from the public structs (207): 172 plain ones; 12 lists read only
    `if(n > 0)` became plain `Vec`s (an empty list reads the same; `genie_diff.py`: "genie's
    if(count > 0) on a list dropped"), with `AiStdString.text`; 20 lists whose count is
    gated (`ver >= SAVE_66`, BXS `version > 1`) take the count's gate as `Option<Vec>`, and
    the count is computed from it, so writing needs no version; `AiList.rules` and
    `AiGroupTable.groups` (gated on `in_use`) write 0 when absent. The other 60 lists, whose
    count is shared (several lists, a nested struct's args) or not a plain length (`n + 1`
    strings, `rule[13]`, the nonzero `enabled` flags), assert their length on write
    (`RgeStaticObject.attributes`: empty or `attributes_size`, as `ver` is not known when
    writing). The full corpus still round-trips (14050): no computed count was negative
    and no assert fires. `it_writes_edited_recs_only_when_consistent` covers both kinds.
  - Counts passed to a child through `import` args (24 lists), which writing did not see.
    Done (2026-12-02) where the count is a field of the parent (10 lists: map rows and zone
    maps, `opponent_attitude`, the AI information rows and lists, visible resource lists,
    disabled techs/units/buildings): the parent asserts its entries' lengths on write.
    Done (2026-12-02) for the 14 lists counted by `num_players`, which comes from
    `BaseWorld` through the players, objects and actions: the 50 structs that import it on
    read also take it on write (`#[bw(import(num_players: usize))]`, 101 fields pass it with
    `#[bw(args(...))]`), and the lists assert `len() == num_players`. Only `num_players` is
    passed on write; `genie_diff.py` treats it like `ver`/`build`.
  - Done (2026-12-02): the `n + 1` strings (`BxsSymbol.symbol`, `XsFileEntry.filename`/
    `source`, `AiRule.buffer`: a length, then that many bytes and a NUL) are the shapes
    `NulString8`/`NulString32`/`NulStringI32` (`shapes.rs`): the text without the NUL, the
    length computed on write, serialized as text. The NUL is asserted on read (every one in
    the corpus is 0). genie's length fields are folded in (an `aoe2rec:` note names them;
    `genie_diff.py` accepts a genie-only field that a note names).
  - Done (2026-12-02): a gated `Option` is checked against its gate on write
    (`#[bw(assert(field.is_some() == (gate)))]`, 335 fields). The read parameters the gates
    use (`ver`, `build`, ...) are passed on write like `num_players` (99 structs take
    `#[bw(import(...))]`, 184 fields pass `#[bw(args(...))]`). Gates on per-entry args
    (`args_iter`: `AiRule.buffer`, `AiGroupTable.groups`) are asserted by `AiExpertEngine`;
    `genie_diff.py` counts the asserts as "gate checked on write". Corpus unchanged (14050).
- Done (2026-12-02): the 010 templates tested in 010 Editor, both on every save version
  (see "Testing the 010 templates"). `aoe2record.bt` did not compile (a field named `int`).
- Replay packer (`../aoe2-replay-packer`, agreed 2026-12-02; after the 010 work, the rest
  of CI on the new commits, and pushing). Placeholders are only seen by parsers and
  previews (Capture Age etc.), never opened in the game.
  Status (2026-12-02): steps 1-4 done on the packer's branch `aoe2rec-fork` (79211a5,
  2ae7d94; not pushed). Open: push aoe2rec (the push was not permitted unattended), then
  make `aoe2rec`/`aoe2rec-edit` git dependencies of `wasm/` (now paths to `../aoe2rec`, so
  the packer's CI cannot build yet); drop `aoe2rec-js` from the packer's `package.json`
  once its lockfile can be re-resolved (pnpm's release-age policy rejects
  `@vitest/coverage-v8` 5.1.0 for now, so the wasm package is imported through a Vite/TS
  alias instead of a dependency); try it in a browser.
  1. A Rust crate in the packer (`wasm/`, wasm-pack `--target bundler`) depending on
     `aoe2rec` by git rev. It
     exports `parseRecSummary` (a wrapper) and replaces the npm `aoe2rec-js` (upstream's
     `SavegameSummary`); the packer moves to `MatchSummary` (`played_at`,
     `settings.resolved_map`/`random_map_file`, `players[]` + `teams[].players`,
     `number`/`civ`/`color`/`team`/`resign_time`). CI gets Rust, wasm32 and wasm-pack.
  2. Done (2026-12-02): `crates/aoe2rec-edit`, the generic edits of a `Savegame`: set the map (selected/resolved, map file, seed), a player's civ
     (game options, and the civ lists from 66), lobby game/session ids and the played-at
     time; drop chat; remove or repeat a block of middle operations to reach a target size
     (operations are not compressed), keeping the start and the end (resignations,
     `PostGame`, end marker) and recomputing `Checkpoint.world_time` and the actions'
     `world_time`. Randomness from a seed passed in. Facts it relies on (corpus,
     2026-12-02): the checkpoint interval is always 500 syncs; checkpoint and action
     `world_time` and `PostGame.game_length` are the running sum of syncs (plus a constant
     offset in a restored game); civilization names by id (`civs.rs`, all 56 seen, from
     67 the world player saves the name). Resizing removes or repeats whole stretches from
     one checkpoint to the next, keeping the start and everything from the first
     resignation. The edits change what parsers read (options, world player civ); the
     world (terrain, units, tech trees) stays the base game's. `Operation`, `Chapter`,
     `Savegame` and the leaderboard types derive `Clone`/`PartialEq` for this.
  3. The packer's `makePlaceholder(base, options)` uses it: a single-chapter base replay of
     the set; the unplayed maps and civs of the drafts, else random ones from the map pool
     and civ list; a played-at time after the set's last game; the target size from the
     set's replay sizes. The base's outcome stays. A trailer after the end marker still
     marks it as a dummy (aoe2rec ignores bytes after the end marker, checked with the
     current `0xaa` padding + length + `DUMMYREC`; `aoe2rec-tools check`/`roundtrip` skip
     such files as "no end marker"). Replaces `padBlob`'s random padding, which stays as the
     fallback: if the edited placeholder cannot be made (the base does not parse, an edit
     or the write fails), the packer pads a base replay as before.
  4. Tests: here, edits round-trip and read back (civ, map, ids, no chat, size near the
     target, checkpoint times); in the packer, the zipped placeholders parse as normal
     games.
- Headers that do not read (full corpus): 60.1, 61.5 and 62.0 (one each; the layout starts
  at 63; see the 61.5/62.0 note under "World layout"); 68.9 in `TribeCombatObjectEntry1`
  (1, the restored game `Joltzjoltz_vs_Levi_G4b`). That one is not truncated (the deflate stream ends cleanly):
  object 0xa8d has a kind-3 action of 6 bytes (`00 00 4d e3 04 40`) where an
  `RgeActionEnter` belongs, directly followed by a complete gather action. No other header
  in the corpus has such an action (kind-3 actions with a full `RgeAction` occur in every
  version), so it is left unmodeled.
- With more data: `Patrol.num` is 1–2 below the id count in ~20 of 8000 packets in all
  versions (data or a layout difference?); the 63 placements marked "assumed" in the world
  layout docs; where the build 188329 `BxsRuntime` bytes belong (above).
