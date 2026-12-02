const COLOURS: &[u8; 6] = b"roygbv";

pub fn part1(input: &str) -> usize {
    let mut i = 0;
    for c in input.bytes() {
        i += 1;
        while COLOURS[i % COLOURS.len()] != c {
            i += 1;
        }
    }
    i
}

pub fn part2(input: &str) -> usize {
    let mut input: Vec<u8> = input.bytes().collect();
    input.sort_unstable_by_key(|c| {
        std::cmp::Reverse(crate::number_theory::wrap(
            COLOURS.iter().position(|b| b == c).unwrap(),
            1,
            COLOURS.len() + 1,
        ))
    });
    part1(&String::from_utf8(input).unwrap())
}

pub fn tests() {
    assert_eq!(part1("obbvb"), 16);
    assert_eq!(part1("roygbv"), 11);
    assert_eq!(part1("vbgyor"), 30);
    assert_eq!(part1("vvvvvv"), 35);
    assert_eq!(part2("rybryb"), 32);
    assert_eq!(part2("vrvbvg"), 33);
    assert_eq!(part2("groovyyoyo"), 55);
    assert_eq!(part2("roygbvroygbvroygbv"), 103);
}
