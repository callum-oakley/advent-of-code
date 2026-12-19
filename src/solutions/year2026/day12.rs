use std::collections::HashMap;

use regex::Regex;

use crate::grid::{Adjacent, E, Grid, N, S, Vector, W};

struct Room {
    recursive: Grid<char>,
    mundane: Grid<bool>,
}

/// A position in a recursive room is a list of vectors: one for each of the room's layers.
type Position = Vec<Vector>;

/// A map from one position, to the positions that can be reached from there, along with the number
/// of steps that takes.
type DistMap = HashMap<Position, Vec<(Position, usize)>>;

fn parse(input: &str) -> HashMap<char, Room> {
    let id_re = Regex::new("Room \"(.)\":").unwrap();

    input
        .split("\n\n\n")
        .map(|s| {
            let mut blocks = s.split("\n\n");
            let id = id_re.captures(blocks.next().unwrap()).unwrap()[1]
                .chars()
                .next()
                .unwrap();
            let recursive = Grid::parse(blocks.next().unwrap(), |_, c| c);
            let mundane = Grid::parse(blocks.next().unwrap(), |_, c| c == '#');
            assert!(blocks.next().is_none());
            (id, Room { recursive, mundane })
        })
        .collect()
}

fn prepend(head: Vector, tail: &[Vector]) -> Position {
    std::iter::once(head).chain(tail.iter().copied()).collect()
}

fn on_edge(size: Vector, v: Vector, edge: Vector) -> bool {
    (edge == N && v.y == 0)
        || (edge == S && v.y == size.y - 1)
        || (edge == W && v.x == 0)
        || (edge == E && v.x == size.x - 1)
}

fn door_edge(size: Vector, p: &[Vector]) -> Option<Vector> {
    [N, E, S, W]
        .into_iter()
        .find(|&e| p.iter().all(|&v| on_edge(size, v, e)))
}

fn mundane_dists(room: &Room) -> DistMap {
    let mut d: DistMap = HashMap::new();
    for start in room
        .mundane
        .keys()
        .filter(|&v| !room.mundane[v] && door_edge(room.mundane.size, &[v]).is_some())
    {
        for (v, steps) in crate::search::breadth_first(
            (start, 0),
            |&(v, steps), push| {
                for a in v.adjacent4() {
                    if room.mundane.get(a) == Some(&false) {
                        push((a, steps + 1));
                    }
                }
            },
            crate::search::hash_filter(|&(v, _): &(Vector, usize)| v),
        ) {
            if v != start && door_edge(room.mundane.size, &[v]).is_some() {
                d.entry(vec![start]).or_default().push((vec![v], steps));
            }
        }
    }
    d
}

fn recursive_dists(room: &Room, below: &HashMap<char, DistMap>) -> DistMap {
    let size = room.recursive.size;
    let mut d: DistMap = HashMap::new();
    for upper_start in room.recursive.keys() {
        for lower_start in below[&room.recursive[upper_start]].keys() {
            let edge = door_edge(size, lower_start).unwrap();
            if !on_edge(size, upper_start, edge) {
                continue;
            }
            let start = prepend(upper_start, lower_start);
            for (p, steps) in crate::search::dijkstra(
                (start.clone(), 0),
                |&(ref p, steps), push| {
                    // We can either travel through a room...
                    if let Some(dests) = below[&room.recursive[p[0]]].get(&p[1..]) {
                        for &(ref q, s) in dests {
                            push((prepend(p[0], q), steps + s));
                        }
                    }

                    // ...or attempt to step in to an adjacent room
                    let edge = door_edge(size, &p[1..]).unwrap();
                    let upper = p[0] + edge;
                    if 0 <= upper.x && upper.x < size.x && 0 <= upper.y && upper.y < size.y {
                        let mut q = Vec::from([p[0] + edge]);
                        q.extend(p[1..].iter().map(|&(mut v)| {
                            if [N, S].contains(&edge) {
                                v.y = size.y - 1 - v.y;
                            } else {
                                v.x = size.x - 1 - v.x;
                            }
                            v
                        }));
                        push((q, steps + 1));
                    }
                },
                crate::search::hash_filter(|(p, _): &(Position, usize)| p.clone()),
                |&(_, steps)| steps,
            ) {
                if p != start && door_edge(size, &p).is_some() {
                    d.entry(start.clone()).or_default().push((p, steps));
                }
            }
        }
    }
    d
}

pub fn part1(input: &str) -> usize {
    let rooms = parse(input);
    let size = rooms[&'T'].mundane.size;

    let mut dists: HashMap<char, DistMap> = rooms
        .iter()
        .map(|(&id, room)| (id, mundane_dists(room)))
        .collect();

    for _ in 0..=8 {
        dists = rooms
            .iter()
            .map(|(&id, room)| (id, recursive_dists(room, &dists)))
            .collect();
    }

    dists[&'T']
        .iter()
        .filter(|(start, _)| door_edge(size, start) == Some(W))
        .flat_map(|(_, d)| d)
        .filter(|(end, _)| door_edge(size, end) == Some(E))
        .map(|&(_, dist)| dist)
        .min()
        .unwrap()
}

pub fn tests() {
    let example = concat!(
        "Room \"T\":\n\n",
        "92tt9\n2929t\nTTt2T\nttt29\n99t9t\n\n",
        "##.##\n##..#\n..#..\n#...#\n##.##\n\n\n",
        "Room \"t\":\n\n",
        "t9tt9\n9t2tt\nt9t9t\ntt22t\n9tt29\n\n",
        "##.##\n##..#\n..#..\n#..##\n##.##\n\n\n",
        "Room \"9\":\n\n",
        "92229\nttt9t\nt2ttt\nt9t29\n9tt9t\n\n",
        "##.##\n###.#\n..#..\n#.###\n##.##\n\n\n",
        "Room \"2\":\n\n",
        "92299\n222t2\n222t2\n9t222\n29229\n\n",
        "##.##\n#..##\n..#..\n##..#\n##.##\n",
    );
    assert_eq!(part1(example), 19_472_200);
}
