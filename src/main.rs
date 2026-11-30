use std::io::Read;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use aoe2rec::Savegame;
use clap::{Parser, Subcommand};

/// Every complete rec ends with this marker. Padded fake recs (e.g. from
/// aoe2-replay-packer) do not.
const END_MARKER: &[u8] = b"\xCE\xA4\x59\xB1\x05\xDB\x7B\x43";

#[derive(Parser)]
#[command(name = "aoe2rec-tools", version)]
struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Parse recs and report the ones that fail.
    Check {
        /// .aoe2record files, .zip archives, or directories containing either
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Number of worker threads
        #[arg(short, long, default_value_t = std::thread::available_parallelism().map_or(1, |n| n.get()))]
        jobs: usize,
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

fn parse(data: &[u8]) -> Result<(), String> {
    match panic::catch_unwind(AssertUnwindSafe(|| {
        Savegame::from_bytes(data.to_vec().into())
    })) {
        Ok(Ok(_)) => Ok(()),
        Ok(Err(err)) => Err(err.to_string()),
        Err(payload) => Err(payload
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
            .map_or("panic".to_string(), |s| format!("panic: {s}"))),
    }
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
    let inputs = collect_inputs(paths)?;
    let next = AtomicUsize::new(0);
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let start = Instant::now();
    let results: Vec<(String, Option<Result<Duration, String>>)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..jobs.max(1))
            .map(|_| {
                scope.spawn(|| {
                    let mut results = Vec::new();
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some(input) = inputs.get(index) else {
                            break;
                        };
                        match load(input) {
                            Ok(recs) => {
                                for rec in recs {
                                    if !rec.data.ends_with(END_MARKER) {
                                        results.push((rec.name, None));
                                        continue;
                                    }
                                    let started = Instant::now();
                                    let result = parse(&rec.data).map(|_| started.elapsed());
                                    results.push((rec.name, Some(result)));
                                }
                            }
                            Err(err) => results.push((input.display().to_string(), Some(Err(err)))),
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    match Args::parse().command {
        Command::Check { paths, jobs } => {
            if !check(&paths, jobs)? {
                std::process::exit(1);
            }
        }
        Command::Unpack { input, output } => unpack(&input, &output)?,
    }
    Ok(())
}
