use std::fmt::Display;

aoc_rust::solution!(2016, 3);

fn part_one(input: &str) -> Option<impl Display> {
    let mut possible = 0;
    for line in input.lines() {
        let mut triangle: Vec<u32> = line
            .split_whitespace()
            .map(|d| d.parse().unwrap())
            .collect();
        triangle.sort();

        if triangle[0] + triangle[1] > triangle[2] {
            possible += 1;
        }
    }
    Some(possible)
}

fn part_two(input: &str) -> Option<impl Display> {
    let mut possible = 0;
    let mut rows = Vec::new();
    for line in input.lines() {
        let row: Vec<u32> = line
            .split_whitespace()
            .map(|d| d.parse().unwrap())
            .collect();
        rows.push(row);
    }

    for x in 0..3 {
        for y in (0..rows.len()).step_by(3) {
            let mut triangle = vec![rows[y][x], rows[y + 1][x], rows[y + 2][x]];
            triangle.sort();
            if triangle[0] + triangle[1] > triangle[2] {
                possible += 1;
            }
        }
    }
    Some(possible)
}
