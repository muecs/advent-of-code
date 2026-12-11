//! Day 11: Sprawling Warehouse

/// output of program with input `2026`
pub fn a(input: &Vec<&str>) -> String {
    let mut acc = 2026;
    for &line in input {
        let line = &line[6..];
        let cond = line.find(" if acc ");
        if let Some(pos) = cond {
            // check condition first
            let sign = &line[pos + 8..pos + 9];
            let val = line[pos + 10..].parse::<i64>().unwrap();
            match sign {
                "<" => {
                    if acc >= val {
                        continue;
                    }
                }
                ">" => {
                    if acc <= val {
                        continue;
                    }
                }
                _ => unreachable!(),
            }
        }
        if line.starts_with("acc") {
            let val = line[6..cond.unwrap_or(line.len())].parse::<i64>().unwrap();
            acc += val;
        } else {
            let val = line[..cond.unwrap_or(line.len()) - 6]
                .parse::<i64>()
                .unwrap();
            acc = val - acc;
        }
    }
    acc.to_string()
}

/// number of inputs producing output `2026`
pub fn b(input: &Vec<&str>) -> String {
    let mut candidates = vec![(2026i64, 2026i64)];
    for &line in input.iter().rev() {
        let seg = line[6..].split_ascii_whitespace().collect::<Vec<_>>();

        let (acc_first, val) = if seg[0] == "acc" {
            (true, seg[2].parse::<i64>().unwrap())
        } else {
            (false, seg[0].parse::<i64>().unwrap())
        };

        let condition = (seg.len() > 3).then(|| (seg[5], seg[6].parse::<i64>().unwrap()));

        let mut next = Vec::new();
        for &(lo, hi) in &candidates {
            let (before_lo, before_hi) = if acc_first {
                (lo - val, hi - val)
            } else {
                (val - hi, val - lo)
            };
            let mut add = |lo, hi| {
                if lo <= hi {
                    next.push((lo, hi));
                }
            };
            match condition {
                Some(("<", threshold)) => {
                    add(lo.max(threshold), hi);
                    add(before_lo, before_hi.min(threshold - 1));
                }
                Some((">", threshold)) => {
                    add(lo, hi.min(threshold));
                    add(before_lo.max(threshold + 1), before_hi);
                }
                Some(_) => unreachable!(),
                None => add(before_lo, before_hi),
            }
        }
        next.sort_unstable();
        candidates.clear();
        for (lo, hi) in next {
            if let Some((_, last_hi)) = candidates.last_mut()
                && lo <= *last_hi + 1
            {
                *last_hi = (*last_hi).max(hi);
            } else {
                candidates.push((lo, hi));
            }
        }
    }
    candidates
        .iter()
        .map(|(lo, hi)| hi - lo + 1)
        .sum::<i64>()
        .to_string()
}

#[test]
pub fn test() {
    let input = vec![
        "acc = acc + 48 if acc < 460",
        "acc = 1538 - acc",
        "acc = 2109 - acc if acc > 1055",
        "acc = acc + 513",
        "acc = acc + -8 if acc > 1554",
        "acc = 3937 - acc",
        "acc = 4773 - acc if acc > 2385",
        "acc = acc + 1 if acc > 2380",
        "acc = 4765 - acc if acc < 2382",
        "acc = acc + -1 if acc < 2384",
        "acc = 4769 - acc if acc < 2385",
        "acc = acc + -359",
    ];

    assert_eq!(a(&input), "3545");
    assert_eq!(b(&input), "40");
}

#[test]
fn reverse_interval_conditions() {
    assert_eq!(b(&vec!["acc = acc + -1 if acc > 2026"]), "2");
    assert_eq!(b(&vec!["acc = acc + 1 if acc < 2026"]), "2");
    assert_eq!(b(&vec!["acc = 4052 - acc if acc > 2026"]), "1");
    assert_eq!(b(&vec!["acc = 4054 - acc if acc > 2026"]), "2");
    assert_eq!(
        b(&vec![
            "acc = acc + -2 if acc > 2027",
            "acc = acc + -1 if acc > 2026",
        ]),
        "4"
    );
}
