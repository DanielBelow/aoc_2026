use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

#[aoc_generator(day01)]
pub fn generate(s: &str) -> Vec<isize> {
    s.lines()
        .filter_map(|it| it.parse::<isize>().ok())
        .collect()
}

#[aoc(day01, part1)]
pub fn part1(inp: &[isize]) -> isize {
    let as_map = inp.iter().counts();

    as_map
        .iter()
        .sorted_unstable_by_key(|&(_, v)| v)
        .rev()
        .take(3)
        .map(|(&k, _)| k)
        .product()
}

#[aoc(day01, part2)]
pub fn part2(inp: &[isize]) -> isize {
    let as_map = inp.iter().counts();

    as_map
        .iter()
        .sorted_unstable_by_key(|&(_, v)| v)
        .take(3)
        .map(|(&k, _)| k)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "57\n\
                              57\n\
                              55\n\
                              57\n\
                              76\n\
                              78\n\
                              57\n\
                              45\n\
                              43\n\
                              78\n\
                              43\n\
                              76\n\
                              43\n\
                              78\n\
                              57\n\
                              45\n\
                              57\n\
                              76\n\
                              43\n\
                              43\n\
                              76";

    #[test]
    fn test_part1() {
        let data = generate(TEST_INPUT);
        let res = part1(&data);
        assert_eq!(res, 186276);
    }

    #[test]
    fn test_part2() {
        let data = generate(TEST_INPUT);
        let res = part2(&data);
        assert_eq!(res, 193050);
    }
}
