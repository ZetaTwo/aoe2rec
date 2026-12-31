# aoe2rec

[![CI](https://github.com/ZetaTwo/aoe2rec/actions/workflows/ci.yml/badge.svg)](https://github.com/ZetaTwo/aoe2rec/actions/workflows/ci.yml)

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

## Building

The Rust crates and the `aoe2rec-tools` CLI need only a Rust toolchain:
`cargo build --release`. The release profile is optimized for speed (`opt-level = 3`,
thin LTO, one codegen unit); a clean build takes about a minute.

The Python package (`crates/aoe2rec-py`) is built with [maturin](https://www.maturin.rs/)
(`uv tool install maturin`, or `uvx maturin`): `maturin build --release --generate-stubs`.

The JavaScript package (`crates/aoe2rec-js`) needs:

- the `wasm32-unknown-unknown` target: `rustup target add wasm32-unknown-unknown`
- [wasm-pack](https://github.com/drager/wasm-pack) 0.13 or later:
  `cargo install wasm-pack`. It runs the next two tools, and downloads them itself
  when they are not installed.
- `wasm-bindgen` (the CLI), at exactly the version of the `wasm-bindgen` crate in
  `Cargo.lock` (0.2.128 at the time of writing):
  `cargo install wasm-bindgen-cli --version 0.2.128`
- `wasm-opt` from [Binaryen](https://github.com/WebAssembly/binaryen), which shrinks the
  `.wasm`: `apt install binaryen`, `brew install binaryen`, or a release from GitHub
- Node.js, to run the built package outside a browser

Then, in `crates/aoe2rec-js`: `wasm-pack build --release --target bundler` (or `web`,
`nodejs`). CI only checks that the crate compiles for wasm
(`cargo build -p aoe2rec-js --target wasm32-unknown-unknown`), which needs only the target.

## License

Licensed under either of [Apache License, Version 2.0](./LICENSE-APACHE) or
[MIT license](./LICENSE-MIT) at your option. Unless you explicitly state otherwise, any
contribution intentionally submitted for inclusion in this project, as defined in the
Apache-2.0 license, shall be dual licensed as above, without any additional terms or
conditions.

## Credits

This project is largely an adaptation of [aoc-mgz](https://github.com/happyleavesaoc/aoc-mgz). Another source of inspiration is the [genie-rs](https://github.com/SiegeEngineers/genie-rs/) project.
Many thanks to [Beargwyn](https://github.com/Kjir), [happyleaves](https://github.com/happyleavesaoc) and [simonsan](https://github.com/simonsan), without whom this project would not exist.
