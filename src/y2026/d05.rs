//! Day 5: Rhythmic Factory

use std::collections::HashSet;

/// sum of numbers reachable with max 3 button presses
pub fn a(input: &Vec<&str>) -> String {
    let ops = parse_input(input);
    reachable_sum(&ops, 3).to_string()
}

/// sum of numbers reachable with any number of button presses (max 4 digits)
pub fn b(input: &Vec<&str>) -> String {
    let ops = parse_input(input);
    reachable_sum(&ops, usize::MAX).to_string()
}

type Op = Box<dyn Fn(usize) -> usize>;

fn reachable_sum(ops: &Vec<Op>, max_presses: usize) -> usize {
    let mut reachable = HashSet::new();
    let mut current = vec![0];
    for _ in 0..max_presses {
        current = current
            .iter()
            .flat_map(|&n| ops.iter().map(move |op| op(n)))
            .filter(|r| (1..10000).contains(r) && reachable.insert(*r))
            .collect();
        if current.is_empty() {
            break;
        }
    }
    reachable.iter().sum::<usize>()
}

fn parse_input(input: &Vec<&str>) -> Vec<Op> {
    input
        .first()
        .unwrap()
        .as_bytes()
        .split(|&b| b == b' ')
        .map(|button| -> Op {
            match button[1] {
                b'0'..=b'9' if button[2] == b']' => {
                    let digit = (button[1] - b'0') as usize;
                    Box::new(move |n| n * 10 + digit)
                }
                b'*' => {
                    let factor = (button[2] - b'0') as usize;
                    Box::new(move |n| n * factor)
                }
                b'/' => {
                    let divisor = (button[2] - b'0') as usize;
                    Box::new(move |n| n / divisor)
                }
                b'o' => Box::new(|n| format!("{:o}", n).parse().unwrap_or(0)), // oct
                b'b' => Box::new(|n| n / 10),                                  // bksp
                _ => {
                    let (from, to) = (button[1] as char, (button[4] as char).to_string());
                    Box::new(move |n| n.to_string().replace(from, &to).parse().unwrap_or(0))
                }
            }
        })
        .collect()
}

#[test]
pub fn test() {
    let input = vec!["[9] [*9] [/2] [1->9] [oct] [bksp]"];

    assert_eq!(a(&input), "4268");
    assert_eq!(b(&input), "35332647");
}
