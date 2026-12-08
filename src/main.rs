use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use aoe2rec::commands::Command;
use aoe2rec::summary::MatchSummary;
use aoe2rec::{Operation, Savegame};
use binrw::BinWrite;
use clap::{Parser, Subcommand};

mod ints;

/// Every complete rec ends with this marker. Padded fake recs (e.g. from
/// aoe2-replay-packer) do not.
const END_MARKER: &[u8] = b"\xCE\xA4\x59\xB1\x05\xDB\x7B\x43";

#[derive(Parser)]
#[command(name = "aoe2rec-tools", version)]
struct Args {
    #[command(subcommand)]
    command: Subcmd,
}

#[derive(Subcommand)]
enum Subcmd {
    /// Parse recs and report the ones that fail (or whose match summary disagrees with the
    /// full parse).
    Check {
        /// .aoe2record files, .zip archives, or directories containing either
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Number of worker threads
        #[arg(short, long, default_value_t = std::thread::available_parallelism().map_or(1, |n| n.get()))]
        jobs: usize,
    },
    /// Write parsed recs back and report the first byte that differs per section.
    Roundtrip {
        /// .aoe2record files, .zip archives, or directories containing either
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Number of worker threads
        #[arg(short, long, default_value_t = std::thread::available_parallelism().map_or(1, |n| n.get()))]
        jobs: usize,
        /// Print the result for every rec, not just the summary
        #[arg(short, long)]
        verbose: bool,
    },
    /// Apply the placeholder edits (aoe2rec-edit: civilizations, map, time, lobby, chat,
    /// length) to every one-chapter rec, write it, read it back and check the result.
    Edits {
        /// .aoe2record files, .zip archives, or directories containing either
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Number of worker threads
        #[arg(short, long, default_value_t = std::thread::available_parallelism().map_or(1, |n| n.get()))]
        jobs: usize,
    },
    /// Count decoded commands, and the packets that fell back to raw bytes by command byte.
    Commands {
        /// .aoe2record files, .zip archives, or directories containing either
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Number of worker threads
        #[arg(short, long, default_value_t = std::thread::available_parallelism().map_or(1, |n| n.get()))]
        jobs: usize,
    },
    /// Parse every chapter header with the full world layout and write it back.
    World {
        /// .aoe2record files, .zip archives, or directories containing either
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Number of worker threads
        #[arg(short, long, default_value_t = std::thread::available_parallelism().map_or(1, |n| n.get()))]
        jobs: usize,
        /// Print the outcome for every rec
        #[arg(short, long)]
        verbose: bool,
    },
    /// Report the values of the model's 64-bit integer fields by field path: range, how
    /// many are above 2^53 (beyond JavaScript numbers), and examples.
    Ints {
        /// .aoe2record files, .zip archives, or directories containing either
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Number of worker threads
        #[arg(short, long, default_value_t = std::thread::available_parallelism().map_or(1, |n| n.get()))]
        jobs: usize,
    },
    /// Print a rec as JSON: the whole model, or a smaller part of it.
    Json {
        /// An .aoe2record file
        rec: PathBuf,
        /// The match summary (settings, players, result, chat), read without the full model
        #[arg(long)]
        summary: bool,
    },
    /// Write each chapter's inflated header to `<dir>/<rec>.<chapter>.header`, for
    /// `patterns/aoe2header.bt`.
    Inflate {
        /// An .aoe2record file
        rec: PathBuf,
        /// Directory to write the headers to
        output: PathBuf,
    },
    /// Extract the recs from .zip archives, skipping recs without an end marker.
    Unpack {
        /// Directory containing .zip archives
        input: PathBuf,
        /// Directory to write the recs to
        output: PathBuf,
    },
}

struct Rec {
    name: String,
    data: Vec<u8>,
}

fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(extension))
}

fn recs_in_zip(path: &Path) -> Result<Vec<Rec>, Box<dyn std::error::Error>> {
    let mut archive = zip::ZipArchive::new(std::fs::File::open(path)?)?;
    let mut recs = Vec::new();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let Some(entry_path) = entry.enclosed_name() else {
            continue;
        };
        if !entry.is_file() || !has_extension(&entry_path, "aoe2record") {
            continue;
        }
        let mut data = Vec::new();
        entry.read_to_end(&mut data)?;
        let file_name = entry_path.file_name().unwrap_or_default().to_string_lossy();
        recs.push(Rec {
            name: format!("{}:{}", path.display(), file_name),
            data,
        });
    }
    Ok(recs)
}

fn collect_inputs(paths: &[PathBuf]) -> std::io::Result<Vec<PathBuf>> {
    let mut inputs = Vec::new();
    for path in paths {
        if path.is_dir() {
            let mut entries: Vec<PathBuf> = std::fs::read_dir(path)?
                .map(|entry| entry.map(|e| e.path()))
                .collect::<Result<_, _>>()?;
            entries.retain(|p| has_extension(p, "aoe2record") || has_extension(p, "zip"));
            entries.sort();
            inputs.extend(entries);
        } else {
            inputs.push(path.clone());
        }
    }
    Ok(inputs)
}

fn load(path: &Path) -> Result<Vec<Rec>, String> {
    if has_extension(path, "zip") {
        recs_in_zip(path).map_err(|e| e.to_string())
    } else {
        let data = std::fs::read(path).map_err(|e| e.to_string())?;
        Ok(vec![Rec {
            name: path.display().to_string(),
            data,
        }])
    }
}

fn panic_message(payload: Box<dyn std::any::Any + Send>) -> String {
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
        .map_or("panic".to_string(), |s| format!("panic: {s}"))
}

/// The outcome for one rec: `None` if it was skipped for lacking the end marker.
type Outcome<T> = Option<Result<T, String>>;

/// Runs `f` on every complete rec under `paths` on `jobs` threads, catching panics.
fn for_each_rec<T: Send>(
    paths: &[PathBuf],
    jobs: usize,
    f: impl Fn(&[u8]) -> Result<T, String> + Sync,
) -> std::io::Result<Vec<(String, Outcome<T>)>> {
    let inputs = collect_inputs(paths)?;
    let next = AtomicUsize::new(0);
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let results = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..jobs.max(1))
            .map(|_| {
                scope.spawn(|| {
                    let mut results = Vec::new();
                    while let Some(input) = inputs.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let recs = match load(input) {
                            Ok(recs) => recs,
                            Err(err) => {
                                results.push((input.display().to_string(), Some(Err(err))));
                                continue;
                            }
                        };
                        for rec in recs {
                            let outcome = rec.data.ends_with(END_MARKER).then(|| {
                                panic::catch_unwind(AssertUnwindSafe(|| f(&rec.data)))
                                    .unwrap_or_else(|payload| Err(panic_message(payload)))
                            });
                            results.push((rec.name, outcome));
                        }
                    }
                    results
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().unwrap())
            .collect()
    });
    panic::set_hook(default_hook);
    Ok(results)
}

/// The first line of a binrw error that is not decoration, without ANSI escapes.
fn summary_line(message: &str) -> String {
    let plain: String = message
        .split('\x1b')
        .enumerate()
        .map(|(i, part)| {
            if i == 0 {
                part
            } else {
                part.split_once('m').map_or(part, |(_, rest)| rest)
            }
        })
        .collect();
    plain
        .lines()
        .map(|l| l.trim_start_matches(|c: char| !c.is_alphanumeric()).trim())
        .find(|l| !l.is_empty() && !l.starts_with("Backtrace"))
        .unwrap_or("")
        .to_string()
}

fn check(paths: &[PathBuf], jobs: usize) -> Result<bool, Box<dyn std::error::Error>> {
    let start = Instant::now();
    let results = for_each_rec(paths, jobs, |data| {
        let started = Instant::now();
        let savegame = Savegame::from_slice(data).map_err(|e| e.to_string())?;
        let elapsed = started.elapsed();
        let summary = MatchSummary::from_slice(data).map_err(|e| format!("summary: {e}"))?;
        summary_mismatch(&savegame, &summary).map_or(Ok(elapsed), Err)
    })?;

    let (mut ok, mut failed, mut skipped) = (0, 0, 0);
    let mut parse_time = Duration::ZERO;
    for (name, result) in &results {
        match result {
            None => skipped += 1,
            Some(Ok(elapsed)) => {
                ok += 1;
                parse_time += *elapsed;
            }
            Some(Err(err)) => {
                failed += 1;
                println!("FAIL {name}: {}", summary_line(err));
            }
        }
    }
    println!(
        "{ok} ok, {failed} failed, {skipped} skipped (no end marker), {:.2?} parse time, {:.2?} wall time",
        parse_time,
        start.elapsed()
    );
    Ok(failed == 0)
}

/// How the match summary disagrees with the full parse, if it does.
fn summary_mismatch(savegame: &Savegame, summary: &MatchSummary) -> Option<String> {
    let names: Vec<String> = savegame
        .players()
        .iter()
        .map(|p| p.human_unsanitized_player_name.text().into_owned())
        .collect();
    let summary_names: Vec<String> = summary.players.iter().map(|p| p.name.clone()).collect();
    let resigned: Vec<u8> = savegame
        .operations()
        .filter_map(|op| match op {
            Operation::Action { command, .. } => match &**command {
                Command::Resign(resign) => Some(resign.commp_id),
                _ => None,
            },
            _ => None,
        })
        .collect();
    let checks = [
        ("duration", summary.duration == savegame.get_duration()),
        ("start time", summary.start_time == savegame.world_time()),
        (
            "chapters",
            summary.chapters as usize == savegame.chapters.len(),
        ),
        ("players", summary_names == names),
        (
            "rec player",
            summary.rec_player == savegame.header().world.base_world.local_player_index,
        ),
        (
            "resignations",
            summary.players.iter().all(|p| {
                p.resign_time.is_some() == resigned.iter().any(|&r| u32::from(r) == p.number)
            }),
        ),
    ];
    let wrong: Vec<&str> = checks
        .iter()
        .filter(|(_, ok)| !ok)
        .map(|(n, _)| *n)
        .collect();
    (!wrong.is_empty())
        .then(|| format!("summary differs from the full parse: {}", wrong.join(", ")))
}

/// The first difference in a rewritten chapter header.
struct HeaderMismatch {
    chapter: usize,
    offset: usize,
    original_len: usize,
    written_len: usize,
    /// Bytes from `offset - 8` in the original and the rewritten header.
    original: Vec<u8>,
    written: Vec<u8>,
}

/// Where a section first differs after writing it back.
#[derive(Default)]
struct RoundTrip {
    chapters: usize,
    /// The first chapter whose inflated header differs.
    header: Option<HeaderMismatch>,
    /// First operation whose bytes differ: (chapter, op index, kind, offset in file).
    operation: Option<(usize, usize, String, usize)>,
    /// How the whole rewritten file differs, read back, from the original.
    file: Option<String>,
}

/// A chapter's inflated header and its operation bytes.
type ChapterSection<'a> = (Vec<u8>, &'a [u8]);

/// Each chapter's inflated header and operation bytes, located by the file's own offsets
/// (so this works for recs whose headers do not parse).
fn chapter_sections(data: &[u8]) -> Result<Vec<ChapterSection<'_>>, String> {
    let word = |at: usize| {
        data.get(at..at + 4)
            .map(|bytes| u32::from_le_bytes(bytes.try_into().unwrap()) as usize)
            .ok_or_else(|| format!("chapter offsets at {at:#x} are past the end"))
    };
    let mut sections = Vec::new();
    let mut start = 0usize;
    loop {
        let header_end = word(start)?;
        let end = match word(start + 4)? {
            0 => data.len(),
            next => next,
        };
        let (Some(compressed), Some(operations)) =
            (data.get(start + 8..header_end), data.get(header_end..end))
        else {
            return Err(format!("chapter at {start:#x} has bad offsets"));
        };
        let mut inflated = Vec::new();
        flate2::read::DeflateDecoder::new(compressed)
            .read_to_end(&mut inflated)
            .map_err(|e| e.to_string())?;
        sections.push((inflated, operations));
        if end == data.len() {
            return Ok(sections);
        }
        start = end;
    }
}

/// The save version (`major.minor`) of an inflated chapter header: the 16.16 version after
/// the 8-byte game string and the f32 old version.
fn header_version(inflated: &[u8]) -> String {
    match inflated.get(12..16) {
        Some(bytes) => {
            let ver = u32::from_le_bytes(bytes.try_into().unwrap());
            format!("{}.{}", ver >> 16, ((ver & 0xffff) as f32 / 6553.6).round())
        }
        None => "?".to_string(),
    }
}

/// Writes the whole rec, reads it back and compares it with the original, section by section.
fn compare_rewritten_file(data: &[u8], savegame: &Savegame) -> Result<Option<String>, String> {
    let rewritten = savegame.to_bytes().map_err(|e| format!("write: {e}"))?;
    if let Err(err) = Savegame::from_slice(&rewritten) {
        return Ok(Some(format!(
            "rewritten file does not parse: {}",
            summary_line(&err.to_string())
        )));
    }
    let original = chapter_sections(data)?;
    let written = chapter_sections(&rewritten)?;
    if original.len() != written.len() {
        return Ok(Some(format!(
            "{} chapters, rewritten {}",
            original.len(),
            written.len()
        )));
    }
    for (index, ((header, operations), (new_header, new_operations))) in
        original.iter().zip(&written).enumerate()
    {
        if header != new_header {
            return Ok(Some(format!("chapter {index}: header differs")));
        }
        if operations != new_operations {
            return Ok(Some(format!("chapter {index}: operations differ")));
        }
    }
    Ok(None)
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// A short name for an operation; actions include the command byte.
fn operation_kind(operation: &Operation, original: &[u8]) -> String {
    let debug = format!("{operation:?}");
    let name: String = debug.chars().take_while(|c| c.is_alphanumeric()).collect();
    match (operation, original.get(8)) {
        (Operation::Action { .. }, Some(command)) => format!("{name}(0x{command:02x})"),
        _ => name,
    }
}

fn roundtrip_rec(data: &[u8]) -> Result<RoundTrip, String> {
    let savegame = Savegame::from_slice(data).map_err(|e| e.to_string())?;
    let mut result = RoundTrip {
        chapters: savegame.chapters.len(),
        ..Default::default()
    };
    let mut chapter_start = 0usize;
    for (index, chapter) in savegame.chapters.iter().enumerate() {
        let header_end = chapter.header_end as usize;
        let chapter_end = match chapter.next_chapter_address {
            0 => data.len(),
            next => next as usize,
        };

        if result.header.is_none() {
            let mut inflated = Vec::new();
            flate2::read::DeflateDecoder::new(&data[chapter_start + 8..header_end])
                .read_to_end(&mut inflated)
                .map_err(|e| e.to_string())?;
            // A write error still leaves the bytes written so far, which locate the problem.
            let mut written = binrw::io::Cursor::new(Vec::new());
            let _ = chapter.header.write_le(&mut written);
            let written = written.into_inner();
            if written != inflated {
                let at = inflated
                    .iter()
                    .zip(&written)
                    .position(|(a, b)| a != b)
                    .unwrap_or(inflated.len().min(written.len()));
                let window = |bytes: &[u8]| {
                    let start = at.saturating_sub(8).min(bytes.len());
                    bytes[start..(at + 16).min(bytes.len())].to_vec()
                };
                result.header = Some(HeaderMismatch {
                    chapter: index,
                    offset: at,
                    original_len: inflated.len(),
                    written_len: written.len(),
                    original: window(&inflated),
                    written: window(&written),
                });
            }
        }

        if result.operation.is_none() {
            let mut pos = header_end;
            for (op_index, operation) in chapter.operations.iter().enumerate() {
                let mut written = binrw::io::Cursor::new(Vec::new());
                let ok = operation.write_le(&mut written).is_ok();
                let written = written.into_inner();
                let original = &data[pos..chapter_end];
                if !ok || !original.starts_with(&written) || written.is_empty() {
                    result.operation =
                        Some((index, op_index, operation_kind(operation, original), pos));
                    break;
                }
                pos += written.len();
            }
            if result.operation.is_none() && pos != chapter_end {
                result.operation =
                    Some((index, chapter.operations.len(), "<trailing>".into(), pos));
            }
        }
        chapter_start = chapter_end;
    }
    result.file = compare_rewritten_file(data, &savegame)?;
    Ok(result)
}

fn roundtrip(
    paths: &[PathBuf],
    jobs: usize,
    verbose: bool,
) -> Result<bool, Box<dyn std::error::Error>> {
    let results = for_each_rec(paths, jobs, roundtrip_rec)?;
    let (mut total, mut failed, mut headers_ok, mut operations_ok, mut both_ok) = (0, 0, 0, 0, 0);
    let mut files_ok = 0;
    let mut file_errors: BTreeMap<String, usize> = BTreeMap::new();
    let mut first_operation: BTreeMap<String, usize> = BTreeMap::new();
    let mut header_offsets: BTreeMap<usize, usize> = BTreeMap::new();
    for (name, outcome) in &results {
        let Some(outcome) = outcome else { continue };
        total += 1;
        let report = match outcome {
            Ok(report) => report,
            Err(err) => {
                failed += 1;
                println!("FAIL {name}: {}", summary_line(err));
                continue;
            }
        };
        headers_ok += usize::from(report.header.is_none());
        operations_ok += usize::from(report.operation.is_none());
        both_ok += usize::from(
            report.header.is_none() && report.operation.is_none() && report.file.is_none(),
        );
        files_ok += usize::from(report.file.is_none());
        if let Some(file) = &report.file {
            *file_errors.entry(file.clone()).or_default() += 1;
        }
        if let Some(mismatch) = &report.header {
            *header_offsets.entry(mismatch.offset).or_default() += 1;
        }
        if let Some((_, _, kind, _)) = &report.operation {
            *first_operation.entry(kind.clone()).or_default() += 1;
        }
        if verbose {
            let header = report.header.as_ref().map_or("ok".to_string(), |m| {
                format!(
                    "chapter {} differs at {:#x} (len {}, written {}); from {:#x}: original {} / written {}",
                    m.chapter,
                    m.offset,
                    m.original_len,
                    m.written_len,
                    m.offset.saturating_sub(8),
                    hex(&m.original),
                    hex(&m.written)
                )
            });
            let operations = report.operation.as_ref().map_or(
                "ok".to_string(),
                |(chapter, index, kind, pos)| {
                    format!("chapter {chapter} op #{index} {kind} at {pos:#x}")
                },
            );
            println!(
                "{name}: {} chapters; header {header}; operations {operations}",
                report.chapters
            );
        }
    }
    println!("{total} recs: {both_ok} round-trip, {headers_ok} headers ok, {operations_ok} operations ok, {files_ok} rewritten files ok, {failed} failed to parse");
    if !file_errors.is_empty() {
        println!("rewritten file differences (error: recs): {file_errors:?}");
    }
    if !header_offsets.is_empty() {
        println!("first header difference (offset: recs): {header_offsets:x?}");
    }
    if !first_operation.is_empty() {
        println!("first differing operation (kind: recs): {first_operation:?}");
    }
    Ok(both_ok == total)
}

fn command_stats(paths: &[PathBuf], jobs: usize) -> Result<(), Box<dyn std::error::Error>> {
    let results = for_each_rec(paths, jobs, |data| {
        let savegame = Savegame::from_slice(data).map_err(|e| e.to_string())?;
        let build = savegame.header().file_header.game_build_number;
        let mut decoded: BTreeMap<String, usize> = BTreeMap::new();
        let mut unknown: BTreeMap<u8, usize> = BTreeMap::new();
        for operation in savegame.operations() {
            if let Operation::Action { command, .. } = operation {
                match &**command {
                    Command::Unknown(packet) => *unknown.entry(packet.command).or_default() += 1,
                    _ => {
                        let debug = format!("{command:?}");
                        let name: String =
                            debug.chars().take_while(|c| c.is_alphanumeric()).collect();
                        *decoded.entry(name).or_default() += 1;
                    }
                }
            }
        }
        Ok((build, decoded, unknown))
    })?;
    let mut decoded: BTreeMap<String, usize> = BTreeMap::new();
    let mut unknown: BTreeMap<u8, (usize, std::collections::BTreeSet<u32>)> = BTreeMap::new();
    for (name, outcome) in results {
        match outcome {
            Some(Ok((build, d, u))) => {
                for (k, n) in d {
                    *decoded.entry(k).or_default() += n;
                }
                for (k, n) in u {
                    let entry = unknown.entry(k).or_default();
                    entry.0 += n;
                    entry.1.insert(build);
                }
            }
            Some(Err(err)) => println!("FAIL {name}: {}", summary_line(&err)),
            None => {}
        }
    }
    println!("decoded: {decoded:?}");
    for (byte, (count, builds)) in unknown {
        println!("unknown 0x{byte:02x}: {count} packets, builds {builds:?}");
    }
    Ok(())
}

fn int_stats(paths: &[PathBuf], jobs: usize) -> Result<(), Box<dyn std::error::Error>> {
    let results = for_each_rec(paths, jobs, |data| {
        let savegame = Savegame::from_slice(data).map_err(|e| e.to_string())?;
        ints::collect(&savegame)
    })?;
    let mut fields: BTreeMap<String, (usize, ints::FieldStats)> = BTreeMap::new();
    let mut parsed = 0;
    for (name, outcome) in results {
        match outcome {
            Some(Ok(rec_fields)) => {
                parsed += 1;
                for (path, stats) in rec_fields {
                    let entry = fields.entry(path).or_default();
                    entry.0 += 1;
                    entry.1.merge(&stats);
                }
            }
            Some(Err(err)) => println!("FAIL {name}: {}", summary_line(&err)),
            None => {}
        }
    }
    println!("{parsed} recs");
    let show = |v: i128| {
        if v.abs() > 0xffff {
            format!("{v:#x}")
        } else {
            v.to_string()
        }
    };
    for (path, (recs, stats)) in fields {
        let samples: Vec<String> = stats.samples.iter().map(|&v| show(v)).collect();
        println!(
            "{path}\n    recs {recs}, values {}, min {}, max {}, above 2^53 {}, smallest [{}]",
            stats.count,
            show(stats.min),
            show(stats.max),
            stats.unsafe_count,
            samples.join(", ")
        );
    }
    Ok(())
}

/// The innermost error and the field path to it.
fn deepest_error(error: &binrw::Error) -> String {
    let mut fields = Vec::new();
    let mut current = error;
    while let binrw::Error::Backtrace(backtrace) = current {
        for frame in &backtrace.frames {
            let (message, line) = match frame {
                binrw::error::BacktraceFrame::Full { message, line, .. } => (message, Some(*line)),
                binrw::error::BacktraceFrame::Message(message) => (message, None),
                _ => continue,
            };
            // "While parsing field 'x' in Y"
            if let Some(rest) = message.strip_prefix("While parsing field '") {
                let (field, rest) = rest.split_once("' in ").unwrap_or((rest, ""));
                let line = line.map_or(String::new(), |line| format!(":{line}"));
                fields.push(format!("{rest}.{field}{line}"));
            }
        }
        current = &backtrace.error;
    }
    let root = summary_line(&current.to_string());
    fields.reverse();
    format!("{} in {}", root, fields.join(" < "))
}

/// How the world layout fares on one chapter header.
fn world_header(inflated: &[u8]) -> String {
    use binrw::BinRead;
    use std::io::Seek;
    let mut reader = binrw::io::NoSeek::new(inflated);
    let save = match aoe2rec::world::Save::read(&mut reader) {
        Ok(save) => save,
        Err(err) => {
            let err = aoe2rec::without_rewinds(err);
            // A header that reads from a seekable reader relies on seeking.
            let detail = match aoe2rec::world::Save::read(&mut binrw::io::Cursor::new(inflated)) {
                Ok(_) => "parses only with seeking".to_string(),
                Err(_) => deepest_error(&err),
            };
            return format!("read error: {} ({detail})", summary_line(&err.to_string()));
        }
    };
    let consumed = reader.stream_position().unwrap_or(0) as usize;
    if consumed != inflated.len() {
        return format!("{} bytes left after the world", inflated.len() - consumed);
    }
    let mut written = binrw::io::Cursor::new(Vec::new());
    if let Err(err) = save.write(&mut written) {
        return format!("write error: {}", summary_line(&err.to_string()));
    }
    let written = written.into_inner();
    if written != inflated {
        let at = inflated
            .iter()
            .zip(&written)
            .position(|(a, b)| a != b)
            .unwrap_or(0);
        return format!("written back differs at {at:#x}");
    }
    "ok".to_string()
}

fn world(
    paths: &[PathBuf],
    jobs: usize,
    verbose: bool,
) -> Result<bool, Box<dyn std::error::Error>> {
    let results = for_each_rec(paths, jobs, |data| {
        let sections = chapter_sections(data)?;
        let version = header_version(&sections[0].0);
        let outcomes: Vec<String> = sections
            .iter()
            .map(|(inflated, _)| world_header(inflated))
            .collect();
        Ok((version, outcomes))
    })?;
    let mut by_version: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut all_ok = true;
    for (name, outcome) in results {
        match outcome {
            Some(Ok((version, outcomes))) => {
                for (chapter, outcome) in outcomes.iter().enumerate() {
                    all_ok &= outcome == "ok";
                    if verbose {
                        println!("{name} chapter {chapter} ({version}): {outcome}");
                    }
                    *by_version
                        .entry((version.clone(), outcome.clone()))
                        .or_default() += 1;
                }
            }
            Some(Err(err)) => {
                all_ok = false;
                println!("FAIL {name}: {}", summary_line(&err));
            }
            None => {}
        }
    }
    for ((version, outcome), count) in by_version {
        println!("{version}: {count} chapter headers: {outcome}");
    }
    Ok(all_ok)
}

fn unpack(input: &Path, output: &Path) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(output)?;
    for path in collect_inputs(&[input.to_path_buf()])? {
        if !has_extension(&path, "zip") {
            continue;
        }
        match recs_in_zip(&path) {
            Ok(recs) => {
                for rec in recs.into_iter().filter(|r| r.data.ends_with(END_MARKER)) {
                    let file_name = rec.name.rsplit(':').next().unwrap_or(&rec.name);
                    std::fs::write(output.join(file_name), rec.data)?;
                }
            }
            Err(err) => eprintln!("skipping {}: {err}", path.display()),
        }
    }
    Ok(())
}

fn json(rec: &Path, summary: bool) -> Result<(), Box<dyn std::error::Error>> {
    let data = std::fs::read(rec)?;
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    if summary {
        serde_json::to_writer_pretty(&mut out, &MatchSummary::from_slice(&data)?)?;
    } else {
        serde_json::to_writer_pretty(&mut out, &Savegame::from_slice(&data)?)?;
    }
    writeln!(out)?;
    Ok(())
}

fn inflate(rec: &Path, output: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let data = std::fs::read(rec)?;
    let stem = rec.file_stem().unwrap_or_default().to_string_lossy();
    std::fs::create_dir_all(output)?;
    for (index, (header, _)) in chapter_sections(&data)?.iter().enumerate() {
        let path = output.join(format!("{stem}.{index}.header"));
        std::fs::write(&path, header)?;
        println!("{} ({} bytes)", path.display(), header.len());
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    match Args::parse().command {
        Subcmd::Check { paths, jobs } => {
            if !check(&paths, jobs)? {
                std::process::exit(1);
            }
        }
        Subcmd::Roundtrip {
            paths,
            jobs,
            verbose,
        } => {
            if !roundtrip(&paths, jobs, verbose)? {
                std::process::exit(1);
            }
        }
        Subcmd::Commands { paths, jobs } => command_stats(&paths, jobs)?,
        Subcmd::Edits { paths, jobs } => {
            if !edits(&paths, jobs)? {
                std::process::exit(1);
            }
        }
        Subcmd::World {
            paths,
            jobs,
            verbose,
        } => {
            if !world(&paths, jobs, verbose)? {
                std::process::exit(1);
            }
        }
        Subcmd::Ints { paths, jobs } => int_stats(&paths, jobs)?,
        Subcmd::Json { rec, summary } => json(&rec, summary)?,
        Subcmd::Inflate { rec, output } => inflate(&rec, &output)?,
        Subcmd::Unpack { input, output } => unpack(&input, &output)?,
    }
    Ok(())
}

/// What `edits` did with a rec.
enum Edited {
    Ok,
    /// Not one chapter, or too short to resize.
    Skipped(String),
}

/// Applies the placeholder edits to a rec and checks the rewritten file.
fn edit_rec(data: &[u8]) -> Result<Edited, String> {
    use aoe2rec_edit::{Error, Map, Rng};
    let mut save = Savegame::from_slice(data).map_err(|e| e.to_string())?;
    if save.chapters.len() != 1 {
        return Ok(Edited::Skipped("chapters".into()));
    }
    let before = MatchSummary::from_slice(data).map_err(|e| format!("summary: {e}"))?;
    let mut rng = Rng::new(data.len() as u64);
    let civs: Vec<i32> = aoe2rec_edit::known_civs().collect();
    let mut chosen = Vec::new();
    for player in &before.players {
        let civ = civs[rng.below(civs.len())];
        aoe2rec_edit::set_civ(&mut save, player.number, civ).map_err(|e| e.to_string())?;
        chosen.push(civ);
    }
    let file = "SUBSCRIBEDMODS:RANDOM_MAPS:Edited.rms:1_Maps:false";
    aoe2rec_edit::set_map(&mut save, &Map::Custom(file.into()));
    aoe2rec_edit::set_played_at(&mut save, before.played_at + 3600);
    aoe2rec_edit::set_lobby_ids(&mut save, [7; 16], [8; 16]);
    aoe2rec_edit::remove_chat(&mut save);
    let size = aoe2rec_edit::operations_size(&save).map_err(|e| e.to_string())?;
    let target = size / 2 + rng.next_u64() % (size * 3 / 2);
    match aoe2rec_edit::resize_operations(&mut save, target, &mut rng) {
        Err(Error::TooShort) => return Ok(Edited::Skipped("short".into())),
        result => result.map_err(|e| format!("resize: {e}"))?,
    };

    let data = save.to_bytes().map_err(|e| format!("write: {e}"))?;
    let reparsed = Savegame::from_slice(&data).map_err(|e| format!("reparse: {e}"))?;
    if reparsed.to_bytes().map_err(|e| e.to_string())? != data {
        return Err("rewrites differently".into());
    }
    let after = MatchSummary::from_slice(&data).map_err(|e| format!("summary after: {e}"))?;
    if let Some(mismatch) = summary_mismatch(&reparsed, &after) {
        return Err(format!("summary after: {mismatch}"));
    }
    let civs_after: Vec<i32> = after.players.iter().map(|p| p.civ).collect();
    if civs_after != chosen {
        return Err(format!("civs {civs_after:?}, set {chosen:?}"));
    }
    if after.settings.random_map_file != file || !after.chat.is_empty() {
        return Err("map or chat not edited".into());
    }
    if after.completed != before.completed
        || after
            .players
            .iter()
            .map(|p| p.resign_time.is_some())
            .ne(before.players.iter().map(|p| p.resign_time.is_some()))
    {
        return Err("outcome changed".into());
    }
    // the times add up and checkpoints stay 500 syncs apart
    let offset = reparsed.world_time();
    let (mut time, mut syncs, mut checkpoints) = (0u32, 0u32, 0u32);
    for operation in reparsed.operations() {
        match operation {
            Operation::Sync { time_increment } => {
                time += time_increment;
                syncs += 1;
            }
            Operation::Checkpoint { world_time, .. } => {
                if *world_time != offset + time || (checkpoints > 0 && syncs != 500) {
                    return Err(format!(
                        "checkpoint at {world_time}, time {time}, {syncs} syncs"
                    ));
                }
                checkpoints += 1;
                syncs = 0;
            }
            Operation::Action { world_time, .. } if *world_time != offset + time => {
                return Err(format!("action at {world_time}, time {}", offset + time));
            }
            _ => {}
        }
    }
    Ok(Edited::Ok)
}

fn edits(paths: &[PathBuf], jobs: usize) -> Result<bool, Box<dyn std::error::Error>> {
    let start = Instant::now();
    let results = for_each_rec(paths, jobs, edit_rec)?;
    let (mut ok, mut failed) = (0, 0);
    let mut skipped: BTreeMap<String, u32> = BTreeMap::new();
    for (name, result) in &results {
        match result {
            None => *skipped.entry("no end marker".into()).or_default() += 1,
            Some(Ok(Edited::Ok)) => ok += 1,
            Some(Ok(Edited::Skipped(reason))) => *skipped.entry(reason.clone()).or_default() += 1,
            Some(Err(err)) => {
                failed += 1;
                println!("FAIL {name}: {}", summary_line(err));
            }
        }
    }
    println!(
        "{ok} edited, {failed} failed, skipped {skipped:?}, {:.2?}",
        start.elapsed()
    );
    Ok(failed == 0)
}
