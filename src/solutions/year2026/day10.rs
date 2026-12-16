use std::collections::HashMap;

use crate::grid::{E, Grid, N, S, Vector, W};

struct Group {
    robots: Vec<Vector>,
    shelters: Vec<Vector>,
    grid: Grid<bool>,
}

fn parse(input: &str) -> impl Iterator<Item = Group> {
    input.split("\n\n").map(|group| {
        let mut robots = Vec::new();
        let mut shelters = Vec::new();
        let grid = Grid::parse(group, |v, tile| match tile {
            '#' => true,
            '.' => false,
            '@' => {
                robots.push(v);
                false
            }
            'S' => {
                shelters.push(v);
                false
            }
            _ => unreachable!(),
        });

        Group {
            robots,
            shelters,
            grid,
        }
    })
}

fn step(grid: &Grid<bool>, robot: Vector, dir: Vector) -> Vector {
    if grid.get(robot + dir) == Some(&false) {
        robot + dir
    } else {
        robot
    }
}

fn distance_to_shelter(grid: &Grid<bool>, robot: Vector, shelters: &[Vector]) -> usize {
    struct State {
        robot: Vector,
        steps: usize,
    }
    crate::search::breadth_first(
        State { robot, steps: 0 },
        |&State { robot, steps }, push| {
            for dir in [N, W, E, S] {
                push(State {
                    robot: step(grid, robot, dir),
                    steps: steps + 1,
                });
            }
        },
        crate::search::hash_filter(|&State { robot, .. }| robot),
    )
    .find(|&State { robot, .. }| shelters.contains(&robot))
    .unwrap()
    .steps
}

pub fn part1(input: &str) -> usize {
    parse(input)
        .map(|group| {
            group
                .robots
                .iter()
                .map(|&robot| distance_to_shelter(&group.grid, robot, &group.shelters))
                .sum::<usize>()
        })
        .product()
}

pub fn part2(input: &str) -> usize {
    parse(input)
        .map(
            |Group {
                 robots,
                 shelters,
                 grid,
             }| {
                struct State {
                    robots: Vec<Vector>,
                    steps: usize,
                }
                let mut cache = HashMap::new();
                crate::search::a_star(
                    State { robots, steps: 0 },
                    |State { robots, steps }, push| {
                        for dir in [N, W, E, S] {
                            push(State {
                                robots: robots.iter().map(|&r| step(&grid, r, dir)).collect(),
                                steps: steps + 1,
                            });
                        }
                    },
                    crate::search::hash_filter(|State { robots, .. }| robots.clone()),
                    |State { steps, .. }| *steps,
                    |State { robots, .. }| {
                        robots
                            .iter()
                            .map(|&robot| {
                                if let Some(&dist) = cache.get(&robot) {
                                    return dist;
                                }
                                let dist = distance_to_shelter(&grid, robot, &shelters);
                                cache.insert(robot, dist);
                                dist
                            })
                            .max()
                            .unwrap()
                    },
                )
                .find(|State { robots, .. }| robots.iter().all(|&robot| shelters.contains(&robot)))
                .unwrap()
                .steps
            },
        )
        .product()
}

pub fn tests() {
    let example = concat!(
        "###################\n",
        "#@#...#@....#@....#\n",
        "#.#.#.#.###.#.#####\n",
        "#...#.#.#.#.#.#...#\n",
        "#.#####.#.#.#.#.#.#\n",
        "#....S#...#S#...#S#\n",
        "###################\n",
        "\n",
        "#########################\n",
        "#@..#.#@....#@..#.#@....#\n",
        "#.###.#.#####.#.#.#####.#\n",
        "#.....#.#...#.#.#.#.#...#\n",
        "#####.#.#.###.###.#.#.###\n",
        "#....S#....S#....S#....S#\n",
        "#########################\n",
        "\n",
        "#########################\n",
        "#@..#...#@....#.#@......#\n",
        "#.#.#.#.#.#####.#.#.#####\n",
        "#.#...#.#.#.....#.#.....#\n",
        "#.#######.#.###.#.#####.#\n",
        "#...#...#.#...#.#.#...#.#\n",
        "#.#.#.###.###.#.#.###.#.#\n",
        "#.#....S#.....#S#...#..S#\n",
        "#########################\n",
    );
    assert_eq!(part1(example), 48384);
    assert_eq!(part2(example), 21 * 16 * 34);
}
