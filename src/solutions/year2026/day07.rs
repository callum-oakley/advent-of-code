use z3::{Solver, ast::Int};

fn int(name: &str, i: usize) -> Int {
    Int::new_const(format!("{name}_{i}"))
}

fn part_(input: &str, target: &str) -> String {
    let solver = Solver::new();
    for line in input.lines() {
        match line.split_whitespace().collect::<Vec<_>>()[..] {
            [a, "is", "at", p] => {
                for i in [0, 1] {
                    solver.assert(int(a, i).eq(crate::cast::str_to_vector(p)[i]));
                }
            }
            [a, "is", p, "from", b] => {
                for i in [0, 1] {
                    solver.assert(int(a, i).eq(crate::cast::str_to_vector(p)[i] + int(b, i)));
                }
            }
            [a, "is", "between", b, "and", c] => {
                for i in [0, 1] {
                    solver.assert((int(a, i) * 2).eq(int(b, i) + int(c, i)));
                }
            }
            _ => unreachable!(),
        }
    }

    let solutions: Vec<_> = solver
        .solutions([int(target, 0), int(target, 1)], true)
        .collect();
    assert_eq!(solutions.len(), 1);
    let [x, y] = &solutions[0];

    format!("{x},{y}")
}

pub fn part1(input: &str) -> String {
    part_(input, "SHOVEL")
}

pub fn part2(input: &str) -> String {
    part_(input, "X")
}

pub fn tests() {
    let example = concat!(
        "A is at 10606,13707\n",
        "B is +17,-161 from A\n",
        "C is -91,+60 from D\n",
        "E is at 10379,13888\n",
        "G is +0,-0 from H\n",
        "SHOVEL is between F and C\n",
        "F is at 9960,13817\n",
        "D is between E and B\n",
    );
    assert_eq!(part1(example), "10185,13797");
}
