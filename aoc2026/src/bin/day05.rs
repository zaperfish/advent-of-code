use std::{
    collections::{HashSet, VecDeque},
    fmt::Display,
};

aoc_rust::solution!(2026, 5);

fn part_one(input: &str) -> Option<impl Display> {
    let buttons: HashSet<Button> = input.split(" ").map(|s| Button::from(s)).collect();
    let mut seen = HashSet::new();
    let mut queue = VecDeque::from([(0u32, 0u8)]);

    while let Some((n, d)) = queue.pop_front() {
        seen.insert(n);
        for button in &buttons {
            let new = button.press(n);
            if d < 3 && !seen.contains(&new) {
                queue.push_back((new, d + 1));
            }
        }
    }

    Some(seen.iter().sum::<u32>())
}

fn part_two(input: &str) -> Option<impl Display> {
    let buttons: HashSet<Button> = input.split(" ").map(|s| Button::from(s)).collect();
    let mut seen = HashSet::new();
    let mut queue = VecDeque::from([0u32]);

    while let Some(n) = queue.pop_front() {
        seen.insert(n);
        for button in &buttons {
            let new = button.press(n);
            if new < 10_000 && !seen.contains(&new) {
                queue.push_back(new);
            }
        }
    }

    Some(seen.iter().sum::<u32>())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace((char, char)),
    Octal,
    Bksp,
}

impl Button {
    fn press(&self, n: u32) -> u32 {
        match *self {
            Self::Append(b) => n * 10 + b as u32,
            Self::Multiply(b) => n * b as u32,
            Self::Divide(b) => n / b as u32,
            Self::Replace((a, b)) => n.to_string().replace(a, &b.to_string()).parse().unwrap(),
            Self::Octal => format!("{:o}", n).parse().unwrap(),
            Self::Bksp => n / 10,
        }
    }
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        let s = value.trim().trim_matches(|c| "[]".contains(c));
        match s.as_bytes() {
            &[b] => Self::Append(b - b'0'),
            &[b'*', b] => Self::Multiply(b - b'0'),
            &[b'/', b] => Self::Divide(b - b'0'),
            &[a, b'-', b'>', b] => Self::Replace((a as char, b as char)),
            b"oct" => Self::Octal,
            b"bksp" => Self::Bksp,
            _ => panic!("unknown button"),
        }
    }
}
