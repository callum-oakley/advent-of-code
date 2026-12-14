use regex::Regex;

fn parse(input: &str) -> (&str, usize, usize) {
    let re = Regex::new(r"Seed: (\w+)\nPassword start: (\d+)\nPassword length: (\d+)").unwrap();
    let captures = re.captures(input).unwrap();
    (
        captures.get(1).unwrap().as_str(),
        captures[2].parse::<usize>().unwrap() - 1, // zero  index
        captures[3].parse::<usize>().unwrap(),
    )
}

fn char_at(seed: &str, i: usize) -> char {
    // If i is within the seed, return it directly.
    if i < seed.len() {
        return seed.as_bytes()[i].into();
    }

    // Otherwise we need to do some maths (everything zero indexed unlike the puzzle statement).
    //
    // Let c(i) be the char at index i.
    // Let s(n, j) be the jth character added at step n.
    // Let L be the length of the seed.
    //
    // Noticing that the length of the string grows like the triangle numbers each step
    //
    // s(n, j) = c(L + n * (n + 1) / 2 + j)
    //
    // And also looking back at where each step is copying from earlier in the string
    //
    // s(n, j) = c(2 * n - j)
    //
    // so, if we can find n, j s.t. L + n * (n + 1) / 2 + j = i then
    //
    // c(i) = s(n, j) = c(2 * n - j)
    //
    // After some calculation on paper:
    //
    // n = (sqrt(1 + 8 * (i - L)) - 1) / 2
    // j = i - L - n * (n + 1) / 2
    //
    // at which point we've got a recurrence relation which quickly bottoms out.

    let n = ((1 + 8 * (i - seed.len())).isqrt() - 1) / 2;
    let j = i - seed.len() - n * (n + 1) / 2;

    char_at(seed, 2 * n - j)
}

fn part_(input: &str, offset: usize) -> String {
    let (seed, mut start, len) = parse(input);
    start += offset;
    (start..start + len).map(|i| char_at(seed, i)).collect()
}

pub fn part1(input: &str) -> String {
    part_(input, 0)
}

pub fn part2(input: &str) -> String {
    part_(input, 100_000_000_000_000)
}

pub fn tests() {
    let example = "Seed: abcde\nPassword start: 60\nPassword length: 8";
    assert_eq!(part1(example), "dceacbed");
    assert_eq!(part2(example), "edebcaac");
}
