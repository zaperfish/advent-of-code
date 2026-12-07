aoc_rust::solution!(2015, 1);

fn part_one(input: &str) -> Option<i64> {
    let mut level = 0;
    for c in input.chars() {
        match c {
            '(' => level = level + 1,
            ')' => level = level - 1,
            _ => {}
        }
    }
    Some(level)
}

fn part_two(input: &str) -> Option<u64> {
    let mut level: i32 = 0;
    for (i, c) in input.chars().enumerate() {
        match c {
            '(' => level = level + 1,
            ')' => {
                level = level - 1;
                if level < 0 {
                    return Some((i + 1) as u64);
                }
            }
            _ => {}
        }
    }
    None
}
