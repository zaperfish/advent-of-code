aoc_rust::solution!(2015, 4);

fn part_one(input: &str) -> Option<u64> {
    let mut i = 0;
    loop {
        let mut s = String::from(input.to_string().trim());
        s.push_str(&i.to_string());
        let hash = md5::compute(s);
        let hex = hex::encode(hash.to_vec());

        if hex.starts_with("00000") {
            return Some(i as u64);
        }
        i += 1;
    }
}

fn part_two(input: &str) -> Option<u64> {
    let mut i = 0;
    loop {
        let mut s = String::from(input.to_string().trim());
        s.push_str(&i.to_string());
        let hash = md5::compute(s);
        let hex = hex::encode(hash.to_vec());

        if hex.starts_with("000000") {
            return Some(i as u64);
        }
        i += 1;
    }
}
