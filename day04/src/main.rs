fn main() {
    aoc::run(env!("CARGO_MANIFEST_DIR"), part1, part2);
}

fn part1(input: &str) -> usize {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|barcode| shortest_instructions(barcode.as_bytes()))
        .sum()
}

fn part2(input: &str) -> usize {
    let barcode: Vec<u8> = input.lines().flat_map(|line| line.trim().bytes()).collect();
    shortest_instructions(&barcode)
}

/// The shortest repeating sequence that can print the barcode, where `?` matches any colour.
fn shortest_instructions(barcode: &[u8]) -> usize {
    (1..=barcode.len())
        .find(|&length| is_repeat_of(barcode, length))
        .unwrap_or(1)
}

/// Every position in the same slot of the repeat must agree on its known colour.
fn is_repeat_of(barcode: &[u8], length: usize) -> bool {
    (0..length).all(|slot| {
        let mut colours = barcode[slot..]
            .iter()
            .step_by(length)
            .filter(|&&colour| colour != b'?');
        colours
            .next()
            .is_none_or(|first| colours.all(|colour| colour == first))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Indented for readability: the parser trims each line and skips blank ones.
    const EXAMPLE: &str = "
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???
    ";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn instructions_per_barcode() {
        let costs: Vec<_> = EXAMPLE
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(|barcode| shortest_instructions(barcode.as_bytes()))
            .collect();
        assert_eq!(costs, [3, 2, 5, 4, 1, 1]);
    }

    #[test]
    fn needs_whole_barcode() {
        assert_eq!(shortest_instructions(b"rrg"), 3);
    }

    #[test]
    fn part2_example() {
        let input = "
            rro??
            ?g
            ?g???
            ??r?????
            ??g?
            ??
            yy?v?o
            ???v
            b?g??
            ?y??v?or
            ????r?o
            ??
            ?????
            ?r??v?r
        ";
        assert_eq!(part2(input), 16);
    }
}
