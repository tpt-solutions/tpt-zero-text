use criterion::{Criterion, black_box, criterion_group, criterion_main};
use tpt_zero_channel::{Channel, channel};

fn bench_send_recv(c: &mut Criterion) {
    c.bench_function("send_recv", |b| {
        let ch: Channel<i32, 64> = Channel::new();
        let (tx, rx) = channel(&ch);
        b.iter(|| {
            for i in 0..1000 {
                let _ = tx.send(black_box(i));
            }
            let mut s = 0i32;
            while let Ok(v) = rx.recv() {
                s += v;
            }
            s
        })
    });
}

criterion_group!(benches, bench_send_recv);
criterion_main!(benches);
