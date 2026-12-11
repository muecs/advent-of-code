//! Day 10: Icy Expanse

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

/// product of sums of individual shortest path lengths
pub fn a(input: &Vec<&str>) -> String {
    let mut maps = parse_input(input);
    maps.iter_mut()
        .map(|map| find_single_shortest_paths_sum(map))
        .product::<usize>()
        .to_string()
}

/// product of simultaneous shortest path lengths
pub fn b(input: &Vec<&str>) -> String {
    let maps = parse_input(input);
    maps.iter()
        .map(|map| find_multi_shortest_path(map))
        .product::<usize>()
        .to_string()
}

/// cumulative length of shortest paths from robots to shelters
fn find_single_shortest_paths_sum(map: &mut Vec<Vec<u8>>) -> usize {
    // start positions are always in second line
    let robots = map[1]
        .iter()
        .enumerate()
        .filter_map(|(i, &b)| (b == b'@').then(|| i))
        .collect::<Vec<_>>();
    assert_ne!(robots.len(), 0);

    robots
        .iter()
        .map(|&i| {
            // BFS to find shelter
            let mut q = VecDeque::from([(i, 1, 0)]);
            while let Some((x, y, dist)) = q.pop_front() {
                map[y][x] = b'x'; // visited
                for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                    let nx = x.saturating_add_signed(dx);
                    let ny = y.saturating_add_signed(dy);
                    match map[ny][nx] {
                        b'S' => return dist + 1,
                        b'.' => q.push_back((nx, ny, dist + 1)),
                        _ => (),
                    }
                }
            }
            usize::MAX
        })
        .sum()
}

/// length of shortest path moving robots simultaneously to shelters
fn find_multi_shortest_path(map: &Vec<Vec<u8>>) -> usize {
    // end positions are always in the second-to-last line
    let shelters = map[map.len() - 2]
        .iter()
        .enumerate()
        .filter_map(|(i, &b)| (b == b'S').then(|| (i, map.len() - 2)))
        .collect::<Vec<_>>();

    let mut dists = vec![vec![u16::MAX; map[0].len()]; map.len()];
    for &(sx, sy) in &shelters {
        // populate distance map with BFS from shelter
        dists[sy][sx] = 0;
        let mut q = VecDeque::from([(sx, sy)]);
        while let Some((x, y)) = q.pop_front() {
            for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                let nx = x.saturating_add_signed(dx);
                let ny = y.saturating_add_signed(dy);
                if map[ny][nx] != b'#' && dists[ny][nx] == u16::MAX {
                    dists[ny][nx] = dists[y][x] + 1;
                    q.push_back((nx, ny));
                }
            }
        }
    }

    // start positions are always in second line
    let robots = map[1]
        .iter()
        .enumerate()
        .filter_map(|(i, &b)| (b == b'@').then(|| (i, 1usize)))
        .collect::<Vec<_>>();

    // state packs each robot's flat cell index into `bits` bits of a u128
    let w = map[0].len();
    let grid = map.concat();
    let dists = dists.concat();
    let n = robots.len();
    let bits = usize::BITS - (grid.len() - 1).leading_zeros();
    let mask = (1u128 << bits) - 1;
    assert!(n as u32 * bits <= u128::BITS, "too many robots to pack state");
    let cells = move |s: u128| (0..n as u32).map(move |i| ((s >> (bits * i)) & mask) as usize);
    let h = |s: u128| cells(s).map(|c| dists[c]).max().unwrap();
    let start = robots
        .iter()
        .enumerate()
        .fold(0u128, |s, (i, &(x, y))| s | ((y * w + x) as u128) << (bits * i as u32));

    // A* to find all shelters at once
    let mut best = HashMap::from([(start, 0u16)]);
    let mut q = BinaryHeap::from([(Reverse(h(start)), 0u16, start)]);
    while let Some((_, dist, state)) = q.pop() {
        if h(state) == 0 {
            println!("All robots reached shelters at distance {}", dist);
            return dist as usize;
        }
        if best[&state] < dist {
            continue;
        }
        for offset in [w as isize, 1, -(w as isize), -1] {
            let next = cells(state).enumerate().fold(0u128, |s, (i, c)| {
                let nc = c.wrapping_add_signed(offset);
                let c = if grid[nc] != b'#' { nc } else { c };
                s | (c as u128) << (bits * i as u32)
            });
            let nd = dist + 1;
            if next != state && best.get(&next).map_or(true, |&d| nd < d) {
                best.insert(next, nd);
                q.push((Reverse(nd + h(next)), nd, next));
            }
        }
    }
    usize::MAX
}

fn parse_input(input: &Vec<&str>) -> Vec<Vec<Vec<u8>>> {
    let mut maps = Vec::from([Vec::new()]);
    for line in input {
        if line.is_empty() {
            maps.push(Vec::new());
        } else {
            maps.last_mut().unwrap().push(line.as_bytes().to_vec());
        }
    }
    maps
}

#[test]
pub fn test() {
    let input = vec![
        "###################",
        "#@#...#@....#@....#",
        "#.#.#.#.###.#.#####",
        "#...#.#.#.#.#.#...#",
        "#.#####.#.#.#.#.#.#",
        "#....S#...#S#...#S#",
        "###################",
        "",
        "#########################",
        "#@..#.#@....#@..#.#@....#",
        "#.###.#.#####.#.#.#####.#",
        "#.....#.#...#.#.#.#.#...#",
        "#####.#.#.###.###.#.#.###",
        "#....S#....S#....S#....S#",
        "#########################",
        "",
        "#########################",
        "#@..#...#@....#.#@......#",
        "#.#.#.#.#.#####.#.#.#####",
        "#.#...#.#.#.....#.#.....#",
        "#.#######.#.###.#.#####.#",
        "#...#...#.#...#.#.#...#.#",
        "#.#.#.###.###.#.#.###.#.#",
        "#.#....S#.....#S#...#..S#",
        "#########################",
    ];

    assert_eq!(a(&input), "48384");
    assert_eq!(b(&input), "11424");
}
