use std::fmt::Display;

aoc_rust::solution!(2015, 8);

fn part_one(input: &str) -> Option<impl Display> {
    let mut total = 0;
    for line in input.lines() {
        let line = line.trim();
        let mut res = line.len() - 2;
        let mut windows = line.as_bytes().windows(2);
        while let Some(w) = windows.next() {
            match w {
                [b'\\', b'\\'] | [b'\\', b'\"'] => {
                    res -= 1;
                    windows.next();
                }
                [b'\\', b'x'] => {
                    res -= 3;
                    windows.nth(2);
                }
                _ => {}
            }
        }
        total += line.len() - res;
    }
    Some(total)
}

fn part_two(input: &str) -> Option<impl Display> {
    Some(
        input
            .lines()
            .map(|l| 2 + l.trim().chars().filter(|&c| c == '\"' || c == '\\').count())
            .sum::<usize>(),
    )
}
