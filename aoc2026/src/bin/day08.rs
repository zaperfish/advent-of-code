use std::fmt::Display;

aoc_rust::solution!(2026, 8);

fn part_one(input: &str) -> Option<impl Display> {
    let (seed, start, len) = parse(input);

    let password: String = ((start - 1)..(start - 1 + len))
        .map(|i| map(i as u128, seed) as char)
        .collect();

    Some(password)
}

fn part_two(input: &str) -> Option<impl Display> {
    let (seed, mut start, len) = parse(input);
    start += 100_000_000_000_000;

    let password: String = ((start - 1)..(start - 1 + len))
        .map(|i| map(i as u128, seed) as char)
        .collect();

    Some(password)
}

fn map(mut i: u128, seed: &[u8]) -> u8 {
    let len = seed.len() as u128;
    while i >= len {
        let n = i - len + 1;
        let k = k(n);
        let off = (k * (k + 1) / 2) - n;
        i = k + off - 1;
    }
    seed[i as usize]
}

fn k(n: u128) -> u128 {
    let mut k = ((1 + 8 * n).isqrt() - 1) / 2;
    if k * (k + 1) / 2 < n {
        k += 1;
    }
    k
}

fn parse(input: &str) -> (&[u8], usize, usize) {
    let mut lines = input.lines().map(|l| l.split_once(": ").unwrap().1);
    let seed = lines.next().unwrap();
    let start: usize = lines.next().unwrap().parse().unwrap();
    let len: usize = lines.next().unwrap().parse().unwrap();
    (seed.as_bytes(), start, len)
}
