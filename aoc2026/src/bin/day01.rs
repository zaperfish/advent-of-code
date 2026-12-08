use std::collections::HashMap;
use std::fmt::Display;

aoc_rust::solution!(2026, 1);

fn part_one(input: &str) -> Option<impl Display> {
    let mut ids: HashMap<u32, usize> = HashMap::new();
    for n in input.lines().map(|l| l.parse().unwrap()) {
        *ids.entry(n).or_insert(0) += 1;
    }

    let mut sorted: Vec<(u32, usize)> = ids.into_iter().collect();
    sorted.sort_by_key(|a| std::cmp::Reverse(a.1));

    Some(sorted[0].0 * sorted[1].0 * sorted[2].0)
}

fn part_two(input: &str) -> Option<impl Display> {
    let mut ids: HashMap<u32, usize> = HashMap::new();
    for n in input.lines().map(|l| l.parse().unwrap()) {
        *ids.entry(n).or_insert(0) += 1;
    }

    let mut sorted: Vec<(u32, usize)> = ids.into_iter().collect();
    sorted.sort_by_key(|a| a.1);

    Some(sorted[0].0 * sorted[1].0 * sorted[2].0)
}
