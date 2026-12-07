use std::collections::HashSet;

aoc_rust::solution!(2015, 11);

fn increment(s: &str) -> String {
    let mut new = String::new();
    let mut carry = true;
    for c in s.chars().rev() {
        if c == 'z' && carry {
            new.push('a');
        } else {
            new.push((c as u8 + if carry { 1 } else { 0 }) as char);
            carry = false;
        }
    }
    if carry {
        new.push('a');
    }
    new.chars().rev().collect()
}

fn valid(s: &str) -> bool {
    let increasing = s
        .as_bytes()
        .windows(3)
        .any(|w| w[2] == w[1] + 1 && w[1] == w[0] + 1);
    let invalid = s.chars().any(|c| c == 'i' || c == 'l' || c == 'o');
    let pairs = s
        .as_bytes()
        .windows(2)
        .filter(|w| w[0] == w[1])
        .map(|w| w[0])
        .collect::<HashSet<_>>()
        .len()
        >= 2;

    increasing && !invalid && pairs
}

fn next_pw(pw: &str) -> String {
    let mut pw = pw.to_string();
    loop {
        pw = increment(&pw);
        if valid(&pw) {
            return pw;
        }
    }
}

fn part_one(input: &str) -> Option<String> {
    let password = input.trim().to_string();
    Some(next_pw(&password))
}

fn part_two(input: &str) -> Option<String> {
    let password = input.trim().to_string();
    let pw = next_pw(&password);
    Some(next_pw(&pw))
}
