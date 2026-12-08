use std::fmt::Display;

aoc_rust::solution!(2026, 8);

fn part_one(input: &str) -> Option<impl Display> {
    let (seed, start, len) = parse(input);
    let mut s = String::from_utf8(seed.to_vec()).unwrap();

    for i in 0.. {
        if s.len() >= start + len {
            break;
        }
        let append: String = s[i..=(i + i)].to_string().chars().rev().collect();
        s.push_str(&append);
    }

    Some(s[(start - 1)..(start - 1 + len)].to_string())
}

fn part_two(input: &str) -> Option<impl Display> {
    let (seed, mut start, len) = parse(input);
    start += 100_000_000_000_000;

    let password: String = ((start - 1)..(start - 1 + len))
        .map(|i| map(i as u128, seed) as char)
        .collect();

    Some(password)
}

fn parse(input: &str) -> (&[u8], usize, usize) {
    let mut lines = input.lines();
    let mut field = |prefix: &str| lines.next().unwrap().strip_prefix(prefix).unwrap();
    let seed = field("Seed: ").as_bytes();
    let start = field("Password start: ").parse().unwrap();
    let length = field("Password length: ").parse().unwrap();
    (seed, start, length)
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
