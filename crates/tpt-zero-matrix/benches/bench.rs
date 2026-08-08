use criterion::{Criterion, black_box, criterion_group, criterion_main};
use tpt_zero_matrix::Mat4;

fn bench_mul(c: &mut Criterion) {
    let a = Mat4::from_row_major([
        [1.0, 2.0, 3.0, 4.0],
        [5.0, 6.0, 7.0, 8.0],
        [9.0, 10.0, 11.0, 12.0],
        [13.0, 14.0, 15.0, 16.0],
    ]);
    let o = Mat4::from_row_major([
        [16.0, 15.0, 14.0, 13.0],
        [12.0, 11.0, 10.0, 9.0],
        [8.0, 7.0, 6.0, 5.0],
        [4.0, 3.0, 2.0, 1.0],
    ]);
    c.bench_function("mat4_mul", |b| b.iter(|| a.mul(black_box(&o))));
}

fn bench_invert(c: &mut Criterion) {
    let a = Mat4::from_row_major([
        [1.0, 2.0, 3.0, 4.0],
        [5.0, 6.0, 7.0, 8.0],
        [9.0, 10.0, 11.0, 12.0],
        [13.0, 14.0, 16.0, 15.0],
    ]);
    c.bench_function("mat4_invert", |b| b.iter(|| a.invert()));
}

criterion_group!(benches, bench_mul, bench_invert);
criterion_main!(benches);
