use std::{
    collections::{HashSet, VecDeque},
    fmt::Display,
};

aoc_rust::solution!(2026, 9);

const UP: usize = 0;
const RIGHT: usize = 1;
const DOWN: usize = 2;
const LEFT: usize = 3;

const DIRS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

const TRACES: [(u8, [usize; 2]); 6] = [
    (b'|', [UP, DOWN]),
    (b'-', [LEFT, RIGHT]),
    (b'L', [UP, RIGHT]),
    (b'J', [UP, LEFT]),
    (b'7', [DOWN, LEFT]),
    (b'F', [DOWN, RIGHT]),
];

fn step(board: &[Vec<u8>], r: usize, c: usize, (dr, dc): (isize, isize)) -> Option<(usize, usize)> {
    let r = r.checked_add_signed(dr)?;
    let c = c.checked_add_signed(dc)?;
    (r < board.len() && c < board[0].len()).then_some((r, c))
}

#[derive(Debug, PartialEq)]
enum Side {
    Closed,
    Open,
    Incoming,
}

fn sides(board: &[Vec<u8>], r: usize, c: usize) -> [Side; 4] {
    DIRS.map(|dir| match step(&board, r, c, dir) {
        None => Side::Closed,
        Some((nr, nc)) => match board[nr][nc] {
            b'.' => Side::Open,
            b'|' | b'F' | b'7' if dir == DIRS[UP] => Side::Incoming,
            b'-' | b'J' | b'7' if dir == DIRS[RIGHT] => Side::Incoming,
            b'|' | b'J' | b'L' if dir == DIRS[DOWN] => Side::Incoming,
            b'-' | b'F' | b'L' if dir == DIRS[LEFT] => Side::Incoming,
            _ => Side::Closed,
        },
    })
}

fn trace_options_at(board: &[Vec<u8>], r: usize, c: usize) -> Vec<u8> {
    if board[r][c] != b'.' {
        return Vec::new();
    }

    let mut options = Vec::new();
    let sides = sides(board, r, c);

    for (trace, [d1, d2]) in TRACES {
        let avoids_closed = sides[d1] != Side::Closed && sides[d2] != Side::Closed;
        let connects_incoming = (0..4)
            .filter(|&d| sides[d] == Side::Incoming)
            .all(|d| d == d1 || d == d2);

        if avoids_closed && connects_incoming {
            options.push(trace);
        }
    }

    options
}

fn part_one(input: &str) -> Option<impl Display> {
    let mut board: Vec<Vec<u8>> = input.lines().map(|l| l.as_bytes().to_vec()).collect();
    let (rows, cols) = (board.len(), board[0].len());

    loop {
        let mut applied_change = false;

        for r in 0..rows {
            for c in 0..cols {
                let options = trace_options_at(&board, r, c);
                if options.len() == 1 {
                    board[r][c] = options.into_iter().next().unwrap();
                    applied_change = true;
                }
            }
        }

        if !applied_change {
            break;
        }
    }
    print_board(&board);

    let mut microseconds = 0;
    for r in 0..rows {
        for c in 0..cols {
            let factor = match board[r][c] {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => 0,
            };
            microseconds += (1 + r + c * 1000) * factor;
        }
    }

    Some(microseconds)
}

fn print_board(board: &[Vec<u8>]) {
    for row in board {
        debug!("{}", String::from_utf8_lossy(row));
    }
}

fn id(cols: usize, r: usize, c: usize) -> usize {
    r * cols + c
}

fn part_two(input: &str) -> Option<impl Display> {
    let mut board: Vec<Vec<u8>> = input.lines().map(|l| l.as_bytes().to_vec()).collect();
    let (rows, cols) = (board.len(), board[0].len());

    // First pass for easy deduces
    loop {
        let mut applied_change = false;

        for r in 0..rows {
            for c in 0..cols {
                let options = trace_options_at(&board, r, c);
                if options.len() == 1 {
                    board[r][c] = options.into_iter().next().unwrap();
                    applied_change = true;
                }
            }
        }

        if !applied_change {
            break;
        }
    }

    // let mut deduced: HashSet<(usize, usize)> = HashSet::new();
    // let mut open = HashSet::new();
    // for r in 0..rows {
    //     for c in 0..cols {
    //         open.insert((r, c));
    //     }
    // }

    // For every empty position in the grid
    // If there are only 2 options to place a trace
    // Try both with a depth of 3 and check if one of them leads to a clycle
    // We then know we can place the other one definitely
    for r in 0..rows {
        for c in 0..cols {
            if board[r][c] != b'.' {
                continue;
            }
            if let [a, b] = trace_options_at(&board, r, c)[..] {
                let a_bad = leads_to_contradiction(&board, r, c, a);
                let b_bad = leads_to_contradiction(&board, r, c, b);
                println!("{a_bad} {b_bad}");
                match (a_bad, b_bad) {
                    (true, false) => board[r][c] = b,
                    (false, true) => board[r][c] = a,
                    (true, true) => panic!("board is already inconsistent"),
                    (false, false) => {}
                }
            }
        }
    }
    println!("HERE");
    // print_groups(&board, &mut dsu);
    loop {
        let mut applied_change = false;

        for r in 0..rows {
            for c in 0..cols {
                let options = trace_options_at(&board, r, c);
                if options.len() == 1 {
                    board[r][c] = options.into_iter().next().unwrap();
                    applied_change = true;
                }
            }
        }

        if !applied_change {
            break;
        }
    }
    for r in 0..rows {
        for c in 0..cols {
            if board[r][c] != b'.' {
                continue;
            }
            if let [a, b] = trace_options_at(&board, r, c)[..] {
                let a_bad = leads_to_contradiction(&board, r, c, a);
                let b_bad = leads_to_contradiction(&board, r, c, b);
                println!("{a_bad} {b_bad}");
                match (a_bad, b_bad) {
                    (true, false) => board[r][c] = b,
                    (false, true) => board[r][c] = a,
                    (true, true) => panic!("board is already inconsistent"),
                    (false, false) => {}
                }
            }
        }
    }
    loop {
        let mut applied_change = false;

        for r in 0..rows {
            for c in 0..cols {
                let options = trace_options_at(&board, r, c);
                if options.len() == 1 {
                    board[r][c] = options.into_iter().next().unwrap();
                    applied_change = true;
                }
            }
        }

        if !applied_change {
            break;
        }
    }

    for r in 0..rows {
        for c in 0..cols {
            if board[r][c] != b'.' {
                continue;
            }
            if let [a, b] = trace_options_at(&board, r, c)[..] {
                println!("{r},{c}");
                println!("{},{}", a as char, b as char);
                let a_bad = leads_to_contradiction(&board, r, c, a);
                let b_bad = leads_to_contradiction(&board, r, c, b);
                println!("{a_bad} {b_bad}");
                match (a_bad, b_bad) {
                    (true, false) => board[r][c] = b,
                    (false, true) => board[r][c] = a,
                    (true, true) => {
                        let mut dsu: Vec<usize> = (0..rows * cols).collect();
                        let mut visited = HashSet::new();

                        for r in 0..rows {
                            for c in 0..cols {
                                if board[r][c] == b'.'
                                    || board[r][c] == b'#'
                                    || visited.contains(&(r, c))
                                {
                                    continue;
                                }

                                let mut queue = VecDeque::from([(r, c)]);
                                visited.insert((r, c));
                                while let Some((r, c)) = queue.pop_front() {
                                    let t = board[r][c];
                                    let [d1, d2] = match t {
                                        b'|' => [UP, DOWN],
                                        b'-' => [LEFT, RIGHT],
                                        b'L' => [UP, RIGHT],
                                        b'J' => [UP, LEFT],
                                        b'7' => [DOWN, LEFT],
                                        b'F' => [DOWN, RIGHT],
                                        _ => panic!(),
                                    };
                                    for (dr, dc) in [DIRS[d1], DIRS[d2]] {
                                        let (nr, nc) = step(&board, r, c, (dr, dc)).unwrap();
                                        if board[nr][nc] == b'.' {
                                            continue;
                                        }
                                        if visited.insert((nr, nc)) {
                                            merge(&mut dsu, id(cols, r, c), id(cols, nr, nc));
                                            queue.push_back((nr, nc));
                                        }
                                    }
                                }
                            }
                        }
                        print_groups(&board, &mut dsu);
                        panic!("board is already inconsistent");
                    }
                    (false, false) => {}
                }
            }
        }
    }
    loop {
        let mut applied_change = false;

        for r in 0..rows {
            for c in 0..cols {
                let options = trace_options_at(&board, r, c);
                if options.len() == 1 {
                    board[r][c] = options.into_iter().next().unwrap();
                    applied_change = true;
                }
            }
        }

        if !applied_change {
            break;
        }
    }
    let mut dsu: Vec<usize> = (0..rows * cols).collect();
    let mut visited = HashSet::new();

    for r in 0..rows {
        for c in 0..cols {
            if board[r][c] == b'.' || board[r][c] == b'#' || visited.contains(&(r, c)) {
                continue;
            }

            let mut queue = VecDeque::from([(r, c)]);
            visited.insert((r, c));
            while let Some((r, c)) = queue.pop_front() {
                let t = board[r][c];
                let [d1, d2] = match t {
                    b'|' => [UP, DOWN],
                    b'-' => [LEFT, RIGHT],
                    b'L' => [UP, RIGHT],
                    b'J' => [UP, LEFT],
                    b'7' => [DOWN, LEFT],
                    b'F' => [DOWN, RIGHT],
                    _ => panic!(),
                };
                for (dr, dc) in [DIRS[d1], DIRS[d2]] {
                    let (nr, nc) = step(&board, r, c, (dr, dc)).unwrap();
                    if board[nr][nc] == b'.' {
                        continue;
                    }
                    if visited.insert((nr, nc)) {
                        merge(&mut dsu, id(cols, r, c), id(cols, nr, nc));
                        queue.push_back((nr, nc));
                    }
                }
            }
        }
    }
    print_groups(&board, &mut dsu);
    // print_board(&board);
    // while deduced.len() != rows * cols {
    //     for &(r, c) in &open {
    //         if board[r][c] != b'.' {
    //             deduced.insert((r, c));
    //             continue;
    //         }
    //     }

    //     open.retain(|e| !deduced.contains(e));
    // }
    // let total = board.iter().flatten().filter(|&e| *e != b'#').count();
    // extend(&mut board, 1, 0, (0, 0), (0, 0), 0, total);

    let mut microseconds = 0;
    for r in 0..rows {
        for c in 0..cols {
            let factor = match board[r][c] {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => 0,
            };
            microseconds += (1 + r + c * 1000) * factor;
        }
    }

    Some(microseconds)
}

fn leads_to_contradiction(board: &[Vec<u8>], r: usize, c: usize, trace: u8) -> bool {
    let rows = board.len();
    let cols = board[0].len();
    let mut b_copy = board.to_vec();
    b_copy[r][c] = trace;

    let mut depth = 10;
    loop {
        let mut applied_change = false;

        for r in 0..rows {
            for c in 0..cols {
                let options = trace_options_at(&b_copy, r, c);
                if options.len() == 1 {
                    b_copy[r][c] = options.into_iter().next().unwrap();
                    applied_change = true;
                }
            }
        }

        if !applied_change {
            break;
        }
        if depth == 0 {
            break;
        }
        depth -= 1;
    }
    if has_early_loop(&b_copy) {
        return true;
    }
    false
}

fn has_early_loop(board: &[Vec<u8>]) -> bool {
    let (rows, cols) = (board.len(), board[0].len());
    let mut dsu: Vec<usize> = (0..rows * cols).collect();
    let mut visited = HashSet::new();

    for r in 0..rows {
        for c in 0..cols {
            if board[r][c] == b'.' || board[r][c] == b'#' || visited.contains(&(r, c)) {
                continue;
            }

            let mut queue = VecDeque::from([(r, c, None)]);
            visited.insert((r, c));
            while let Some((r, c, came_from)) = queue.pop_front() {
                let t = board[r][c];
                let [d1, d2] = match t {
                    b'|' => [UP, DOWN],
                    b'-' => [LEFT, RIGHT],
                    b'L' => [UP, RIGHT],
                    b'J' => [UP, LEFT],
                    b'7' => [DOWN, LEFT],
                    b'F' => [DOWN, RIGHT],
                    _ => panic!(),
                };
                for (dr, dc) in [DIRS[d1], DIRS[d2]] {
                    let (nr, nc) = step(&board, r, c, (dr, dc)).unwrap();
                    if board[nr][nc] == b'.' {
                        continue;
                    }
                    if Some((nr, nc)) == came_from {
                        continue;
                    }
                    if find(&mut dsu, id(cols, r, c)) == find(&mut dsu, id(cols, nr, nc)) {
                        let total = board.iter().flatten().filter(|&&e| e != b'#').count();
                        return visited.len() != total;
                    }
                    if visited.insert((nr, nc)) {
                        merge(&mut dsu, id(cols, r, c), id(cols, nr, nc));
                        queue.push_back((nr, nc, Some((r, c))));
                    }
                }
            }
        }
    }
    false
}

fn ends(board: &mut [Vec<u8>], r: usize, c: usize) -> [(usize, usize); 2] {
    let [(dr1, dy1), (dr2, dy2)] = match board[r][c] {
        b'|' => [DIRS[UP], DIRS[DOWN]],
        b'-' => [DIRS[LEFT], DIRS[RIGHT]],
        b'L' => [DIRS[UP], DIRS[RIGHT]],
        b'J' => [DIRS[UP], DIRS[LEFT]],
        b'7' => [DIRS[DOWN], DIRS[LEFT]],
        b'F' => [DIRS[DOWN], DIRS[RIGHT]],
        _ => panic!(),
    };
    [
        step(board, r, c, (dr1, dy1)).unwrap(),
        step(board, r, c, (dr2, dy2)).unwrap(),
    ]
}

// fn extend(
//     board: &mut [Vec<u8>],
//     r: usize,
//     c: usize,
//     start: (usize, usize),
//     from: (usize, usize),
//     visited: usize,
//     total: usize,
// ) -> bool {
//     if visited > total {
//         return false;
//     }
//     if (r, c) == start {
//         return visited == total;
//     }
//     debug!("d {visited}");

//     if board[r][c] == b'.' {
//         for trace in trace_options_at(board, r, c) {
//             board[r][c] = trace;
//             for (nr, nc) in ends(board, r, c) {
//                 if (nr, nc) != from {
//                     if extend(board, nr, nc, start, (r, c), visited + 1, total) {
//                         return true;
//                     }
//                 }
//             }
//         }
//         board[r][c] = b'.';
//     } else {
//         for (nr, nc) in ends(board, r, c) {
//             if (nr, nc) != from {
//                 if extend(board, nr, nc, start, (r, c), visited + 1, total) {
//                     return true;
//                 }
//             }
//         }
//     }
//     false
// }

fn find(dsu: &mut [usize], id: usize) -> usize {
    if id != dsu[id] {
        dsu[id] = find(dsu, dsu[id]);
    }
    dsu[id]
}

// [0, 2, 4, 3, 4 , 5]

fn merge(dsu: &mut [usize], a: usize, b: usize) {
    let root_a = find(dsu, a);
    let root_b = find(dsu, b);

    if root_a != root_b {
        dsu[root_a] = root_b;
    }
}

use std::collections::HashMap;

fn print_groups(board: &[Vec<u8>], dsu: &mut [usize]) {
    const COLORS: [u8; 12] = [196, 46, 33, 226, 201, 51, 208, 118, 129, 214, 39, 160];
    let cols = board[0].len();

    let mut size: HashMap<usize, usize> = HashMap::new();
    for i in 0..dsu.len() {
        *size.entry(find(dsu, i)).or_default() += 1;
    }

    let mut color_of: HashMap<usize, u8> = HashMap::new();

    for (r, row) in board.iter().enumerate() {
        print!("{r}  ");
        let mut line = String::new();
        for (c, &ch) in row.iter().enumerate() {
            let root = find(dsu, r * cols + c);
            if size[&root] > 1 {
                let next = COLORS[color_of.len() % COLORS.len()];
                let color = *color_of.entry(root).or_insert(next);
                line.push_str(&format!("\x1b[1;38;5;{color}m{}\x1b[0m", ch as char));
            } else {
                line.push_str(&format!("\x1b[2m{}\x1b[0m", ch as char));
            }
        }
        println!("{line}");
    }
    println!();
}
