use fancy_regex::Regex;
use std::fmt::Display;

aoc_rust::solution!(2015, 12);

fn part_one(input: &str) -> Option<impl Display> {
    let re = Regex::new(r"([\[\(\{])[^(\1)]*red.*(\1)").unwrap();
    Some(
        re.find_iter(input)
            .map(|r| r.unwrap().as_str().parse::<i32>().unwrap())
            .sum::<i32>(),
    )
}

fn part_two(input: &str) -> Option<impl Display> {
    let mut in_object = false;
    for c in input.chars() {
        match c {
            '{' => {
                in_object = true;
            }
            '}' => {
                in_object = false;
            }
        }
    }
    None::<u64>
}
