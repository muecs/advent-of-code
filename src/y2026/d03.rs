//! Day 3: Foggy Forest

use std::collections::BTreeSet;

type Points = BTreeSet<(i16, i16)>;

/// number of grid-aligned squares
pub fn a(input: &Vec<&str>) -> String {
    let points = parse_input(input);
    let mut n = 0usize;
    for &p in &points {
        for &q in points.range((p.0, p.1 + 1)..=(p.0, i16::MAX)) {
            let d = q.1 - p.1;
            let s = (p.0 - d, p.1);
            let t = (q.0 - d, q.1);
            if points.contains(&s) && points.contains(&t) {
                n += 1;
            }
        }
    }
    n.to_string()
}

/// number of rotated squares
pub fn b(input: &Vec<&str>) -> String {
    let points = parse_input(input);
    let mut n = 0usize;
    for &p in &points {
        for &q in &points {
            let d = (q.0 - p.0, q.1 - p.1);
            if d.0 <= 0 || d.1 < 0 {
                continue;
            }
            let s = (p.0 - d.1, p.1 + d.0);
            let t = (q.0 - d.1, q.1 + d.0);
            if points.contains(&s) && points.contains(&t) {
                n += 1;
            }
        }
    }
    n.to_string()
}

fn parse_input(input: &Vec<&str>) -> Points {
    let mut points = Points::new();
    for (y, line) in input.iter().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                points.insert((x as i16, y as i16));
            }
        }
    }
    points
}

#[test]
pub fn test() {
    let input1 = vec![
        "#...#",
        ".....",
        ".....",
        ".....",
        "#...#",
    ];

    let input2 = vec![
        ".#..#",
        ".....",
        ".....",
        ".#..#",
        ".....",
    ];

    let input3 = vec![
        ".....",
        ".....",
        ".##..",
        ".##..",
        ".....",
    ];

    let input4 = vec![
        "#.###",
        ".##.#",
        "##.##",
        ".#.#.",
        ".##.#",
    ];

    let input5 = vec![
        "#..#",
        ".##.",
        ".##.",
        "#..#",
    ];

    let input6 = vec![
        "#...#",
        ".....",
        "..#.#",
        ".....",
        "#.#.#",
    ];

    let input7 = vec![
        "#...#..",
        ".......",
        "..#...#",
        ".......",
        "#...#..",
        ".......",
        "..#...#",
    ];

    let input8 = vec![
        ".##..",
        ".##.#",
        ".....",
        "#.##.",
        "..##.",
    ];

    let input9 = vec![
        "#.#.#",
        ".....",
        "#.#.#",
        ".....",
        "#.#.#",
    ];

    let input10 = vec![
        "#####",
        "#####",
        "#####",
        "#####",
        "#####",
    ];

    let input11 = vec![
        ".#...",
        "....#",
        ".....",
        "#....",
        "...#.",
    ];

    let input12 = vec![
        "..#..",
        ".....",
        "#...#",
        ".....",
        "..#..",
    ];

    let input13 = vec![
        "....#..",
        ".......",
        "#......",
        ".......",
        "......#",
        ".......",
        "..#....",
    ];

    let input14 = vec![
        "..#....",
        "....#..",
        ".#....#",
        "...#...",
        "#....#.",
        "..#....",
        "....#..",
    ];

    let input15 = vec![
        "#######",
        "#######",
        "#######",
        "#######",
        "#######",
        "#######",
        "#######",
    ];

    assert_eq!(a(&input1), "1");
    assert_eq!(a(&input2), "1");
    assert_eq!(a(&input3), "1");
    assert_eq!(a(&input4), "1");
    assert_eq!(a(&input5), "2");
    assert_eq!(a(&input6), "2");
    assert_eq!(a(&input7), "2");
    assert_eq!(a(&input8), "2");
    assert_eq!(a(&input9), "5");
    assert_eq!(a(&input10), "30");
    assert_eq!(a(&input11), "0");
    assert_eq!(a(&input12), "0");
    assert_eq!(a(&input13), "0");
    assert_eq!(a(&input14), "0");
    // assert_eq!(a(&input15), "");

    assert_eq!(b(&input1), "1");
    assert_eq!(b(&input2), "1");
    assert_eq!(b(&input3), "1");
    assert_eq!(b(&input4), "5");
    assert_eq!(b(&input5), "2");
    assert_eq!(b(&input6), "2");
    assert_eq!(b(&input7), "4");
    assert_eq!(b(&input8), "3");
    assert_eq!(b(&input9), "6");
    // assert_eq!(b(&input10), "");
    assert_eq!(b(&input11), "1");
    assert_eq!(b(&input12), "1");
    assert_eq!(b(&input13), "1");
    assert_eq!(b(&input14), "6");
    assert_eq!(b(&input15), "196");
}
