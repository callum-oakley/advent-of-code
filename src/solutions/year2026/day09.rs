use std::{collections::HashMap, sync::LazyLock};

use crate::{
    grid::{E, Grid, N, S, Vector, W, Z},
    part::Part,
};

static TILES: LazyLock<HashMap<char, Vec<Vector>>> = LazyLock::new(|| {
    HashMap::from([
        ('#', vec![]),
        ('.', vec![]),
        ('|', vec![N, S]),
        ('-', vec![W, E]),
        ('F', vec![E, S]),
        ('7', vec![W, S]),
        ('L', vec![N, E]),
        ('J', vec![N, W]),
    ])
});

fn print_time(board: &Grid<char>) -> i64 {
    board
        .iter()
        .map(|(v, &tile)| {
            let base = match tile {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };
            base * (1 + v.y + 1000 * v.x)
        })
        .sum()
}

fn get_possible_tiles(board: &Grid<char>, v: Vector) -> Vec<char> {
    "|-F7LJ"
        .chars()
        .filter(|&tile| {
            [N, W, E, S].into_iter().all(|dir| {
                if TILES[&tile].contains(&dir) {
                    board
                        .get(v + dir)
                        .is_some_and(|&a| a == '.' || TILES[&a].iter().any(|c| c + dir == Z))
                } else {
                    board
                        .get(v + dir)
                        .is_none_or(|a| !TILES[a].iter().any(|c| c + dir == Z))
                }
            })
        })
        .collect()
}

fn has_loop(board: &Grid<char>, start: Vector) -> bool {
    let mut step = TILES[&board[start]][0];
    let mut v = start + step;
    loop {
        if v == start {
            return true;
        }
        if board[v] == '.' {
            return false;
        }
        // Avoid stepping back the way we came.
        step = *TILES[&board[v]].iter().find(|&&dir| dir != -step).unwrap();
        v += step;
    }
}

fn part_(part: Part, input: &str) -> i64 {
    let mut board = Grid::parse(input, |_, c| c);

    loop {
        let mut modified = false;
        for v in board.keys() {
            if board[v] != '.' {
                continue;
            }

            let mut possible_tiles = get_possible_tiles(&board, v);

            if part == Part::Two && possible_tiles.len() > 1 {
                possible_tiles.retain(|&tile| {
                    // Try inserting this tile and seeing if it results in a loop.
                    board[v] = tile;
                    if let Some(dir) = TILES[&tile].iter().find(|&&dir| board[v + dir] == '.') {
                        let possible_tiles = get_possible_tiles(&board, v + dir);
                        if possible_tiles.len() == 1 {
                            board[v + dir] = possible_tiles[0];
                            let valid = !has_loop(&board, v);
                            board[v + dir] = '.';
                            board[v] = '.';
                            return valid;
                        }
                    }
                    board[v] = '.';
                    true
                });
            }

            if possible_tiles.len() == 1 {
                board[v] = possible_tiles[0];
                modified = true;
            }
        }
        if !modified {
            return print_time(&board);
        }
    }
}

pub fn part1(input: &str) -> i64 {
    part_(Part::One, input)
}

pub fn part2(input: &str) -> i64 {
    part_(Part::Two, input)
}

pub fn tests() {
    let example0 = "...#..\n......\nF...F.\nL..7..\n......\n...#..";
    let example1 = "F-7\n|#|\nL-J";
    let example2 = concat!(
        "..........\n",
        ".|.F..|...\n",
        "..|....-..\n",
        "...L.F-..J\n",
        "L...#...-.\n",
        ".....-...|\n",
        "..7#L..|..\n",
        "|.........\n",
        "..||..-.-.\n",
        "..........\n",
    );

    assert_eq!(part1(example0), 290_521);
    assert_eq!(part1(example1), 50_104);
    assert_eq!(part1(example2), 1_853_455);
    assert_eq!(part2(example0), 662_985);
    assert_eq!(part2(example2), 2_663_193);
}
