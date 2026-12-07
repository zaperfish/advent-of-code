use std::collections::HashSet;
use std::fmt::Display;

aoc_rust::solution!(2015, 3);

fn part_one(input: &str) -> Option<impl Display> {
    let mut set = HashSet::new();

    let mut start = (0, 0);
    set.insert(start);

    for c in input.chars() {
        match c {
            '<' => start.0 -= 1,
            '>' => start.0 += 1,
            '^' => start.1 -= 1,
            'v' => start.1 += 1,
            _ => {}
        }
        set.insert(start);
    }

    Some(set.len())
}

fn part_two(input: &str) -> Option<impl Display> {
    let mut set = HashSet::new();

    let mut santa = (0, 0);
    let mut robo = (0, 0);
    set.insert(santa);

    let mut toggle = true;
    for c in input.chars() {
        let walker = if toggle { &mut santa } else { &mut robo };
        match c {
            '<' => walker.0 += 1,
            '>' => walker.0 -= 1,
            '^' => walker.1 += 1,
            'v' => walker.1 -= 1,
            _ => {}
        }
        set.insert(*walker);
        toggle = !toggle;
    }
    Some(set.len())
}
