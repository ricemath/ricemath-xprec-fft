//! C parity through the existing unfold tests.
include!("bridge/harness.rs");

#[cfg(test)]
#[path = "../../tests/unfold.rs"]
mod unfold;
