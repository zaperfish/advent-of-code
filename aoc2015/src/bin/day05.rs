aoc_rust::solution!(2015, 5);
use fancy_regex::Regex;

fn part_one(input: &str) -> Option<u64> {
    let re = Regex::new(
        r"^(?=(?:[^aeiou]*[aeiou]){3}[^aeiou]*)(?=[a-z]*?([a-z])\1)(?![a-z]*?(?:ab|cd|pq|xy))",
    )
    .unwrap();

    Some(input.lines().filter(|l| re.is_match(l).unwrap()).count() as u64)
}

fn part_two(input: &str) -> Option<u64> {
    let re = Regex::new(r"(?=[a-z]*?([a-z]).\1)(?=[a-z]*?([a-z]{2})[a-z]*?\2)").unwrap();

    Some(input.lines().filter(|l| re.is_match(l).unwrap()).count() as u64)
}
