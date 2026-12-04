//! Day 4: Perilous Pier

/// total length of shortest repeating substrings
pub fn a(input: &Vec<&str>) -> String {
    input
        .iter()
        .map(|s| find_min_len(s.as_bytes()))
        .sum::<usize>()
        .to_string()
}

/// length of shortest repeating substring of concatenated input
pub fn b(input: &Vec<&str>) -> String {
    let concatenated = input.join("");
    find_min_len(concatenated.as_bytes()).to_string()
}

/// Determines the shortest instruction that can generate the barcode through
/// repetition, replacing '?' with any character.
fn find_min_len(barcode: &[u8]) -> usize {
    let n = barcode.len();
    for period in 1..=n {
        // valid if the characters at period multiples match, ignoring '?'
        let mut valid = true;
        'outer: for i in 0..period {
            let mut first = b'?';
            for &c in barcode[i..].iter().step_by(period) {
                if c == b'?' {
                    continue;
                }
                if first == b'?' {
                    first = c;
                } else if first != c {
                    valid = false;
                    break 'outer;
                }
            }
        }
        if valid {
            return period;
        }
    }
    0
}

#[test]
pub fn test() {
    let input1 = vec![
        "rgbrgbrgbr",
        "?rv",
        "o??v???y",
        "??bg?v??",
        "??b?????",
        "???",
    ];

    assert_eq!(find_min_len(&input1[0].as_bytes()), 3); // "rgb"
    assert_eq!(find_min_len(&input1[1].as_bytes()), 2); // "vr"
    assert_eq!(find_min_len(&input1[2].as_bytes()), 5); // "ovyvo"
    assert_eq!(find_min_len(&input1[3].as_bytes()), 4); // "bvbg"
    assert_eq!(find_min_len(&input1[4].as_bytes()), 1); // "b"
    assert_eq!(find_min_len(&input1[5].as_bytes()), 1); // any

    assert_eq!(a(&input1), "16"); // 3 + 2 + 5 + 4 + 1 + 1

    let input2 = vec![
        "rro??", "?g", "?g???", "??r?????", "??g?", "??", "yy?v?o", "???v", "b?g??", "?y??v?or",
        "????r?o", "??", "?????", "?r??v?r",
    ];

    assert_eq!(b(&input2), "16");
}
