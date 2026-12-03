fn main() {
    aoc::run(env!("CARGO_MANIFEST_DIR"), part1, part2);
}

fn part1(input: &str) -> usize {
    count_squares(input, false)
}

fn part2(input: &str) -> usize {
    count_squares(input, true)
}

/// Counts squares with trees on all four corners.
///
/// Walking round a square, exactly one edge points right and down (or straight right), so
/// taking each tree as the start of such an edge counts every square once.
fn count_squares(input: &str, allow_rotated: bool) -> usize {
    let grid: Vec<&[u8]> = input
        .lines()
        .map(|line| line.trim().as_bytes())
        .filter(|line| !line.is_empty())
        .collect();
    let size = grid.len().max(grid.first().map_or(0, |row| row.len())) as isize;
    let is_tree = |row: isize, col: isize| {
        let (Ok(row), Ok(col)) = (usize::try_from(row), usize::try_from(col)) else {
            return false;
        };
        grid.get(row).and_then(|line| line.get(col)) == Some(&b'#')
    };
    let max_down = if allow_rotated { size } else { 1 };

    let mut squares = 0;
    for row in 0..size {
        for col in 0..size {
            if !is_tree(row, col) {
                continue;
            }
            for across in 1..size {
                for down in 0..max_down {
                    // The edge is (down, across) and the square lies a quarter turn from it.
                    let (end_row, end_col) = (row + down, col + across);
                    let (turn_row, turn_col) = (-across, down);
                    if is_tree(end_row, end_col)
                        && is_tree(row + turn_row, col + turn_col)
                        && is_tree(end_row + turn_row, end_col + turn_col)
                    {
                        squares += 1;
                    }
                }
            }
        }
    }
    squares
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLES: [(&str, usize); 10] = [
        (
            "
            #...#
            .....
            .....
            .....
            #...#
            ",
            1,
        ),
        (
            "
            .#..#
            .....
            .....
            .#..#
            .....
            ",
            1,
        ),
        (
            "
            .....
            .....
            .##..
            .##..
            .....
            ",
            1,
        ),
        (
            "
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
            ",
            1,
        ),
        (
            "
            #..#
            .##.
            .##.
            #..#
            ",
            2,
        ),
        (
            "
            #...#
            .....
            ..#.#
            .....
            #.#.#
            ",
            2,
        ),
        (
            "
            #...#..
            .......
            ..#...#
            .......
            #...#..
            .......
            ..#...#
            ",
            2,
        ),
        (
            "
            .##..
            .##.#
            .....
            #.##.
            ..##.
            ",
            2,
        ),
        (
            "
            #.#.#
            .....
            #.#.#
            .....
            #.#.#
            ",
            5,
        ),
        (
            "
            #####
            #####
            #####
            #####
            #####
            ",
            30,
        ),
    ];

    const ROTATED_EXAMPLES: [(&str, usize); 8] = [
        (
            "
            #...#
            .....
            .....
            .....
            #...#
            ",
            1,
        ),
        (
            "
            .#...
            ....#
            .....
            #....
            ...#.
            ",
            1,
        ),
        (
            "
            ..#..
            .....
            #...#
            .....
            ..#..
            ",
            1,
        ),
        (
            "
            ....#..
            .......
            #......
            .......
            ......#
            .......
            ..#....
            ",
            1,
        ),
        (
            "
            #..#..#
            .......
            .......
            #..#..#
            .......
            .......
            #..#..#
            ",
            6,
        ),
        (
            "
            ..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#..
            ",
            6,
        ),
        (
            "
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
            ",
            5,
        ),
        (
            "
            #######
            #######
            #######
            #######
            #######
            #######
            #######
            ",
            196,
        ),
    ];

    #[test]
    fn part1_examples() {
        for (map, expected) in EXAMPLES {
            assert_eq!(part1(map), expected, "{map}");
        }
    }

    #[test]
    fn part2_examples() {
        for (map, expected) in ROTATED_EXAMPLES {
            assert_eq!(part2(map), expected, "{map}");
        }
    }
}
