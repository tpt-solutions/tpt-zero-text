use criterion::{Criterion, black_box, criterion_group, criterion_main};
use tpt_zero_quat::Quat;
use tpt_zero_vec::Vec3;

fn bench_hamilton(c: &mut Criterion) {
    let q = Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), 0.5);
    c.bench_function("quat_hamilton", |b| b.iter(|| q.hamilton(black_box(q))));
}

fn bench_slerp(c: &mut Criterion) {
    let a = Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), 0.0);
    let o = Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), 1.0);
    c.bench_function("quat_slerp", |b| {
        b.iter(|| tpt_zero_quat::slerp(black_box(a), black_box(o), 0.5))
    });
}

criterion_group!(benches, bench_hamilton, bench_slerp);
criterion_main!(benches);
