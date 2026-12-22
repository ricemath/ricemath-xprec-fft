//! C parity through the existing products tests.
include!("bridge/harness.rs");

#[cfg(test)]
#[path = "../../tests/products.rs"]
mod products;
