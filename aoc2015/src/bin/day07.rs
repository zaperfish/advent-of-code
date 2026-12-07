use std::collections::HashMap;
use std::fmt::Display;

aoc_rust::solution!(2015, 7);

#[derive(Debug)]
enum Source {
    Value(u16),
    Identifier(String),
}

impl From<&str> for Source {
    fn from(value: &str) -> Self {
        let value = value.trim();
        if let Ok(v) = value.parse::<u16>() {
            Source::Value(v)
        } else {
            Source::Identifier(value.to_string())
        }
    }
}

#[derive(Debug)]
enum Expr {
    Direct(Source),
    And((Source, Source)),
    Or((Source, Source)),
    LShift((Source, u16)),
    RShift((Source, u16)),
    Not(Source),
}

fn parse_expr(s: &str) -> Expr {
    match s {
        s if s.contains("AND") => {
            let (a, b) = s.split_once("AND").unwrap();
            Expr::And((Source::from(a), Source::from(b)))
        }
        s if s.contains("OR") => {
            let (a, b) = s.split_once("OR").unwrap();
            Expr::Or((Source::from(a), Source::from(b)))
        }
        s if s.contains("LSHIFT") => {
            let (a, b) = s.split_once("LSHIFT").unwrap();
            Expr::LShift((Source::from(a), b.trim().parse().unwrap()))
        }
        s if s.contains("RSHIFT") => {
            let (a, b) = s.split_once("RSHIFT").unwrap();
            Expr::RShift((Source::from(a), b.trim().parse().unwrap()))
        }
        s if s.contains("NOT") => {
            let (_, a) = s.split_once("NOT").unwrap();
            Expr::Not(Source::from(a))
        }
        s => Expr::Direct(Source::from(s)),
    }
}

fn eval(circuit: &HashMap<String, Expr>, cache: &mut HashMap<String, u16>, src: &Source) -> u16 {
    match src {
        Source::Value(v) => {
            return *v;
        }
        Source::Identifier(wire) => {
            if let Some(v) = cache.get(wire) {
                return *v;
            };

            let expr = circuit.get(wire).unwrap();
            let val = match expr {
                Expr::Direct(wire) => eval(circuit, cache, wire),
                Expr::And((a, b)) => eval(circuit, cache, a) & eval(circuit, cache, b),
                Expr::Or((a, b)) => eval(circuit, cache, a) | eval(circuit, cache, b),
                Expr::LShift((a, val)) => eval(circuit, cache, a) << val,
                Expr::RShift((a, val)) => eval(circuit, cache, a) >> val,
                Expr::Not(a) => eval(circuit, cache, a) ^ u16::MAX,
            };

            cache.insert(wire.clone(), val);
            return val;
        }
    }
}

fn part_one(input: &str) -> Option<impl Display> {
    let circuit: HashMap<String, Expr> = input
        .lines()
        .map(|l| l.split_once("->").unwrap())
        .map(|(expr, wire)| (wire.trim().to_string(), parse_expr(expr)))
        .collect();

    let mut cache: HashMap<String, u16> = HashMap::new();

    Some(eval(
        &circuit,
        &mut cache,
        &Source::Identifier("a".to_string()),
    ))
}

fn part_two(input: &str) -> Option<impl Display> {
    let mut circuit: HashMap<String, Expr> = input
        .lines()
        .map(|l| l.split_once("->").unwrap())
        .map(|(expr, wire)| (wire.trim().to_string(), parse_expr(expr)))
        .collect();

    let mut cache: HashMap<String, u16> = HashMap::new();

    let a = eval(&circuit, &mut cache, &Source::Identifier("a".to_string()));
    let b = circuit.get_mut("b").unwrap();
    *b = Expr::Direct(Source::Value(a));

    cache.clear();

    Some(eval(
        &circuit,
        &mut cache,
        &Source::Identifier("a".to_string()),
    ))
}
