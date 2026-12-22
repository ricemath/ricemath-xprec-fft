//! Fixture and uncertainty parity at the C boundary.
#[cfg(test)]
mod bridge;
#[cfg(test)]
#[path = "../../tests/common/mod.rs"]
mod common;
#[cfg(test)]
#[path = "cases/fourier.rs"]
mod fourier;
#[cfg(test)]
#[path = "cases/products.rs"]
mod products;
#[cfg(test)]
#[path = "cases/unfold.rs"]
mod unfold;
