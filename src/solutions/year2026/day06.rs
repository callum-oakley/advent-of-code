use std::collections::{HashMap, HashSet};

use num::integer::Roots;

use crate::grid::{Grid, N, Vector, W, Z};

fn parse(input: &str) -> HashMap<usize, Vec<usize>> {
    let mut wires: HashMap<usize, Vec<usize>> = HashMap::new();
    for line in input.lines() {
        let (a, bs) = line.split_once('-').unwrap();
        let a = a.parse().unwrap();
        for b in bs.split(',') {
            let b = b.parse().unwrap();
            wires.entry(a).or_default().push(b);
            wires.entry(b).or_default().push(a);
        }
    }
    wires
}

fn assemble(wires: &HashMap<usize, Vec<usize>>) -> Grid<usize> {
    let side_len = i64::try_from(wires.len().sqrt()).unwrap();
    let mut grid: Grid<Option<usize>> = Grid::new(None, Vector::new(side_len, side_len));

    // First find a corner to arbitrarily place at Z.
    let corner = *wires.keys().find(|&&pos| wires[&pos].len() == 2).unwrap();
    grid[Z] = Some(corner);

    let mut fixed = HashSet::from([corner]);

    // Now the position of every other light can be fixed. Start by filling the top edge...
    for x in 1..grid.size.x {
        let pos = Vector::new(x, 0);
        let id = *wires[&grid[pos + W].unwrap()]
            .iter()
            .find(|&&id| !fixed.contains(&id) && wires[&id].len() < 4)
            .unwrap();
        grid[pos] = Some(id);
        fixed.insert(id);
    }

    // ...then the left side...
    for y in 1..grid.size.y {
        let pos = Vector::new(0, y);
        let id = *wires[&grid[pos + N].unwrap()]
            .iter()
            .find(|&&id| !fixed.contains(&id) && wires[&id].len() < 4)
            .unwrap();
        grid[pos] = Some(id);
        fixed.insert(id);
    }

    // ...and finally the interior.
    for y in 1..grid.size.y {
        for x in 1..grid.size.x {
            let pos = Vector::new(x, y);
            let wires_w: HashSet<usize> = wires[&grid[pos + W].unwrap()]
                .iter()
                .copied()
                .filter(|&id| !fixed.contains(&id))
                .collect();
            let wires_n: HashSet<usize> = wires[&grid[pos + N].unwrap()]
                .iter()
                .copied()
                .filter(|&id| !fixed.contains(&id))
                .collect();
            let ids: Vec<usize> = wires_w.intersection(&wires_n).copied().collect();
            assert_eq!(ids.len(), 1);
            let id = ids[0];
            grid[pos] = Some(id);
            fixed.insert(id);
        }
    }

    Grid::from_iter(grid.size, grid.into_values().map(|id| id.unwrap()))
}

pub fn part1(input: &str) -> usize {
    let grid = assemble(&parse(input));
    grid[grid.size / 2]
}

fn part2_(known: &HashMap<usize, Vector>, unknown: usize, input: &str) -> String {
    let grid = assemble(&parse(input));
    for grid in grid.orientations() {
        let coords: HashMap<usize, Vector> = grid.into_iter().map(|(v, &id)| (id, v)).collect();
        let offset = known[&1] - coords[&1];
        if known[&2] - coords[&2] == offset && known[&3] - coords[&3] == offset {
            let res = coords[&unknown] + offset;
            return format!("{},{}", res.x, res.y);
        }
    }
    unreachable!()
}

pub fn part2(input: &str) -> String {
    part2_(
        &HashMap::from([
            (1, Vector::new(47, 30)),
            (2, Vector::new(29, 59)),
            (3, Vector::new(56, 35)),
        ]),
        2026,
        input,
    )
}

pub fn tests() {
    let example = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
    assert_eq!(part1(example), 6);
    assert_eq!(
        part2_(
            &HashMap::from([
                (1, Vector::new(11, 20)),
                (2, Vector::new(10, 22)),
                (3, Vector::new(12, 20))
            ]),
            7,
            example
        ),
        "12,22"
    );
}
