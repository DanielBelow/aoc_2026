use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

#[aoc_generator(day04)]
pub fn generate(s: &str) -> Vec<String> {
    s.lines().map(std::string::ToString::to_string).collect()
}

fn min_required_sequence(insts: &[u8]) -> usize {
    (1..=insts.len())
        .find(|&chunk_size| has_pattern_of_length(insts, chunk_size))
        .unwrap_or_default()
}

fn has_pattern_of_length(expected: &[u8], chunk_size: usize) -> bool {
    (0..chunk_size).all(|chunk| {
        expected
            .iter()
            .skip(chunk)
            .step_by(chunk_size)
            .filter(|&&c| c != b'?')
            .unique()
            .count()
            <= 1
    })
}

#[aoc(day04, part1)]
pub fn part1(inp: &[String]) -> usize {
    inp.iter()
        .fold(0usize, |acc, it| acc + min_required_sequence(it.as_bytes()))
}

#[aoc(day04, part2)]
pub fn part2(inp: &[String]) -> usize {
    let single_inst = inp.iter().join("");

    assert!(!single_inst.contains(' '));
    assert!(!single_inst.contains('\n'));

    min_required_sequence(single_inst.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT_P1: &str = "rgbrgbrgbr\n\
                                 ?rv\n\
                                 ??bg?v??\n\
                                 ??b?????\n\
                                 o??v???y\n\
                                 ???";

    const TEST_INPUT_P2: &str = "rro??\n\
                                 ?g\n\
                                 ?g???\n\
                                 ??r?????\n\
                                 ??g?\n\
                                 ??\n\
                                 yy?v?o\n\
                                 ???v\n\
                                 b?g??\n\
                                 ?y??v?or\n\
                                 ????r?o\n\
                                 ??\n\
                                 ?????\n\
                                 ?r??v?r";

    #[test]
    fn test_simple_pat() {
        let data = generate("???");
        let res = part1(&data);
        assert_eq!(res, 1);
    }

    #[test]
    fn test_simple_pat_2() {
        let data = generate("rgbrgbrgbr");
        let res = part1(&data);
        assert_eq!(res, 3);
    }

    #[test]
    fn test_part1() {
        let data = generate(TEST_INPUT_P1);
        let res = part1(&data);
        assert_eq!(res, 16);
    }

    #[test]
    fn test_part2() {
        let data = generate(TEST_INPUT_P2);
        let res = part2(&data);
        assert_eq!(res, 16);
    }
}
