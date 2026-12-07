use std::{collections::HashMap, fmt::Display, ops::Add, ops::Div, ops::Mul, ops::Sub};

aoc_rust::solution!(2026, 7);

type Point = (i64, i64);

fn part_one(input: &str) -> Option<impl Display> {
    let equations: Vec<Equation> = input.lines().map(|l| Equation::from(l)).collect();

    let p = solve_for("SHOVEL", &equations)?;

    Some(format!("{},{}", p.0, p.1))
}

fn part_two(input: &str) -> Option<impl Display> {
    let equations: Vec<Equation> = input.lines().map(|l| Equation::from(l)).collect();

    let p = solve_for("X", &equations)?;

    Some(format!("{},{}", p.0, p.1))
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Equation {
    Const(String, Point),
    OffSet(String, String, Point),
    Between(String, String, String),
}

impl From<&str> for Equation {
    fn from(s: &str) -> Self {
        let (a, rest) = s.split_once(" is ").unwrap();
        let a = a.trim().to_string();
        let rest = rest.trim();

        if let Some(coords) = rest.strip_prefix("at ") {
            Equation::Const(a, parse_point(coords))
        } else if let Some(ends) = rest.strip_prefix("between ") {
            let (b, c) = ends.split_once(" and ").unwrap();
            Equation::Between(a, b.trim().to_string(), c.trim().to_string())
        } else {
            let (coords, b) = rest.split_once(" from ").unwrap();
            Equation::OffSet(a, b.trim().to_string(), parse_point(coords))
        }
    }
}

fn parse_point(s: &str) -> Point {
    let (x, y) = s.split_once(',').unwrap();
    (x.trim().parse().unwrap(), y.trim().parse().unwrap())
}

fn solve_for(target: &str, eqs: &[Equation]) -> Option<Point> {
    let mut m: Vec<Vec<Frac>> = Vec::new();
    let mut index: HashMap<&str, usize> = HashMap::new();

    for eq in eqs {
        let names: Vec<&str> = match eq {
            Equation::Const(a, _) => vec![a],
            Equation::OffSet(a, b, _) => vec![a, b],
            Equation::Between(a, b, c) => vec![a, b, c],
        };
        for name in names {
            let next = index.len();
            index.entry(name).or_insert(next);
        }
    }

    let n = index.len();

    for eq in eqs {
        let mut row = vec![Frac::ZERO; n + 2];
        let mut add = |name: &str, k: i128| {
            let c = index[name];
            row[c] = row[c] + Frac::int(k);
        };

        let rhs = match eq {
            Equation::Const(a, p) => {
                add(a, 1);
                *p
            }
            Equation::OffSet(a, b, v) => {
                add(a, 1);
                add(b, -1);
                *v
            }
            Equation::Between(a, b, c) => {
                add(a, 2);
                add(b, -1);
                add(c, -1);
                (0, 0)
            }
        };
        row[n] = Frac::int(rhs.0 as i128);
        row[n + 1] = Frac::int(rhs.1 as i128);
        m.push(row);
    }

    let pivot_of = rref(&mut m, n)?;
    let r = pivot_of[*index.get(target)?]?;

    Some((m[r][n].num as i64, m[r][n + 1].num as i64))
}

fn rref(m: &mut [Vec<Frac>], n: usize) -> Option<Vec<Option<usize>>> {
    let mut pivot_of = vec![None; n];
    let mut row = 0;

    for col in 0..n {
        let Some(pivot_row) = (row..m.len()).find(|&r| !m[r][col].is_zero()) else {
            continue;
        };
        m.swap(row, pivot_row);

        let pivot = m[row][col];
        for v in m[row].iter_mut() {
            *v = *v / pivot;
        }

        for r in 0..m.len() {
            if r == row || m[r][col].is_zero() {
                continue;
            }
            let factor = m[r][col];
            for c in 0..m[r].len() {
                let sub = factor * m[row][c];
                m[r][c] = m[r][c] - sub;
            }
        }

        pivot_of[col] = Some(row);
        row += 1;
    }

    for r in row..m.len() {
        if m[r][n..].iter().any(|v| !v.is_zero()) {
            return None;
        }
    }

    Some(pivot_of)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Frac {
    num: i128,
    den: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl Frac {
    const ZERO: Self = Self { num: 0, den: 1 };

    fn new(num: i128, den: i128) -> Self {
        assert!(den != 0, "division by zero");
        let g = gcd(num, den);
        let sign = if den < 0 { -1 } else { 1 };
        Frac {
            num: num * sign / g,
            den: den * sign / g,
        }
    }

    fn int(n: i128) -> Self {
        Frac { num: n, den: 1 }
    }

    fn is_zero(&self) -> bool {
        self.num == 0
    }
}

impl Add for Frac {
    type Output = Frac;
    fn add(self, o: Frac) -> Frac {
        Frac::new(self.num * o.den + o.num * self.den, self.den * o.den)
    }
}

impl Sub for Frac {
    type Output = Frac;
    fn sub(self, o: Frac) -> Frac {
        Frac::new(self.num * o.den - o.num * self.den, self.den * o.den)
    }
}

impl Mul for Frac {
    type Output = Frac;
    fn mul(self, o: Frac) -> Frac {
        Frac::new(self.num * o.num, self.den * o.den)
    }
}

impl Div for Frac {
    type Output = Frac;
    fn div(self, o: Frac) -> Frac {
        Frac::new(self.num * o.den, self.den * o.num)
    }
}
