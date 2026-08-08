use criterion::{Criterion, black_box, criterion_group, criterion_main};
use tpt_zero_fast_math::{cos, fast_inv_sqrt, fast_sqrt, sin};

fn bench_sqrt(c: &mut Criterion) {
    c.bench_function("fast_sqrt", |b| {
        b.iter(|| {
            let mut s = 0.0f32;
            for i in 1..1000 {
                s += fast_sqrt(black_box(i as f32));
            }
            s
        })
    });
}

fn bench_inv_sqrt(c: &mut Criterion) {
    c.bench_function("fast_inv_sqrt", |b| {
        b.iter(|| {
            let mut s = 0.0f32;
            for i in 1..1000 {
                s += fast_inv_sqrt(black_box(i as f32));
            }
            s
        })
    });
}

fn bench_sin(c: &mut Criterion) {
    c.bench_function("sin", |b| {
        b.iter(|| {
            let mut s = 0.0f32;
            for i in 0..1000 {
                s += sin(black_box(i as f32 * 0.01));
            }
            s
        })
    });
}

fn bench_cos(c: &mut Criterion) {
    c.bench_function("cos", |b| {
        b.iter(|| {
            let mut s = 0.0f32;
            for i in 0..1000 {
                s += cos(black_box(i as f32 * 0.01));
            }
            s
        })
    });
}

criterion_group!(benches, bench_sqrt, bench_inv_sqrt, bench_sin, bench_cos);
criterion_main!(benches);
