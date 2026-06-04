use std::io::{self, Read};
use array_description::count_dp;

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();

    let n: usize = it.next().unwrap().parse().unwrap();
    let m: usize = it.next().unwrap().parse().unwrap();

    let mut arr = vec![0usize; n];
    for i in 0..n {
        arr[i] = it.next().unwrap().parse().unwrap();
    }

    println!("{}", count_dp(n, m, &arr));
}