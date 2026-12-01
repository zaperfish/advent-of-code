use std::{ascii::AsciiExt, collections::HashMap, fmt::Display};

aoc_rust::solution!(2016, 4);

fn part_one(input: &str) -> Option<impl Display> {
    let mut sum = 0;
    for line in input.lines() {
        let (name, rest) = line.rsplit_once('-').unwrap();
        let (id, checksum) = rest.trim_end_matches(']').split_once('[').unwrap();
        let chars = name.replace('-', "");
        let map: HashMap<char, usize> = chars.chars().fold(HashMap::new(), |mut map, c| {
            *map.entry(c).or_default() += 1;
            map
        });
        let mut chars: Vec<(char, usize)> = map.into_iter().collect();
        chars.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let res: String = chars.iter().take(5).map(|e| e.0).collect();
        if res == checksum {
            sum += id.parse::<u32>().unwrap();
        }
    }
    Some(sum)
}

fn part_two(input: &str) -> Option<impl Display> {
    for line in input.lines() {
        let (name, rest) = line.rsplit_once('-').unwrap();
        let (id, _checksum) = rest.trim_end_matches(']').split_once('[').unwrap();
        let id: u32 = id.parse().unwrap();
        let name = name.replace('-', " ");
        let decrypted: String = name
            .chars()
            .map(|c| {
                if c == ' ' {
                    c
                } else {
                    let pos = c as u32 - 'a' as u32;
                    let new = (pos + id) % 26;
                    char::from_u32('a' as u32 + new).unwrap()
                }
            })
            .collect();
        if decrypted == "northpole object storage" {
            return Some(id);
        }
    }
    unreachable!()
}
