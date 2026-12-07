use std::fmt::Display;

aoc_rust::solution!(2015, 4);

fn part_one(input: &str) -> Option<impl Display> {
    let mut i = 0;
    loop {
        let mut s = input.trim().to_string();
        s.push_str(&i.to_string());
        let hash = md5::compute(s);
        let hex = hex::encode(*hash);

        if hex.starts_with("00000") {
            return Some(i);
        }
        i += 1;
    }
}

fn part_two(input: &str) -> Option<impl Display> {
    let mut i = 0;
    loop {
        let mut s = input.trim().to_string();
        s.push_str(&i.to_string());
        let hash = md5::compute(s);
        let hex = hex::encode(*hash);

        if hex.starts_with("000000") {
            return Some(i);
        }
        i += 1;
    }
}
