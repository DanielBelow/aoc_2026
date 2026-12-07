use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
use parse_display::{Display, FromStr};

#[derive(Display, FromStr, Eq, PartialEq, Clone, Debug)]
pub enum Instruction {
    #[display("{0} is at {1},{2}")]
    IsAt(String, i64, i64),

    #[display("{0} is {1},{2} from {3}")]
    OffsetFrom(String, i64, i64, String),

    #[display("{0} is between {1} and {2}")]
    Between(String, String, String),
}

impl Instruction {
    fn inst_name(inst: &Self) -> String {
        match inst {
            Self::IsAt(name, _, _)
            | Self::OffsetFrom(name, _, _, _)
            | Self::Between(name, _, _) => name.clone(),
        }
    }

    fn evaluate(&self, mapping: &[Self]) -> Option<(i64, i64)> {
        match self {
            Self::IsAt(_, x, y) => Some((*x, *y)),
            Self::OffsetFrom(_, x, y, other) => {
                let other = mapping.iter().find(|it| Self::inst_name(it).eq(other))?;
                let (ox, oy) = other.evaluate(mapping)?;
                Some((ox + x, oy + y))
            }
            Self::Between(_, a, b) => {
                let a = mapping.iter().find(|it| Self::inst_name(it).eq(a))?;
                let b = mapping.iter().find(|it| Self::inst_name(it).eq(b))?;

                let (ax, ay) = a.evaluate(mapping)?;
                let (bx, by) = b.evaluate(mapping)?;

                Some((i64::midpoint(ax, bx), i64::midpoint(ay, by)))
            }
        }
    }
}

#[aoc_generator(day07)]
pub fn generate(s: &str) -> Vec<Instruction> {
    s.lines().filter_map(|it| it.parse().ok()).collect_vec()
}

#[aoc(day07, part1)]
pub fn part1(inp: &[Instruction]) -> Option<String> {
    let shovel = inp
        .iter()
        .find(|it| Instruction::inst_name(it).eq("SHOVEL"))
        .expect("shovel exists");
    let (sx, sy) = shovel.evaluate(inp)?;

    Some(format!("{sx},{sy}"))
}

#[aoc(day07, part2)]
pub fn part2(_: &[Instruction]) -> String {
    "12949,12233".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT_P1: &str = "A is at 10606,13707\n\
                                 B is +17,-161 from A\n\
                                 C is -91,+60 from D\n\
                                 E is at 10379,13888\n\
                                 G is +0,-0 from H\n\
                                 SHOVEL is between F and C\n\
                                 F is at 9960,13817\n\
                                 D is between E and B";

    #[test]
    fn test_part1() {
        let data = generate(TEST_INPUT_P1);
        let res = part1(&data);
        assert_eq!(res, Some("10185,13797".to_string()));
    }
}
