step "fresh binding points: exact regeneration of the Rust reference"
cargo run --offline --locked $J -q -p ricemath-xprec-fft-wasm --example fresh_binding_points > target/fresh-binding-points.jsonl
cmp tests/sverif/generated/binding_points.jsonl target/fresh-binding-points.jsonl
