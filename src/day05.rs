use std::collections::HashSet;

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
use parse_display::{Display, FromStr};

#[derive(Display, FromStr, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Debug)]
pub enum Instruction {
    #[display("[{0}]")]
    Append(u8),

    #[display("[*{0}]")]
    Multiply(u8),

    #[display("[/{0}]")]
    Divide(u8),

    #[display("[{0}->{1}]")]
    Replace(u8, u8),

    #[display("[oct]")]
    Octal,

    #[display("[bksp]")]
    Backspace,
}

const fn dec_to_oct(mut n: u32) -> u32 {
    let mut result = 0;
    let mut place = 1u32;

    while n > 0 {
        result += (n % 8) * place;
        n /= 8;
        place *= 10;
    }

    result
}

const fn replace_digit(mut num: u16, from: u8, to: u8) -> u16 {
    const DIVISORS: [u16; 4] = [1_000, 100, 10, 1];
    let mut next = 0u16;

    let mut idx = 0;

    while idx < DIVISORS.len() {
        let divisor = DIVISORS[idx];
        let digit = num / divisor;
        next *= 10;
        next += if from as u16 == digit {
            to as u16
        } else {
            digit
        };

        num %= divisor;
        idx += 1;
    }

    next
}

impl Instruction {
    fn execute(&self, screen: u16) -> Option<u16> {
        match self {
            Self::Append(x) => (screen < 1_000).then(|| screen * 10 + u16::from(*x)),
            Self::Multiply(x) => {
                let next = screen.checked_mul(u16::from(*x))?;
                (next <= 9999).then_some(next)
            }
            Self::Divide(x) => Some(screen / u16::from(*x)),
            Self::Replace(x, y) => Some(replace_digit(screen, *x, *y)),
            Self::Octal => {
                (screen < 4096) // dec(4096) is the first 5-digit octal number
                    .then(|| u16::try_from(dec_to_oct(u32::from(screen))).ok())
                    .flatten()
            }
            Self::Backspace => Some(screen / 10),
        }
    }
}

#[aoc_generator(day05)]
pub fn generate(s: &str) -> Vec<Instruction> {
    s.split_ascii_whitespace()
        .filter_map(|it| it.parse::<Instruction>().ok())
        .collect()
}

#[aoc(day05, part1)]
pub fn part1(inp: &[Instruction]) -> u64 {
    let mut possibilities = HashSet::new();

    for comb in (1..=3).flat_map(|n| inp.iter().combinations_with_replacement(n)) {
        for perm in comb.iter().permutations(comb.len()) {
            let screen = perm
                .iter()
                .fold(0u16, |acc, it| it.execute(acc).unwrap_or_default());

            possibilities.insert(screen);
        }
    }

    possibilities.iter().fold(0, |acc, it| acc + u64::from(*it))
}

#[aoc(day05, part2)]
pub fn part2(inp: &[Instruction]) -> u64 {
    pathfinding::prelude::bfs_reach(0u16, |it| {
        inp.iter()
            .filter_map(|inst| inst.execute(*it))
            .collect_vec()
    })
    .fold(0, |acc, it| acc + u64::from(it))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT_P1: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_append() {
        let mut screen = 0;
        let inst = Instruction::Append(5);

        screen = inst.execute(screen).expect("valid inst");
        assert_eq!(screen, 5);

        screen = inst.execute(screen).expect("valid inst");
        assert_eq!(screen, 55);
    }

    #[test]
    fn test_multiply() {
        let mut screen = 5;
        let inst = Instruction::Multiply(5);

        screen = inst.execute(screen).expect("valid inst");
        assert_eq!(screen, 25);
    }

    #[test]
    fn test_divide() {
        let mut screen = 5;
        let inst = Instruction::Divide(2);

        screen = inst.execute(screen).expect("valid inst");
        assert_eq!(screen, 2);
    }

    #[test]
    fn test_replace() {
        let mut screen = 5;
        let inst = Instruction::Replace(5, 2);

        screen = inst.execute(screen).expect("valid inst");
        assert_eq!(screen, 2);
    }

    #[test]
    fn test_oct() {
        let mut screen = 123;
        let inst = Instruction::Octal;

        screen = inst.execute(screen).expect("valid inst");
        assert_eq!(screen, 173);
    }

    #[test]
    fn test_backspace() {
        let mut screen = 123;
        let inst = Instruction::Backspace;

        screen = inst.execute(screen).expect("valid inst");
        assert_eq!(screen, 12);
    }

    #[test]
    fn test_parse_replace_u8() {
        let inst = "[5->8]".parse::<Instruction>().expect("valid inst");
        assert_eq!(inst, Instruction::Replace(5, 8));
    }

    #[test]
    fn test_part1() {
        let data = generate(TEST_INPUT_P1);
        let res = part1(&data);
        assert_eq!(res, 4_268);
    }

    #[test]
    fn test_part2() {
        let data = generate(TEST_INPUT_P1);
        let res = part2(&data);
        assert_eq!(res, 35_332_647);
    }
}
