use std::fmt::Display;

aoc_rust::solution!(2026, 4);

fn part_one(input: &str) -> Option<impl Display> {
    let mut total = 0;

    for line in input.lines() {
        for ins in 1..=line.len() {
            if valid(ins, line) {
                total += ins;
                break;
            }
        }
    }

    Some(total)
}

fn part_two(input: &str) -> Option<impl Display> {
    let line = input.replace('\n', "");
    let mut total = 0;

    for ins in 1..=line.len() {
        if valid(ins, &line) {
            total += ins;
            break;
        }
    }

    Some(total)
}

fn valid(n: usize, line: &str) -> bool {
    let mut pattern = vec!['?'; n];
    for (i, c) in line.chars().enumerate() {
        let slot = &mut pattern[i % n];
        if *slot == '?' {
            *slot = c;
        }
        if c != '?' && *slot != c {
            return false;
        }
    }
    true
}
