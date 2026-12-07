aoc_rust::solution!(2015, 12);
use fancy_regex::Regex;

fn part_one(input: &str) -> Option<u64> {
    let re = Regex::new(r"([\[\(\{])[^(\1)]*red.*(\1)").unwrap();
    Some(
        re.find_iter(input)
            .map(|r| r.unwrap().as_str().parse::<i32>().unwrap())
            .sum::<i32>() as u64,
    )
}

fn part_two(input: &str) -> Option<u64> {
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
    None
}
