//! Example: load a small JSON config and normalize its `name` into a slug.
//!
//! Demonstrates composing [`tpt-zero-json`](https://docs.rs/tpt-zero-json) (alloc)
//! with [`tpt-zero-slug`](https://docs.rs/tpt-zero-slug) (alloc) to build a tiny
//! configuration pipeline. Both crates are `#![no_std]`
//! at their core; this binary is `std` only so it can read/print, but the same
//! calls work in a `no_std` context using the buffer-writer APIs directly.

use tpt_zero_json::{Value, from_slice};
use tpt_zero_slug::slugify;

fn main() {
    let cfg = br#"{"name":"Hello, World!","retries":3}"#;
    let value: Value = from_slice(cfg).expect("config is valid JSON");

    let name = value
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("unnamed");
    let slug = slugify(tpt_zero_utf8::from_bytes(name.as_bytes()).expect("name is valid UTF-8"));

    println!("service slug: {slug}");
    println!(
        "retries: {:?}",
        value.get("retries").and_then(Value::as_f64)
    );
}
