use fancy_regex::Regex;
use std::fmt::Display;

aoc_rust::solution!(2015, 5);

fn part_one(input: &str) -> Option<impl Display> {
    let re = Regex::new(
        r"^(?=(?:[^aeiou]*[aeiou]){3}[^aeiou]*)(?=[a-z]*?([a-z])\1)(?![a-z]*?(?:ab|cd|pq|xy))",
    )
    .unwrap();

    Some(input.lines().filter(|l| re.is_match(l).unwrap()).count())
}

fn part_two(input: &str) -> Option<impl Display> {
    let re = Regex::new(r"(?=[a-z]*?([a-z]).\1)(?=[a-z]*?([a-z]{2})[a-z]*?\2)").unwrap();

    Some(input.lines().filter(|l| re.is_match(l).unwrap()).count())
}
