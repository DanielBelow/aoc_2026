use std::collections::HashSet;

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::{Itertools, iproduct};
use pathfinding::matrix::Matrix;

#[aoc_generator(day03)]
pub fn generate(s: &str) -> Matrix<char> {
    s.lines().map(|it| it.chars().collect_vec()).collect()
}

#[aoc(day03, part1)]
pub fn part1(inp: &Matrix<char>) -> usize {
    let mut result = 0;

    for (x, y) in iproduct!(0..inp.rows - 1, 0..inp.columns - 1) {
        // square has top-left corner corner [x, y], then the others are:
        // [x + N, y], [x, y + N], [x + N, y + N]
        // for N in 0 up to min(inp.rows - x, inp.columns - y)
        if inp.get((x, y)) != Some(&'#') {
            continue;
        }

        for n in 1..(inp.rows - x).min(inp.columns - y) {
            if inp.get((x + n, y)) == Some(&'#')
                && inp.get((x, y + n)) == Some(&'#')
                && inp.get((x + n, y + n)) == Some(&'#')
            {
                result += 1;
            }
        }
    }

    result
}

#[aoc(day03, part2)]
pub fn part2(inp: &Matrix<char>) -> usize {
    let mut result = 0;

    let mut seen = HashSet::new();

    for (x, y) in iproduct!(0..inp.rows - 1, 0..inp.columns - 1) {
        // square has top-left corner corner [x, y], then the others are:
        if inp.get((x, y)) != Some(&'#') {
            continue;
        }

        for (xn, yn) in iproduct!(0..inp.rows - x, 0..inp.columns - y) {
            if xn == 0 && yn == 0 {
                continue;
            }

            if xn > y {
                continue;
            }

            // clockwise rotation
            let mut points = vec![
                (x, y),
                (x + xn, y + yn),
                (x + xn + yn, y + yn - xn),
                (x + yn, y - xn),
            ];

            if points.iter().all(|&it| inp.get(it) == Some(&'#')) {
                points.sort_unstable();
                if seen.insert(points) {
                    result += 1;
                }
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "#..#\n\
                              .##.\n\
                              .##.\n\
                              #..#";

    const TEST_INPUT_P2: &str = "#..#..#\n\
                                 .......\n\
                                 .......\n\
                                 #..#..#\n\
                                 .......\n\
                                 .......\n\
                                 #..#..#";

    const TEST_INPUT_P2_2: &str = ".#...\n\
                                   ....#\n\
                                   .....\n\
                                   #....\n\
                                   ...#.";

    const TEST_INPUT_P2_3: &str = "....#..\n\
                                   .......\n\
                                   #......\n\
                                   .......\n\
                                   ......#\n\
                                   .......\n\
                                   ..#....";

    const TEST_INPUT_P2_4: &str = "..#....\n\
                                   ....#..\n\
                                   .#....#\n\
                                   ...#...\n\
                                   #....#.\n\
                                   ..#....\n\
                                   ....#..";

    const TEST_INPUT_P2_5: &str = "#.###\n\
                                   .##.#\n\
                                   ##.##\n\
                                   .#.#.\n\
                                   .##.#";

    const TEST_INPUT_P2_6: &str = "#######\n\
                                   #######\n\
                                   #######\n\
                                   #######\n\
                                   #######\n\
                                   #######\n\
                                   #######";

    const TEST_INPUT_P2_7: &str = "#...#\n\
                                   .....\n\
                                   .....\n\
                                   .....\n\
                                   #...#";

    #[test]
    fn test_part1() {
        let data = generate(TEST_INPUT);
        let res = part1(&data);
        assert_eq!(res, 2);
    }

    #[test]
    fn test_part2() {
        let data = generate(TEST_INPUT_P2);
        let res = part2(&data);
        assert_eq!(res, 6);
    }

    #[test]
    fn test_part2_2() {
        let data = generate(TEST_INPUT_P2_2);
        let res = part2(&data);
        assert_eq!(res, 1);
    }

    #[test]
    fn test_part2_3() {
        let data = generate(TEST_INPUT_P2_3);
        let res = part2(&data);
        assert_eq!(res, 1);
    }

    #[test]
    fn test_part2_4() {
        let data = generate(TEST_INPUT_P2_4);
        let res = part2(&data);
        assert_eq!(res, 6);
    }

    #[test]
    fn test_part2_5() {
        let data = generate(TEST_INPUT_P2_5);
        let res = part2(&data);
        assert_eq!(res, 5);
    }

    #[test]
    fn test_part2_6() {
        let data = generate(TEST_INPUT_P2_6);
        let res = part2(&data);
        assert_eq!(res, 196);
    }

    #[test]
    fn test_part2_7() {
        let data = generate(TEST_INPUT_P2_7);
        let res = part2(&data);
        assert_eq!(res, 1);
    }
}
