use std::cmp::Ordering;

use regex::Regex;

struct Instruction {
    sign: i64,
    a: i64,
    cond: Option<(Ordering, i64)>,
}

fn parse(input: &str) -> Vec<Instruction> {
    let plus = Regex::new(r"acc = acc \+ (-?\d+)").unwrap();
    let minus = Regex::new(r"acc = (-?\d+) - acc").unwrap();
    let cond = Regex::new(r"if acc (<|>) (-?\d+)").unwrap();

    input
        .lines()
        .map(|line| {
            let (sign, a) = if let Some(captures) = plus.captures(line) {
                (1, captures[1].parse::<i64>().unwrap())
            } else if let Some(captures) = minus.captures(line) {
                (-1, captures[1].parse::<i64>().unwrap())
            } else {
                unreachable!()
            };

            let cond = cond.captures(line).map(|captures| {
                (
                    match &captures[1] {
                        "<" => Ordering::Less,
                        ">" => Ordering::Greater,
                        _ => unreachable!(),
                    },
                    captures[2].parse::<i64>().unwrap(),
                )
            });

            Instruction { sign, a, cond }
        })
        .collect()
}

fn run(instructions: &[Instruction], mut acc: i64) -> i64 {
    for instruction in instructions {
        if instruction.cond.is_none_or(|(ord, b)| acc.cmp(&b) == ord) {
            acc = instruction.sign * acc + instruction.a;
        }
    }
    acc
}

pub fn part1(input: &str) -> i64 {
    run(&parse(input), 2026)
}

fn preimage(instruction: &Instruction, (low, high): (i64, i64)) -> Vec<(i64, i64)> {
    let (pre_low, pre_high) = if instruction.sign.is_negative() {
        (instruction.a - high, instruction.a - low)
    } else {
        (low - instruction.a, high - instruction.a)
    };

    if let Some((ord, b)) = instruction.cond {
        let mut res = Vec::new();

        if low.cmp(&b) != ord && high.cmp(&b) != ord {
            res.push((low, high));
        } else if low.cmp(&b) != ord {
            res.push((low, b));
        } else if high.cmp(&b) != ord {
            res.push((b, high));
        }

        if pre_low.cmp(&b) == ord && pre_high.cmp(&b) == ord {
            res.push((pre_low, pre_high));
        } else if pre_low.cmp(&b) == ord {
            res.push((pre_low, b - 1));
        } else if pre_high.cmp(&b) == ord {
            res.push((b + 1, pre_high));
        }

        res
    } else {
        vec![(pre_low, pre_high)]
    }
}

pub fn part2(input: &str) -> i64 {
    let instructions = parse(input);

    let mut ranges = Vec::from([(2026, 2026)]);
    for instruction in instructions.iter().rev() {
        let mut preimages: Vec<(i64, i64)> = ranges
            .into_iter()
            .flat_map(|range| preimage(instruction, range))
            .collect();
        preimages.sort_unstable();

        // Merge contiguous ranges.
        ranges = Vec::new();
        let (mut low, mut high) = preimages[0];
        for (l, h) in preimages.into_iter().skip(1) {
            if l <= high + 1 {
                high = high.max(h);
            } else {
                ranges.push((low, high));
                (low, high) = (l, h);
            }
        }
        ranges.push((low, high));
    }

    ranges.into_iter().map(|(low, high)| high + 1 - low).sum()
}

pub fn tests() {
    let example = concat!(
        "acc = acc + 48 if acc < 460\n",
        "acc = 1538 - acc\n",
        "acc = 2109 - acc if acc > 1055\n",
        "acc = acc + 513\n",
        "acc = acc + -8 if acc > 1554\n",
        "acc = 3937 - acc\n",
        "acc = 4773 - acc if acc > 2385\n",
        "acc = acc + 1 if acc > 2380\n",
        "acc = 4765 - acc if acc < 2382\n",
        "acc = acc + -1 if acc < 2384\n",
        "acc = 4769 - acc if acc < 2385\n",
        "acc = acc + -359\n",
    );
    assert_eq!(part1(example), 3545);
    assert_eq!(part2(example), 40);
}
