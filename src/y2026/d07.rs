//! Day 7: Lava Flows

use std::collections::{BTreeMap, HashMap};

/// location of `SHOVEL` following instructions
pub fn a(input: &Vec<&str>) -> String {
    let (ids, equations) = parse_input(input);
    solve(ids["SHOVEL"], equations)
}

/// location of `X` following instructions
pub fn b(input: &Vec<&str>) -> String {
    let (ids, equations) = parse_input(input);
    solve(ids["X"], equations)
}

/// coefficients by location index
type Row = BTreeMap<usize, f64>;

/// `row * locations = rhs`, for x and y
type Equation = (Row, [f64; 2]);

/// solved equations by their pivot location, holding only unsolved locations
type Pivots = HashMap<usize, Equation>;

/// solves all instructions together as linear equations, which also handles
/// cycles that can't be resolved step-by-step
fn solve(target: usize, equations: Vec<Equation>) -> String {
    let mut pivots = Pivots::new();
    for (row, rhs) in equations {
        add_equation(&mut pivots, row, rhs);
    }
    match pivots.get(&target) {
        Some((row, [x, y])) if row.is_empty() => format!("{},{}", x.round(), y.round()),
        _ => String::new(),
    }
}

/// maps names to indices and turns each instruction into an equation
fn parse_input<'a>(input: &Vec<&'a str>) -> (HashMap<&'a str, usize>, Vec<Equation>) {
    let coord = |s: &str| {
        let (x, y) = s.split_once(',').unwrap();
        [x.parse().unwrap(), y.parse().unwrap()]
    };
    let mut ids = HashMap::new();
    let equations = input
        .iter()
        .map(|line| {
            let parts = line.split_ascii_whitespace().collect::<Vec<_>>();
            let (terms, rhs) = match parts[..] {
                // x = p
                [x, _, "at", p] => (vec![(x, 1.0)], coord(p)),
                // y - x = d
                [y, _, d, "from", x] => (vec![(y, 1.0), (x, -1.0)], coord(d)),
                // 2z - x - y = 0
                [z, _, "between", x, _, y] => (vec![(z, 2.0), (x, -1.0), (y, -1.0)], [0.0; 2]),
                _ => unreachable!(),
            };
            let mut row = Row::new();
            for (name, k) in terms {
                let next = ids.len();
                *row.entry(*ids.entry(name).or_insert(next)).or_default() += k;
            }
            (row, rhs)
        })
        .collect();
    (ids, equations)
}

fn add_equation(pivots: &mut Pivots, mut row: Row, mut rhs: [f64; 2]) {
    // replace already solved locations
    for (col, f) in row.clone() {
        if let Some((prow, prhs)) = pivots.get(&col) {
            row.remove(&col);
            axpy(&mut row, &mut rhs, -f, prow, prhs);
        }
    }
    let (col, f) = row.pop_first().unwrap();
    row.values_mut().for_each(|v| *v /= f);
    let rhs = rhs.map(|v| v / f);
    // remove the new location from the other equations
    for (prow, prhs) in pivots.values_mut() {
        if let Some(g) = prow.remove(&col) {
            axpy(prow, prhs, -g, &row, &rhs);
        }
    }
    pivots.insert(col, (row, rhs));
}

/// adds `f * src` to `row`, and likewise for `rhs`
fn axpy(row: &mut Row, rhs: &mut [f64; 2], f: f64, src: &Row, src_rhs: &[f64; 2]) {
    for (&c, &v) in src {
        let e = row.entry(c).or_default();
        *e += f * v;
        if e.abs() < 1e-9 {
            row.remove(&c);
        }
    }
    rhs[0] += f * src_rhs[0];
    rhs[1] += f * src_rhs[1];
}

#[test]
pub fn test() {
    let input = vec![
        "A is at 10606,13707",
        "B is +17,-161 from A",
        "C is -91,+60 from D",
        "E is at 10379,13888",
        "G is +0,-0 from H",
        "SHOVEL is between F and C",
        "F is at 9960,13817",
        "D is between E and B",
    ];

    assert_eq!(a(&input), "10185,13797");
    // assert_eq!(b(&input), "");
}
