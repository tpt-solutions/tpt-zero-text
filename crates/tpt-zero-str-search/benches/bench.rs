use criterion::{Criterion, black_box, criterion_group, criterion_main};
use tpt_zero_str_search::{Finder, find, find_byte};

fn haystack() -> Vec<u8> {
    (0u8..=255).cycle().take(64 * 1024).collect()
}

fn bench_find_byte(c: &mut Criterion) {
    let h = haystack();
    c.bench_function("find_byte", |b| b.iter(|| find_byte(black_box(200), &h)));
}

fn bench_find(c: &mut Criterion) {
    let h = haystack();
    c.bench_function("find", |b| b.iter(|| find(black_box(b"needle"), &h)));
}

fn bench_finder(c: &mut Criterion) {
    let h = haystack();
    let f = Finder::new(b"needle");
    c.bench_function("finder", |b| b.iter(|| f.find_in(black_box(&h))));
}

criterion_group!(benches, bench_find_byte, bench_find, bench_finder);
criterion_main!(benches);
