use crate::part::Part;

#[derive(Clone, Copy)]
enum Button {
    App(char),
    Mul(u64),
    Div(u64),
    Rep(char, char),
    Oct,
    Bksp,
}

impl Button {
    fn apply(self, n: u64) -> u64 {
        match self {
            Button::App(a) => {
                let mut s = n.to_string();
                s.push(a);
                s.parse().unwrap()
            }
            Button::Mul(a) => n * a,
            Button::Div(a) => n / a,
            Button::Rep(a, b) => n.to_string().replace(a, &b.to_string()).parse().unwrap(),
            Button::Oct => format!("{n:o}").parse().unwrap(),
            Button::Bksp => {
                let mut s = n.to_string();
                s.pop();
                if s.is_empty() {
                    s = String::from("0");
                }
                s.parse().unwrap()
            }
        }
    }
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|b| match b.as_bytes() {
            &[b'[', a, b']'] => Button::App(char::from(a)),
            &[b'[', b'*', a, b']'] => Button::Mul(char::from(a).to_digit(10).unwrap().into()),
            &[b'[', b'/', a, b']'] => Button::Div(char::from(a).to_digit(10).unwrap().into()),
            &[b'[', a, b'-', b'>', b, b']'] => Button::Rep(a.into(), b.into()),
            b"[oct]" => Button::Oct,
            b"[bksp]" => Button::Bksp,
            _ => unreachable!(),
        })
        .collect()
}

fn part_(part: Part, input: &str) -> u64 {
    #[derive(Clone, Copy)]
    struct State {
        number: u64,
        steps: usize,
    }

    let buttons = parse(input);

    crate::search::breadth_first(
        State {
            number: 0,
            steps: 0,
        },
        |&State { number, steps }, push| {
            if steps < 3 || part == Part::Two {
                for &button in &buttons {
                    let n = button.apply(number);
                    if n < 10000 {
                        push(State {
                            number: n,
                            steps: steps + 1,
                        });
                    }
                }
            }
        },
        crate::search::hash_filter(|state: &State| state.number),
    )
    .map(|state| state.number)
    .sum()
}

pub fn part1(input: &str) -> u64 {
    part_(Part::One, input)
}

pub fn part2(input: &str) -> u64 {
    part_(Part::Two, input)
}

pub fn tests() {
    let example = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    assert_eq!(part1(example), 4268);
    assert_eq!(part2(example), 35_332_647);
}
