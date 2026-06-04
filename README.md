# Array Description - Dynamic Programming Project

## Overview

This project solves a constrained array counting problem.

Given an array of size `n` with values between `1` and `m`, some values may be unknown (represented as `0`). The task is to count the number of valid arrays such that:

- Each value is between `1` and `m`
- The absolute difference between adjacent elements is at most 1
- Fixed values must remain unchanged
- The result is computed modulo `1e9 + 7`

---

## Problem Type

This is a Dynamic Programming (DP) problem with:
- Overlapping subproblems
- Optimal substructure
- State dependency on previous computations

---

## Key Idea

We define the DP state:

dp[i][v] = number of valid ways to fill the array from index 1 to i such that the value at position i is v.

Each state depends only on the previous index:

dp[i][v] = dp[i-1][v] + dp[i-1][v-1] + dp[i-1][v+1]

This works because adjacent values can differ by at most 1.

---

## Algorithms Implemented

### 1. Brute Force (Backtracking)

This approach tries all possible combinations of values.

- Generates every possible array configuration
- Checks validity after full construction
- Serves as a correctness baseline

Time Complexity:
O(m^n)

Limitations:
- Extremely slow for large inputs
- Only suitable for small test cases

---

### 2. Dynamic Programming (Optimized Solution)

This approach builds solutions incrementally.

- Uses previously computed results
- Avoids recomputation
- Efficient and scalable

Time Complexity:
O(n × m)

Space Optimization:
Instead of storing full DP table, only two arrays are used:
- previous state
- current state

This reduces space complexity to:
O(m)

---

## Why Dynamic Programming Works

DP is applicable because:
- The problem has overlapping subproblems
- Each state depends only on the previous state
- The structure allows incremental construction

This eliminates redundant computations.

---

## Implementation Details

Project structure:

src/
- lib.rs → Core logic (brute force + DP)
- main.rs → Input/output handling

tests/
- integration_test.rs → correctness validation

benches/
- benchmark.rs → performance comparison

---

## Benchmarking

Two algorithms are compared:

| Algorithm     | Complexity | Performance |
|--------------|------------|-------------|
| Brute Force  | O(m^n)     | Very slow (baseline) |
| DP Solution  | O(n × m)   | Fast and scalable |

Benchmarking demonstrates the impact of algorithmic optimization.

---

## Example

Input:
3 5
2 0 2

Output:
3

Explanation:
Valid arrays are:
- [2, 1, 2]
- [2, 2, 2]
- [2, 3, 2]

---

## Conclusion

This project demonstrates:

- A correct brute force solution for validation
- A dynamic programming optimization for efficiency
- Benchmark comparison between both approaches
- Proper modular Rust project structure

It highlights how algorithmic optimization significantly reduces computation time while maintaining correctness.