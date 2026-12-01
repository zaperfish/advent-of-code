use std::fmt::Display;

aoc_rust::solution!(2016, 2);

fn part_one(input: &str) -> Option<impl Display> {
    let mut code = String::new();
    let (mut x, mut y) = (1i32, 1i32);
    let numpad = [['1', '2', '3'], ['4', '5', '6'], ['7', '8', '9']];

    for line in input.lines() {
        for ins in line.chars() {
            let (dx, dy) = match ins {
                'U' => (0, -1),
                'D' => (0, 1),
                'R' => (1, 0),
                'L' => (-1, 0),
                _ => panic!(),
            };
            x = (x + dx).clamp(0, 2);
            y = (y + dy).clamp(0, 2);
        }

        code.push(numpad[y as usize][x as usize]);
    }
    Some(code)
}

fn part_two(input: &str) -> Option<impl Display> {
    let mut code = String::new();
    let (mut x, mut y) = (0i32, 2i32);
    let numpad = [
        ['0', '0', '1', '0', '0'],
        ['0', '2', '3', '4', '0'],
        ['5', '6', '7', '8', '9'],
        ['0', 'A', 'B', 'C', '0'],
        ['0', '0', 'D', '0', '0'],
    ];

    for line in input.lines() {
        for ins in line.chars() {
            let (dx, dy) = match ins {
                'U' => (0, -1),
                'D' => (0, 1),
                'R' => (1, 0),
                'L' => (-1, 0),
                _ => panic!(),
            };
            x = (x + dx).clamp(0, 4);
            y = (y + dy).clamp(0, 4);
            if numpad[y as usize][x as usize] == '0' {
                x += -dx;
                y += -dy;
            }
        }

        code.push(numpad[y as usize][x as usize]);
    }
    Some(code)
}
