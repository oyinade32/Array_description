pub const MOD: i64 = 1_000_000_007;

pub fn count_bruteforce(n: usize, m: usize, arr: &[usize]) -> i64 {
    fn dfs(pos: usize, n: usize, m: usize, arr: &[usize], current: &mut Vec<usize>) -> i64 {
        if pos == n {
            // validate
            for i in 1..n {
                if (current[i] as i32 - current[i - 1] as i32).abs() > 1 {
                    return 0;
                }
            }
            return 1;
        }

        let mut ways = 0;

        if arr[pos] != 0 {
            current[pos] = arr[pos];
            ways += dfs(pos + 1, n, m, arr, current);
        } else {
            for v in 1..=m {
                current[pos] = v;
                ways += dfs(pos + 1, n, m, arr, current);
            }
        }

        ways % MOD
    }

    let mut current = vec![0; n];
    dfs(0, n, m, arr, &mut current)
}

pub fn count_dp(n: usize, m: usize, arr: &[usize]) -> i64 {
    let mut prev = vec![0i64; m + 2];
    let mut curr = vec![0i64; m + 2];

    if arr[0] == 0 {
        for v in 1..=m {
            prev[v] = 1;
        }
    } else {
        prev[arr[0]] = 1;
    }

    for i in 1..n {
        curr.fill(0);

        for v in 1..=m {
            if arr[i] != 0 && arr[i] != v {
                continue;
            }

            curr[v] = (prev[v - 1] + prev[v] + prev[v + 1]) % MOD;
        }

        std::mem::swap(&mut prev, &mut curr);
    }

    let mut ans = 0;
    for v in 1..=m {
        ans = (ans + prev[v]) % MOD;
    }

    ans
}