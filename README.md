# score-keel

A small Rust scorer for bench replies. It checks token overlap against a gold line and a list of phrases that must appear.

```
cargo test
cargo run
```

The shift-key case fails on purpose. The report prints that row as FAIL and still exits 0.

## Framework modules

An Axum server lives in `http/`. `cargo run --manifest-path http/Cargo.toml` serves one route per resource. The original scorer crate is unchanged. Saves still go through the refusal policy.
