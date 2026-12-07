use std::fmt::Display;

aoc_rust::solution!(2015, 6);

enum Action {
    On,
    Off,
    Toggle,
}

struct Instruction {
    action: Action,
    from: (usize, usize),
    to: (usize, usize),
}

fn parse_point(s: &str) -> (usize, usize) {
    let (x, y) = s.split_once(',').unwrap();
    (x.trim().parse().unwrap(), y.trim().parse().unwrap())
}

fn parse_line(l: &str) -> Instruction {
    let (action, rest) = if let Some(r) = l.strip_prefix("turn on") {
        (Action::On, r)
    } else if let Some(r) = l.strip_prefix("turn off") {
        (Action::Off, r)
    } else if let Some(r) = l.strip_prefix("toggle") {
        (Action::Toggle, r)
    } else {
        panic!("unknown action");
    };
    let (from, to) = rest.split_once("through").unwrap();

    Instruction {
        action,
        from: parse_point(from),
        to: parse_point(to),
    }
}

fn part_one(input: &str) -> Option<impl Display> {
    let instructions: Vec<Instruction> = input.lines().map(parse_line).collect();
    let mut grid: [[bool; 1000]; 1000] = [[false; 1000]; 1000];
    for ins in instructions {
        let (from, to) = (ins.from, ins.to);
        match ins.action {
            Action::On => {
                for y in from.1..=to.1 {
                    for x in from.0..=to.0 {
                        grid[x][y] = true;
                    }
                }
            }
            Action::Off => {
                for y in from.1..=to.1 {
                    for x in from.0..=to.0 {
                        grid[x][y] = false;
                    }
                }
            }
            Action::Toggle => {
                for y in from.1..=to.1 {
                    for x in from.0..=to.0 {
                        grid[x][y] = !grid[x][y];
                    }
                }
            }
        }
    }

    Some(grid.iter().flatten().filter(|&&light| light).count())
}

fn part_two(input: &str) -> Option<impl Display> {
    let instructions: Vec<Instruction> = input.lines().map(parse_line).collect();
    let mut grid: [[u32; 1000]; 1000] = [[0; 1000]; 1000];
    for ins in instructions {
        let (from, to) = (ins.from, ins.to);
        match ins.action {
            Action::On => {
                for y in from.1..=to.1 {
                    for x in from.0..=to.0 {
                        grid[x][y] += 1;
                    }
                }
            }
            Action::Off => {
                for y in from.1..=to.1 {
                    for x in from.0..=to.0 {
                        grid[x][y] = grid[x][y].saturating_sub(1);
                    }
                }
            }
            Action::Toggle => {
                for y in from.1..=to.1 {
                    for x in from.0..=to.0 {
                        grid[x][y] += 2;
                    }
                }
            }
        }
    }

    Some(grid.iter().flatten().sum::<u32>())
}
