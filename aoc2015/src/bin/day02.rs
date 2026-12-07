use std::fmt::Display;

aoc_rust::solution!(2015, 2);

fn part_one(input: &str) -> Option<impl Display> {
    let mut total = 0;
    for line in input.lines() {
        let mut parts: Vec<u64> = line
            .split('x')
            .map(|p| {
                debug!("{:?}", p);
                p.parse().unwrap()
            })
            .collect();
        parts.sort_unstable();
        let (l, w, h) = (parts[0], parts[1], parts[2]);
        let surface = 2 * l * w + 2 * w * h + 2 * h * l;
        let extra = l * w;

        total += surface + extra;
    }

    Some(total)
}

fn part_two(input: &str) -> Option<impl Display> {
    let mut total = 0;
    for line in input.lines() {
        let mut parts: Vec<u64> = line
            .split('x')
            .map(|p| {
                debug!("{:?}", p);
                p.parse().unwrap()
            })
            .collect();
        parts.sort_unstable();
        let (l, w, h) = (parts[0], parts[1], parts[2]);
        let ribbon = 2 * l + 2 * w;
        let bow = l * w * h;

        total += ribbon + bow;
    }

    Some(total)
}
