use std::collections::HashMap;
use std::collections::HashSet;
use std::fmt::Display;

aoc_rust::solution!(2015, 9);

type Graph<'a> = HashMap<&'a str, HashMap<&'a str, u32>>;

fn dfs<'a>(graph: &'a Graph, seen: &mut HashSet<&'a str>, start: &str) -> u32 {
    if seen.len() == graph.len() {
        return 0;
    }

    let mut min_dist = u32::MAX;
    for (neigh, dist) in graph[start].iter() {
        if seen.contains(neigh) {
            continue;
        }
        seen.insert(neigh);
        let new_dist = dist + dfs(graph, seen, neigh);
        seen.remove(neigh);
        min_dist = min_dist.min(new_dist);
    }
    min_dist
}

fn part_one(input: &str) -> Option<impl Display> {
    let mut graph: Graph = HashMap::new();
    for line in input.lines() {
        let (route, dist) = line.split_once(" = ").unwrap();
        let (a, b) = route.split_once(" to ").unwrap();
        let dist: u32 = dist.parse().unwrap();
        graph.entry(a).or_default().insert(b, dist);
        graph.entry(b).or_default().insert(a, dist);
    }

    let mut min_dist = u32::MAX;
    for &start in graph.keys() {
        let dist = dfs(&graph, &mut HashSet::from([start]), start);
        min_dist = min_dist.min(dist);
    }

    Some(min_dist)
}

fn dfs_longest<'a>(graph: &'a Graph, seen: &mut HashSet<&'a str>, start: &str) -> u32 {
    if seen.len() == graph.len() {
        return 0;
    }

    let mut max_dist = u32::MIN;
    for (neigh, dist) in graph[start].iter() {
        if seen.contains(neigh) {
            continue;
        }
        seen.insert(neigh);
        let new_dist = dist + dfs_longest(graph, seen, neigh);
        seen.remove(neigh);
        max_dist = max_dist.max(new_dist);
    }
    max_dist
}

fn part_two(input: &str) -> Option<impl Display> {
    let mut graph: Graph = HashMap::new();
    for line in input.lines() {
        let (route, dist) = line.split_once(" = ").unwrap();
        let (a, b) = route.split_once(" to ").unwrap();
        let dist: u32 = dist.parse().unwrap();
        graph.entry(a).or_default().insert(b, dist);
        graph.entry(b).or_default().insert(a, dist);
    }

    let mut max_dist = u32::MIN;
    for &start in graph.keys() {
        let dist = dfs_longest(&graph, &mut HashSet::from([start]), start);
        max_dist = max_dist.max(dist);
    }

    Some(max_dist)
}
