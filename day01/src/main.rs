use std::collections::HashMap;

fn main() {
    aoc::run(env!("CARGO_MANIFEST_DIR"), part1, part2);
}

fn part1(input: &str) -> u64 {
    ids_by_count(input).iter().rev().take(3).product()
}

fn part2(input: &str) -> u64 {
    ids_by_count(input).iter().take(3).product()
}

/// Returns each distinct ID once, from least to most common, with ties broken by ID.
fn ids_by_count(input: &str) -> Vec<u64> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let id = line.parse().expect("each line should be an integer ID");
        *counts.entry(id).or_default() += 1;
    }

    let mut ids: Vec<_> = counts.into_iter().collect();
    ids.sort_by_key(|&(id, count)| (count, id));
    ids.into_iter().map(|(id, _)| id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Indented for readability: the parser trims each line and skips blank ones.
    const EXAMPLE: &str = "
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76
    ";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
