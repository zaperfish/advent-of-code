use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Display,
};

aoc_rust::solution!(2026, 6);

fn part_one(input: &str) -> Option<impl Display> {
    let graph = parse_graph(input);
    let mut distances: HashMap<usize, HashSet<u32>> = HashMap::new();

    for (&start, _) in graph.iter().filter(|(_, n)| n.len() == 2) {
        let mut visited = HashSet::new();
        let mut queue = VecDeque::from([(start, 0u32)]);

        while let Some((u, dist)) = queue.pop_front() {
            distances.entry(u).or_default().insert(dist);

            for &v in &graph[&u] {
                if visited.insert(v) {
                    queue.push_back((v, dist + 1));
                }
            }
        }
    }

    let (middle, _) = distances.into_iter().find(|(_, d)| d.len() == 1).unwrap();
    Some(middle)
}

fn part_two(input: &str) -> Option<impl Display> {
    let graph = parse_graph(input);
    let mut anchors = vec![(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

    for (&u, _) in &graph {
        let res = multilateration_manhattan(2026, &graph, &anchors);
        if res.len() == 1 {
            let &(x, y) = res.iter().next().unwrap();
            return Some(format!("{x},{y}"));
        }

        let next = multilateration_manhattan(u, &graph, &anchors);
        if next.len() == 1 {
            let &(x, y) = next.iter().next().unwrap();
            anchors.push((u, (x, y)));
        }
    }

    panic!("expected answer");
}

fn multilateration_manhattan(
    target: usize,
    graph: &HashMap<usize, Vec<usize>>,
    anchors: &[(usize, (i64, i64))],
) -> HashSet<(i64, i64)> {
    let distances = bfs(target, graph);
    let mut coords = HashSet::new();

    for &(u, (x, y)) in anchors {
        let set = manhattan_ring((x, y), distances[&u] as i64);
        if coords.is_empty() {
            coords = set;
        } else {
            coords = coords.intersection(&set).copied().collect();
        }
    }

    coords
}

fn bfs(start: usize, graph: &HashMap<usize, Vec<usize>>) -> HashMap<usize, u32> {
    let mut visited = HashSet::new();
    let mut queue = VecDeque::from([(start, 0u32)]);
    let mut distances: HashMap<usize, u32> = HashMap::new();

    while let Some((u, dist)) = queue.pop_front() {
        distances.insert(u, dist);

        for &v in &graph[&u] {
            if visited.insert(v) {
                queue.push_back((v, dist + 1));
            }
        }
    }

    distances
}

fn manhattan_ring((cx, cy): (i64, i64), r: i64) -> HashSet<(i64, i64)> {
    let mut points = HashSet::new();

    for dx in -r..=r {
        let dy = r - dx.abs();
        points.insert((cx + dx, cy + dy));
        points.insert((cx + dx, cy - dy));
    }

    points
}

fn parse_graph(s: &str) -> HashMap<usize, Vec<usize>> {
    let mut graph: HashMap<usize, Vec<usize>> = HashMap::new();

    for line in s.lines() {
        let (node, rest) = line.split_once('-').unwrap();
        let node: usize = node.parse().unwrap();
        for other in rest.split(',') {
            let other: usize = other.parse().unwrap();
            graph.entry(node).or_default().push(other);
            graph.entry(other).or_default().push(node);
        }
    }

    graph
}
