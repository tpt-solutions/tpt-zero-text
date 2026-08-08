use criterion::{Criterion, black_box, criterion_group, criterion_main};
use tpt_zero_vec::Vec3;

fn bench_add(c: &mut Criterion) {
    let a = Vec3::new(1.0, 2.0, 3.0);
    let o = Vec3::new(4.0, 5.0, 6.0);
    c.bench_function("vec3_add", |b| {
        b.iter(|| {
            let mut s = a;
            for _ in 0..1000 {
                s += black_box(o);
            }
            s
        })
    });
}

fn bench_normalize(c: &mut Criterion) {
    let a = Vec3::new(1.0, 2.0, 3.0);
    c.bench_function("vec3_normalize", |b| b.iter(|| a.normalize()));
}

criterion_group!(benches, bench_add, bench_normalize);
criterion_main!(benches);
