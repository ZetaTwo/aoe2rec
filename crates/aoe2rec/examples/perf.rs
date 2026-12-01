//! Times parsing of the recs listed on stdin: `perf <full|summary> [iterations]`.
//! Prints `path,ok,median_ns` per rec (one warm-up run, then the median of the runs).
use std::hint::black_box;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::Instant;

fn main() {
    let mode = std::env::args().nth(1).expect("mode");
    let iterations: usize = std::env::args().nth(2).map_or(5, |n| n.parse().unwrap());
    std::panic::set_hook(Box::new(|_| {}));
    for path in std::io::stdin().lines().map(Result::unwrap) {
        let data = std::fs::read(&path).unwrap();
        let run = || {
            catch_unwind(AssertUnwindSafe(|| match mode.as_str() {
                "full" => aoe2rec::Savegame::from_slice(&data)
                    .map(|s| drop(black_box(s)))
                    .is_ok(),
                "summary" => aoe2rec::summary::MatchSummary::from_slice(&data)
                    .map(|s| drop(black_box(s)))
                    .is_ok(),
                _ => panic!("unknown mode"),
            }))
            .unwrap_or(false)
        };
        if !run() {
            println!("{path},false,0");
            continue;
        }
        let mut times: Vec<u128> = (0..iterations)
            .map(|_| {
                let start = Instant::now();
                run();
                start.elapsed().as_nanos()
            })
            .collect();
        times.sort();
        println!("{path},true,{}", times[times.len() / 2]);
    }
}
