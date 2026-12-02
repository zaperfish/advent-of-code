use std::fmt::Display;

aoc_rust::solution!(2026, 2);

fn part_one(input: &str) -> Option<impl Display> {
    let steps = input
        .trim()
        .bytes()
        .map(|b| b"roygbv".iter().position(|&c| c == b).unwrap())
        .fold(0, |pos, i| pos + (i + 6 - pos % 6 - 1) % 6 + 1);
    Some(steps)
}

fn part_two(input: &str) -> Option<impl Display> {
    let input = input.trim();
    let last = b"oygbv"
        .iter()
        .position(|c| input.as_bytes().contains(c))
        .unwrap_or(5);
    Some(input.len() * 6 - (5 - last))
}
