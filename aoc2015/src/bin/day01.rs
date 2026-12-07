use std::fmt::Display;

aoc_rust::solution!(2015, 1);

fn part_one(input: &str) -> Option<impl Display> {
    let mut level = 0;
    for c in input.chars() {
        match c {
            '(' => level += 1,
            ')' => level -= 1,
            _ => {}
        }
    }
    Some(level)
}

fn part_two(input: &str) -> Option<impl Display> {
    let mut level = 0;
    for (i, c) in input.chars().enumerate() {
        match c {
            '(' => level += 1,
            ')' => {
                level -= 1;
                if level < 0 {
                    return Some(i + 1);
                }
            }
            _ => {}
        }
    }
    None
}
