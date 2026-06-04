use array_description::{count_bruteforce, count_dp};

#[test]
fn test_small_case() {
    let n = 4;
    let m = 3;
    let arr = vec![0, 0, 0, 0];

    let brute = count_bruteforce(n, m, &arr);
    let dp = count_dp(n, m, &arr);

    assert_eq!(brute, dp);
}

#[test]
fn test_fixed_case() {
    let n = 3;
    let m = 5;
    let arr = vec![2, 0, 2];

    let brute = count_bruteforce(n, m, &arr);
    let dp = count_dp(n, m, &arr);

    assert_eq!(brute, dp);
}