//! Day 6: Obscured Airfield

use std::collections::{HashMap, VecDeque};

/// ID of light in middle of connected grid
pub fn a(input: &Vec<&str>) -> String {
    let graph = parse_input(input);
    let (d0, d1, w) = corner_distances(&graph);

    // center node is at distance w-1 from both corners
    let center = d0
        .iter()
        .find(|&(node, &dist)| dist == w - 1 && d1[node] == w - 1)
        .unwrap()
        .0;
    center.to_string()
}

/// coords of light 2026 (7) in correctly oriented grid
pub fn b(input: &Vec<&str>) -> String {
    let graph = parse_input(input);
    let (d0, d1, w) = corner_distances(&graph);

    // positions of lights 1/2/3 with origin at first corner
    let local = |i: usize| {
        (
            ((d0[&i] + w - 1 - d1[&i]) / 2) as i64,
            ((d0[&i] + d1[&i] + 1 - w) / 2) as i64,
        )
    };
    let p = (1..=3).map(local).collect::<Vec<_>>();

    #[cfg(test)]
    let (q, target) = (vec![(11, 20), (10, 22), (12, 20)], 7);
    #[cfg(not(test))]
    let (q, target) = (vec![(47i64, 30i64), (29, 59), (56, 35)], 2026);

    // solve q = Ap + t
    let (a1, a2) = ((p[1].0 - p[0].0, p[1].1 - p[0].1), (p[2].0 - p[0].0, p[2].1 - p[0].1));
    let (b1, b2) = ((q[1].0 - q[0].0, q[1].1 - q[0].1), (q[2].0 - q[0].0, q[2].1 - q[0].1));
    let det = a1.0 * a2.1 - a1.1 * a2.0;
    assert_ne!(det, 0, "given lights are collinear");

    // Cramer's rule for each row of A
    let row = |b1: i64, b2: i64| ((b1 * a2.1 - b2 * a1.1) / det, (a1.0 * b2 - a2.0 * b1) / det);
    let m = [row(b1.0, b2.0), row(b1.1, b2.1)];
    let t = (
        q[0].0 - m[0].0 * p[0].0 - m[0].1 * p[0].1,
        q[0].1 - m[1].0 * p[0].0 - m[1].1 * p[0].1,
    );

    let (u, v) = local(target);
    let x = m[0].0 * u + m[0].1 * v + t.0;
    let y = m[1].0 * u + m[1].1 * v + t.1;
    format!("{x},{y}")
}

type Graph = HashMap<usize, Vec<usize>>;
type Distances = HashMap<usize, usize>;

/// Determines distances of every node from `start` using BFS
fn find_distances(graph: &Graph, start: usize) -> Distances {
    let mut dists = Distances::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(node) = queue.pop_front() {
        let dist = dists[&node] + 1;
        for &adj in &graph[&node] {
            dists.entry(adj).or_insert_with(|| {
                queue.push_back(adj);
                dist
            });
        }
    }
    dists
}

/// Returns BFS distances from two adjacent corners (w-1 steps away) and the grid width
fn corner_distances(graph: &Graph) -> (Distances, Distances, usize) {
    let w = graph.len().isqrt();
    let c0 = *graph.iter().find(|(_, adj)| adj.len() == 2).unwrap().0;
    let d0 = find_distances(graph, c0);
    let c1 = *graph
        .iter()
        .find(|&(node, adj)| adj.len() == 2 && d0[node] == w - 1)
        .unwrap()
        .0;
    let d1 = find_distances(graph, c1);
    (d0, d1, w)
}

/// Builds undirected graph from directed adjacency list input
fn parse_input(input: &Vec<&str>) -> Graph {
    let mut graph = Graph::new();
    for line in input {
        let (id, adj) = line
            .split_once('-')
            .map(|(id, adj)| {
                (
                    id.parse::<usize>().unwrap(),
                    adj.split(',')
                        .map(|s| s.parse::<usize>().unwrap())
                        .collect::<Vec<usize>>(),
                )
            })
            .unwrap();
        for &a in &adj {
            graph.entry(a).or_default().push(id);
        }
        graph.entry(id).or_default().extend(adj);
    }
    graph
}

#[test]
pub fn test() {
    let input = vec!["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"];

    assert_eq!(a(&input), "6");
    assert_eq!(b(&input), "12,22");
}
