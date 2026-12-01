use std::cmp::Reverse;

use crate::{freqs::Freqs, part::Part};

fn part_(part: Part, input: &str) -> u32 {
    let freqs = input
        .split_whitespace()
        .map(|id| id.parse().unwrap())
        .freqs();

    let mut ids: Vec<u32> = freqs.keys().copied().collect();
    match part {
        Part::One => ids.sort_unstable_by_key(|id| Reverse(freqs[id])),
        Part::Two => ids.sort_unstable_by_key(|id| freqs[id]),
    }

    ids[0..3].iter().product()
}

pub fn part1(input: &str) -> u32 {
    part_(Part::One, input)
}

pub fn part2(input: &str) -> u32 {
    part_(Part::Two, input)
}

pub fn tests() {
    let example = "57 57 55 57 76 78 57 45 43 78 43 76 43 78 57 45 57 76 43 43 76";
    assert_eq!(part1(example), 186_276);
    assert_eq!(part2(example), 193_050);
}
