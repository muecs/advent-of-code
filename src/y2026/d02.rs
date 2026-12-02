//! Day 2: Fulminating Farmland

/// distance travelled following waypoints
pub fn a(input: &Vec<&str>) -> String {
    let waypoints = parse_input(input);
    distance(&waypoints).to_string()
}

/// maximum distance travelled following rearranged waypoints
pub fn b(input: &Vec<&str>) -> String {
    let mut waypoints = parse_input(input);
    waypoints.sort_by(|a, b| b.cmp(a));
    distance(&waypoints).to_string()
}

fn distance(waypoints: &Vec<i8>) -> isize {
    // roygbv
    waypoints
        .iter()
        .map(|&wp| wp as isize)
        .fold(0isize, |acc, wp| {
            acc + (if wp > acc % 6 { wp } else { wp + 6 }) - acc % 6
        })
}

fn parse_input(input: &Vec<&str>) -> Vec<i8> {
    input
        .first()
        .unwrap()
        .chars()
        .map(|c| match c {
            'r' => 6, // wrap around
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!("Invalid waypoint"),
        })
        .collect()
}

#[test]
pub fn test() {
    assert_eq!(a(&vec!["obbvb"]), "16");
    assert_eq!(a(&vec!["roygbv"]), "11");
    assert_eq!(a(&vec!["vbgyor"]), "30");
    assert_eq!(a(&vec!["vvvvvv"]), "35");

    assert_eq!(b(&vec!["rybryb"]), "32");
    assert_eq!(b(&vec!["vrvbvg"]), "33");
    assert_eq!(b(&vec!["groovyyoyo"]), "55");
    assert_eq!(b(&vec!["roygbvroygbvroygbv"]), "103");
}
