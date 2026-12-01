use std::fmt::Display;
use std::fs;
use std::path::Path;
use std::process;
use std::time::Instant;

/// Reads `input.txt` from `manifest_dir`, then runs, times and prints both parts.
///
/// Pass `env!("CARGO_MANIFEST_DIR")` so the input is found whatever the current directory.
pub fn run<A: Display, B: Display>(
    manifest_dir: &str,
    part1: impl FnOnce(&str) -> A,
    part2: impl FnOnce(&str) -> B,
) {
    let path = Path::new(manifest_dir).join("input.txt");
    let input = fs::read_to_string(&path).unwrap_or_else(|err| {
        eprintln!("cannot read {}: {err}", path.display());
        eprintln!("paste your puzzle input into that file (it is gitignored)");
        process::exit(1);
    });

    let start = Instant::now();
    let answer = part1(&input);
    println!("part 1: {answer} ({:.2?})", start.elapsed());

    let start = Instant::now();
    let answer = part2(&input);
    println!("part 2: {answer} ({:.2?})", start.elapsed());
}
