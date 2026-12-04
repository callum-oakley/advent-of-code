use crate::{grid::LEFT, part::Part};

fn part_(part: Part, input: &str) -> usize {
    let trees = crate::cast::str_to_vector_hash_set(input);

    let mut count = 0;
    for &a in &trees {
        for &b in &trees {
            let side = b - a;
            let c = b + LEFT * side;
            let d = c + LEFT * LEFT * side;
            if a != b
                && (a.y == b.y || a.x == b.x || part == Part::Two)
                && trees.contains(&c)
                && trees.contains(&d)
            {
                count += 1;
            }
        }
    }

    // We're counting each square 4 times, once for each adjacent pair of corners
    count / 4
}

pub fn part1(input: &str) -> usize {
    part_(Part::One, input)
}

pub fn part2(input: &str) -> usize {
    part_(Part::Two, input)
}

pub fn tests() {
    assert_eq!(part1("#...#\n.....\n.....\n.....\n#...#"), 1);
    assert_eq!(part1(".#..#\n.....\n.....\n.#..#\n....."), 1);
    assert_eq!(part1(".....\n.....\n.##..\n.##..\n....."), 1);
    assert_eq!(part1("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 1);
    assert_eq!(part1("#..#\n.##.\n.##.\n#..#"), 2);
    assert_eq!(part1("#...#\n.....\n..#.#\n.....\n#.#.#"), 2);
    assert_eq!(
        part1("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"),
        2
    );
    assert_eq!(part1(".##..\n.##.#\n.....\n#.##.\n..##."), 2);
    assert_eq!(part1("#.#.#\n.....\n#.#.#\n.....\n#.#.#"), 5);
    assert_eq!(part1("#####\n#####\n#####\n#####\n#####"), 30);
    assert_eq!(part2("#...#\n.....\n.....\n.....\n#...#"), 1);
    assert_eq!(part2(".#...\n....#\n.....\n#....\n...#."), 1);
    assert_eq!(part2("..#..\n.....\n#...#\n.....\n..#.."), 1);
    assert_eq!(
        part2("....#..\n.......\n#......\n.......\n......#\n.......\n..#...."),
        1
    );
    assert_eq!(
        part2("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#"),
        6
    );
    assert_eq!(
        part2("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."),
        6
    );
    assert_eq!(part2("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 5);
    assert_eq!(
        part2("#######\n#######\n#######\n#######\n#######\n#######\n#######"),
        196
    );
}
