use criterion::{Criterion, black_box, criterion_group, criterion_main};
use tpt_zero_json::{Token, Tokenizer};

const DOC: &str = r#"{"users":[{"id":1,"name":"alice","roles":["admin","user"]},{"id":2,"name":"bob","roles":["user"]}],"count":2,"ok":true,"pi":3.14159}"#;

fn bench_tokenize(c: &mut Criterion) {
    c.bench_function("tokenize", |b| {
        b.iter(|| {
            let mut t = Tokenizer::new(black_box(DOC.as_bytes()));
            let mut n = 0u32;
            loop {
                match t.next_token() {
                    Ok(Token::Eof) => break,
                    Ok(_) => n += 1,
                    Err(_) => break,
                }
            }
            n
        })
    });
}

criterion_group!(benches, bench_tokenize);
criterion_main!(benches);
