use std::fmt::Display;

aoc_rust::solution!(2015, 10);

fn look_and_say(s: &str) -> String {
    let mut res = String::new();
    let mut previous: Option<char> = None;
    let mut consecutive: u32 = 1;
    for c in s.chars() {
        if let Some(p) = previous {
            if p == c {
                consecutive += 1;
            } else {
                res += &consecutive.to_string();
                res += &p.to_string();
                consecutive = 1;
            }
        }
        previous = Some(c);
    }
    res += &consecutive.to_string();
    res += &previous.unwrap().to_string();

    res
}

fn part_one(input: &str) -> Option<impl Display> {
    let mut line = input.trim().to_string();

    for _ in 0..40 {
        line = look_and_say(&line);
    }

    debug!("{line}");
    Some(line.len())
}

fn part_two(input: &str) -> Option<impl Display> {
    let mut line = input.trim().to_string();

    for _ in 0..50 {
        line = look_and_say(&line);
    }

    debug!("{line}");
    Some(line.len())
}
