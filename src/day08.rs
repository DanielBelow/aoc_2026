use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
use parse_display::{Display, FromStr};

#[derive(Display, FromStr, Clone, Debug)]
#[display("Seed: {seed}\nPassword start: {pw_start}\nPassword length: {pw_length}")]
pub struct Input {
    seed: String,
    pw_start: usize,
    pw_length: usize,
}

#[aoc_generator(day08)]
pub fn generate(s: &str) -> Option<Input> {
    s.parse().ok()
}

#[aoc(day08, part1)]
pub fn part1(inp: &Input) -> String {
    generate_password(&inp.seed, inp.pw_start - 1, inp.pw_length)
}

#[aoc(day08, part2)]
pub fn part2(inp: &Input) -> String {
    let start = inp.pw_start + 100_000_000_000_000 - 1;
    generate_password(&inp.seed, start, inp.pw_length)
}

fn generate_password(seed: &str, pw_start: usize, pw_len: usize) -> String {
    let bytes = seed.as_bytes();
    let res = (0..pw_len)
        .map(|offset| char_at(bytes, pw_start + offset))
        .collect_vec();

    String::from_utf8(res).expect("valid str")
}

const fn char_at(seed: &[u8], mut index: usize) -> u8 {
    if let [only] = seed {
        return *only;
    }

    // block n starts at n * (n - 1) / 2
    // block n -> 8 * block_start + 1, an odd square number
    //         -> 8 * (block_start * (block_start - 1) / 2) + 1
    //         -> 4 * block_start^2 - 4 * block_start + 1
    //         -> (2 * block_start - 1)^2
    // map block starts 0, 1, 3, 6, 10, ... -> 1^2, 3^2, 5^2, 7^2, 9^2, ...
    //
    let seed_len = seed.len();
    while index >= seed_len {
        let index_in_appended_blocks = index - seed_len;
        let block_number = (8 * index_in_appended_blocks + 1).isqrt().div_ceil(2);
        let offset_in_block = index_in_appended_blocks - block_number * (block_number - 1) / 2;
        // block n takes n characters from index n - 1
        // last index in that block is (n - 1) + (n - 1) -> 2n - 2
        index = 2 * block_number - 2 - offset_in_block;
    }

    seed[index]
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "Seed: abcde\n\
                              Password start: 60\n\
                              Password length: 8";

    #[test]
    fn test_part1() {
        let data = generate(TEST_INPUT).expect("valid data");
        let res = part1(&data);
        assert_eq!(res, "dceacbed".to_string());
    }

    #[test]
    fn test_part2() {
        let data = generate(TEST_INPUT).expect("valid data");
        let res = part2(&data);
        assert_eq!(res, "edebcaac".to_string());
    }
}
