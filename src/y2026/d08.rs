//! Day 8: Word Pass

/// generate password from input params
pub fn a(input: &Vec<&str>) -> String {
    let (seed, start, length) = parse_input(input);
    generate_password(&seed, start, length)
}

/// generate password with start + 100000000000000
pub fn b(input: &Vec<&str>) -> String {
    let (seed, start, length) = parse_input(input);
    generate_password(&seed, start + 100000000000000, length)
}

fn generate_password(seed: &Vec<u8>, start: usize, length: usize) -> String {
    // Step N: find the N letters that start from the Nth letter in the string,
    // and copy those letters in the reverse order to the end of the string
    //
    // 12345 1 32 543 3154 52314 345231
    // abcde a cb edc caed ebcae cdebca

    let password = (start - 1..start + length - 1)
        .map(|mut p| {
            // trace position back to the seed index it was copied from
            while p >= seed.len() {
                let r = p - seed.len();
                // m steps completed before r, i.e. largest m with m(m+1)/2 <= r
                let m = ((8 * r + 1).isqrt() - 1) / 2;
                // offset i in step m+1's block is a reverse copy of index m..2m+1
                let i = r - m * (m + 1) / 2;
                p = 2 * m - i;
            }
            seed[p]
        })
        .collect();
    String::from_utf8(password).unwrap()
}

fn parse_input(input: &Vec<&str>) -> (Vec<u8>, usize, usize) {
    let seed = input[0][6..].as_bytes().to_vec();
    let start = input[1][16..].parse().unwrap();
    let length = input[2][17..].parse().unwrap();
    (seed, start, length)
}

#[test]
pub fn test() {
    let input = vec!["Seed: abcde", "Password start: 60", "Password length: 8"];

    assert_eq!(a(&input), "dceacbed");
    assert_eq!(b(&input), "edebcaac");
}
