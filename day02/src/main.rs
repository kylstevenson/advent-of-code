const COLOURS: &str = "roygbv";

fn main() {
    aoc::run(env!("CARGO_MANIFEST_DIR"), part1, part2);
}

fn part1(input: &str) -> usize {
    let mut position = 0;
    let mut total = 0;
    for colour in input.trim().chars() {
        let next = index(colour);
        total += distance(position, next);
        position = next;
    }
    total
}

fn part2(input: &str) -> usize {
    let mut remaining = [0; COLOURS.len()];
    for colour in input.trim().chars() {
        remaining[index(colour)] += 1;
    }

    let mut position = 0;
    let mut total = 0;
    // Each colour is a different distance away, so there is never a tie for the furthest.
    while let Some(next) = (0..remaining.len())
        .filter(|&colour| remaining[colour] > 0)
        .max_by_key(|&colour| distance(position, colour))
    {
        remaining[next] -= 1;
        total += distance(position, next);
        position = next;
    }
    total
}

fn index(colour: char) -> usize {
    COLOURS
        .find(colour)
        .expect("each instruction should be one of r, o, y, g, b or v")
}

/// The next waypoint is always ahead, so a repeated colour costs a full lap.
fn distance(from: usize, to: usize) -> usize {
    (to + COLOURS.len() - 1 - from) % COLOURS.len() + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
