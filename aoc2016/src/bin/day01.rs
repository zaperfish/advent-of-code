use std::{collections::HashSet, fmt::Display};

aoc_rust::solution!(2016, 1);

fn part_one(input: &str) -> Option<impl Display> {
    let (mut x, mut y) = (0i32, 0i32);
    let (mut dx, mut dy) = (0i32, 1i32);

    for ins in input.split(", ") {
        let (rot, n) = ins.split_at(1);
        let n: i32 = n.trim().parse().unwrap();
        (dx, dy) = match rot {
            "R" => (dy, -dx),
            "L" => (-dy, dx),
            _ => panic!(),
        };

        x += dx * n;
        y += dy * n;
    }
    Some(x.abs() + y.abs())
}

fn part_two(input: &str) -> Option<impl Display> {
    let (mut x, mut y) = (0i32, 0i32);
    let (mut dx, mut dy) = (0i32, 1i32);

    let mut visited = HashSet::new();
    visited.insert((0, 0));

    for ins in input.split(", ") {
        let (rot, n) = ins.split_at(1);
        let n: i32 = n.trim().parse().unwrap();
        (dx, dy) = match rot {
            "R" => (dy, -dx),
            "L" => (-dy, dx),
            _ => panic!(),
        };

        for _ in 0..n {
            x += dx;
            y += dy;
            if !visited.insert((x, y)) {
                return Some(x.abs() + y.abs());
            }
        }
    }
    Some(x.abs() + y.abs())
}
