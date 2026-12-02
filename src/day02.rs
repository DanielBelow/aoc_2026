use std::cmp::Ordering;

use aoc_runner_derive::aoc;
use itertools::Itertools;

fn get_distance(from: char, to: char) -> Option<usize> {
    const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

    let from_idx = PATTERN.iter().position(|it| *it == from)?;
    let to_idx = PATTERN.iter().position(|it| *it == to)?;

    let dist = match from_idx.cmp(&to_idx) {
        Ordering::Greater => PATTERN.len() - from_idx + to_idx,
        Ordering::Equal => PATTERN.len(),
        Ordering::Less => to_idx - from_idx,
    };

    Some(dist)
}

fn sum_of_distances(inp: &str) -> Option<usize> {
    let mut result = 0;

    let mut current_char = 'r';
    for c in inp.chars() {
        let dist = get_distance(current_char, c)?;
        result += dist;
        current_char = c;
    }

    Some(result)
}

#[aoc(day02, part1)]
pub fn part1(inp: &str) -> Option<usize> {
    sum_of_distances(inp)
}

#[aoc(day02, part2)]
pub fn part2(inp: &str) -> Option<usize> {
    // priority characters (PATTERN.rotate_left(1).reverse())
    const PRIORITIES: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];

    let mut freqs = inp.chars().counts();

    let mut result = 0;

    let mut cur_char = *PRIORITIES.iter().find(|it| freqs.contains_key(it))?;
    while !freqs.is_empty() {
        if let Some(next_best_char) = PRIORITIES.iter().find(|it| freqs.contains_key(*it)) {
            result += get_distance(cur_char, *next_best_char)?;
            cur_char = *next_best_char;
        }

        let occurrences = freqs.remove(&cur_char);

        // each character transitions to itself (occurrences - 1) times
        result += (occurrences.unwrap_or(1) - 1) * 6;
    }

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let inputs = [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];

        for (inp, exp) in inputs {
            let res = part1(inp);
            assert_eq!(res, Some(exp));
        }
    }

    #[test]
    fn test_part2() {
        let inputs = [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        for (inp, exp) in inputs {
            let res = part2(inp);
            assert_eq!(res, Some(exp));
        }
    }
}
