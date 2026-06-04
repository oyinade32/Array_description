use criterion::{criterion_group, criterion_main, Criterion};
use array_description::{count_bruteforce, count_dp};

fn bench_all(c: &mut Criterion) {
    let n = 10;
    let m = 3;
    let arr = vec![0; n];

    c.bench_function("bruteforce", |b| {
        b.iter(|| {
            count_bruteforce(n, m, &arr)
        })
    });

    let n2 = 300;
    let m2 = 20;
    let arr2 = vec![0; n2];

    c.bench_function("dp", |b| {
        b.iter(|| {
            count_dp(n2, m2, &arr2)
        })
    });
}

criterion_group!(benches, bench_all);
criterion_main!(benches);