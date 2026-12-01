# Parsing performance: this fork against upstream

Measured 2026-12-01. Upstream is aoe2ct/aoe2rec at `0b7e00b` (aoe2rec 0.10.2); this fork
is at `60230b0` (the summary code has not changed since in ways that affect speed).

## Summary

- **Summary parsing is about 11× faster** with the repo's release profile (8.5 ms against
  93.7 ms per rec), and about 170× faster with `opt-level = 3` and LTO (0.5 ms against
  86.3 ms). Upstream has no separate summary parser: its summary is a full parse plus
  `get_summary()`.
- **Full parsing costs the same as upstream's when optimized for speed** (82.5 ms against
  82.2 ms), although this fork models the whole chapter header and upstream keeps all but
  its start as raw bytes. With the repo's size-optimized release profile, the fork's full
  parse is 24% slower (109.6 ms against 85.9 ms): its larger code loses more to
  `opt-level = "s"`.
- Upstream's header-only `MinimalSave` fails on every 68.9 rec in the set.

## What is compared

| | Upstream | This fork |
| --- | --- | --- |
| Full parse | `Savegame::from_bytes`: the chapter header up to the first player, the rest of each header kept as raw bytes; all operations | `Savegame::from_slice`: every chapter header modeled in full (lobby, map, players, unit definitions, objects, AI, triggers); all operations |
| Summary | full parse, then `get_summary()` | `MatchSummary::from_slice`: the first header up to the recording player, the other headers skipped without inflating them, operations skimmed |

Only parsing is timed; the fork's full model can also write the rec back byte for byte.

## Method

- Recs: 50 recs of save version 68.9 (builds 185872 and 188329), drawn at random from the
  tournament corpus among those both parsers read; 4.6 MB on average (0.8 to 9.6 MB). A
  second set has 20 recs of each save version from 63.0 to 68.9 (table below).
- Harness: `crates/aoe2rec/examples/perf.rs` (here; for upstream the same program with
  `Savegame::from_bytes`, and `from_bytes` + `get_summary()` as the summary). Per rec: one
  warm-up run, then the median of 5 runs. The file is read into memory first; only parsing
  is timed. `cargo run --release -p aoe2rec --example perf -- full|summary 5 < recs.txt`.
- Profiles: the repo's release profile (`opt-level = "s"`), and `opt-level = 3` with fat
  LTO and one codegen unit (set through `CARGO_PROFILE_RELEASE_*`). Same compiler for both
  (rustc 1.97 nightly), x86-64, Intel Core Ultra 7 268V, 8 cores, one rec at a time.

## Results: 50 recs of 68.9

Per rec, in milliseconds; the total over all 50 in seconds.

| | Median (ms) | 90th percentile (ms) | Total (s) |
| --- | ---: | ---: | ---: |
| **Release profile (`opt-level = "s"`)** | | | |
| Upstream, full parse | 85.9 | 170.7 | 4.57 |
| Upstream, summary (full parse + `get_summary`) | 93.7 | 185.6 | 4.95 |
| Fork, full parse | 109.6 | 189.5 | 5.65 |
| Fork, summary (`MatchSummary`) | 8.5 | 17.8 | 0.46 |
| **`opt-level = 3`, fat LTO, one codegen unit** | | | |
| Upstream, full parse | 82.2 | 153.7 | 4.28 |
| Upstream, summary | 86.3 | 165.1 | 4.51 |
| Fork, full parse | 82.5 | 136.7 | 4.21 |
| Fork, summary | 0.5 | 1.0 | 0.03 |
| **`opt-level = 3` without LTO (fork only)** | | | |
| Fork, full parse | 91.3 | 151.4 | 4.68 |
| Fork, summary | 7.1 | 14.6 | 0.37 |

Upstream's `minimal::MinimalSave` (a header-only parse, no operations) fails on all 50.

## Results by save version

Median per rec in milliseconds, 20 recs per version.

| Version | Upstream full | Upstream summary | Fork full | Fork summary | Upstream full (O3+LTO) | Upstream summary (O3+LTO) | Fork full (O3+LTO) | Fork summary (O3+LTO) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 63.0 | 109.4 | 115.1 | 121.6 | 11.0 | 99.2 | 104.1 | 90.0 | 0.7 |
| 64.3 | 77.0 | 82.5 | 90.4 | 7.1 | 69.9 | 75.3 | 66.6 | 0.5 |
| 66.3 | 85.8 | 91.9 | 97.6 | 8.3 | 81.6 | 83.7 | 71.8 | 0.5 |
| 66.6 | 81.6 | 87.1 | 91.5 | 8.2 | 74.1 | 78.1 | 67.9 | 0.5 |
| 67.2 | 74.3 | 80.5 | 93.1 | 8.3 | 69.2 | 70.9 | 71.0 | 0.5 |
| 68.0 | 75.4 | 79.9 | 95.1 | 8.0 | 68.1 | 71.6 | 69.0 | 0.5 |
| 68.9 | 114.4 | 122.8 | 136.1 | 11.6 | 104.5 | 110.2 | 97.2 | 0.6 |

Upstream parses all of these: past the first player it does not interpret the header, so
a version change there does not break it.

## Why

- **Full parse.** Both inflate every chapter header in full, which is a large share of
  the time. The fork then builds the whole world as structs (hundreds of thousands of small
  allocations per chapter) where upstream copies the bytes. Optimized for speed, that extra
  work is offset by cheaper operation decoding; optimized for size it is not.
- **Summary.** The fork inflates only the first few KB of the first header and skips the
  rest of every header's compressed bytes, models nothing past the recording player, and
  reads action packets as bytes (command and player only). What is left is scanning the
  operations; with LTO the small reads it is made of are inlined across crates, which is
  where most of the remaining 7 ms goes.
