//! Day 1: Dusty Shed

/// product of the three most common IDs
pub fn a(input: &Vec<&str>) -> String {
    let ids = parse_input(input);
    common_product(&ids, 3, true).to_string()
}

/// product of the three least common IDs
pub fn b(input: &Vec<&str>) -> String {
    let ids = parse_input(input);
    common_product(&ids, 3, false).to_string()
}

fn parse_input(input: &Vec<&str>) -> Vec<usize> {
    input.iter().map(|s| s.parse::<usize>().unwrap()).collect()
}

fn common_product(numbers: &Vec<usize>, count: usize, most: bool) -> usize {
    let mut counts = std::collections::HashMap::new();
    for &n in numbers {
        *counts.entry(n).or_insert(0) += 1;
    }
    let mut common = counts.into_iter().collect::<Vec<_>>();
    if most {
        common.sort_by(|a, b| b.1.cmp(&a.1));
    } else {
        common.sort_by(|a, b| a.1.cmp(&b.1));
    }
    common
        .iter()
        .take(count)
        .map(|&(id, _)| id)
        .product::<usize>()
}

#[test]
pub fn test() {
    let input = vec![
        "57", "57", "55", "57", "76", "78", "57", "45", "43", "78", "43", "76", "43", "78", "57",
        "45", "57", "76", "43", "43", "76",
    ];

    assert_eq!(a(&input), "186276");
    assert_eq!(b(&input), "193050");
}
