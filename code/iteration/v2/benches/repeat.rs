use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use iteration_v2::repeat;

fn bench_repeat(c: &mut Criterion) {
    c.bench_function("repeat", |b| b.iter(|| repeat(black_box('a'))));
}

criterion_group!(benches, bench_repeat);
criterion_main!(benches);
