use std::fmt::Display;

aoc_rust::solution!(2026, 3);

fn part_one(input: &str) -> Option<impl Display> {
    let g: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
    let w = g[0].len();
    let h = g.len();

    let is_square = |x: usize, y: usize, d: usize| {
        g[y][x] == '#' && g[y][x + d] == '#' && g[y + d][x] == '#' && g[y + d][x + d] == '#'
    };

    let mut squares = 0;
    for x in 0..w {
        for y in 0..h {
            for d in 1..(w - x).min(h - y) {
                squares += is_square(x, y, d) as u32;
            }
        }
    }

    Some(squares)
}

fn part_two(input: &str) -> Option<impl Display> {
    let g: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
    let w = g[0].len();
    let h = g.len();

    let is_square = |x: usize, y: usize, dx: usize, dy: usize| {
        g[y][x] == '#'
            && g[y + dy][x + dx] == '#'
            && g[y + dy + dx][x + dx - dy] == '#'
            && g[y + dx][x - dy] == '#'
    };

    // For exact bounds:
    // x + dx < w      <=> dx < w - x
    // x - dy >= 0     <=> dy <= x
    // y + dy + dx < h <=> dy < h - y - dx <=> dy <= h - y - dx - 1
    //
    // For dy:
    // dy >= 0 && dy < (h - y)
    // dy <= x && dy <= h - y - dx -1
    // dy in 0..=x.min(h - y - dx - 1).min(h - y)
    // dy in 0..=x.min(h - y - dx - 1)
    //
    // h - y - dx - 1 >= 0 this has to be non negative. so for dx:
    // => -dx >= 1 - h + y
    // => dx <= -1 + h - y
    // => dx < h - y
    //
    // For dx:
    // dx >= 0 && dx < (w - x) && dx < h - y
    // dx in 0..(w - x).min(h - y)

    let mut squares = 0;
    for x in 0..w {
        for y in 0..h {
            for dx in 1..(w - x).min(h - y) {
                for dy in 0..=x.min(h - y - dx - 1) {
                    squares += is_square(x, y, dx, dy) as u32;
                }
            }
        }
    }

    Some(squares)
}
