//! Fixture and uncertainty parity at the C boundary.
#[cfg(test)]
mod bridge;
#[cfg(test)]
#[path = "cases/fourier.rs"]
mod fourier;
#[cfg(test)]
#[path = "cases/products.rs"]
mod products;
#[cfg(test)]
#[path = "cases/unfold.rs"]
mod unfold;
