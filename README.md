# aoe2rec

A Rust library for reading and writing Age of Empires 2 recorded game files.

## Usage

Add this to your `Cargo.toml`:

```toml
[dependencies]
aoe2rec = "0.1"
```

## Example

```rust
use aoe2rec::summary::MatchSummary;
use aoe2rec::Savegame;

let data = std::fs::read("game.aoe2record")?;
// The match result, without the full model (fast).
let summary = MatchSummary::from_slice(&data)?;
for player in &summary.players {
    println!("{} ({}): {:?}", player.name, player.civ, player.resign_time);
}
// Everything: every chapter header (lobby, map, players, objects) and operation; writes
// back byte for byte.
let savegame = Savegame::from_slice(&data)?;
let rewritten = savegame.to_bytes()?;
```

## Python and JavaScript

`aoe2rec-py` and `aoe2rec-js` have the same API, named in each language's style:

| Python | JavaScript | Returns |
| --- | --- | --- |
| `parse_rec_summary(data)` | `parseRecSummary(data)` | `MatchSummary`: settings, lobby, players, teams, chat |
| `parse_rec(data)` | `parseRec(data)` | the whole rec as dicts / plain objects (large) |

The summary classes (`MatchSummary`, `Settings`, `Lobby`, `Player`, `Team`, `Chat`) are
defined once in Rust (`aoe2rec::summary`) and have `to_dict()` (Python) / `toJSON()` (JS).
Python wheels built with `maturin build --generate-stubs` include type stubs; wasm-bindgen
generates the TypeScript definitions.

```python
from aoe2rec_py import parse_rec_summary

summary = parse_rec_summary(open("game.aoe2record", "rb").read())
print(summary.diplomacy, [(p.name, p.civ, p.elo) for p in summary.players])
```

## License

Licensed under either of [Apache License, Version 2.0](./LICENSE-APACHE) or
[MIT license](./LICENSE-MIT) at your option. Unless you explicitly state otherwise, any
contribution intentionally submitted for inclusion in this project, as defined in the
Apache-2.0 license, shall be dual licensed as above, without any additional terms or
conditions.

## Credits

This project is largely an adaptation of [aoc-mgz](https://github.com/happyleavesaoc/aoc-mgz). Another source of inspiration is the [genie-rs](https://github.com/SiegeEngineers/genie-rs/) project.
Many thanks to [happyleaves](https://github.com/happyleavesaoc) and [simonsan](https://github.com/simonsan), without whom this project would not exist.
