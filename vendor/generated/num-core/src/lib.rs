//! Shared number traits for the ricemath crates (working name; the package name can still change).
//!
//! This crate gives one set of number abilities for `f32`, `f64` and a small
//! [dual number](https://en.wikipedia.org/wiki/Dual_number). A dual number works out a value and
//! its exact slopes (first derivatives) in one pass. Write a function once with the bound
//! [`Scalar`] or [`Real`], and it works for plain floats and for slopes.
//!
//! # How it fits
//!
//! [`Scalar`] is the base. [`BaseFloat`] and [`Real`] build on it, and [`Float`] is both of them.
//! Make a [`Dual`] with [`Dual::variable`], run your formula, then read [`Dual::value`] and
//! [`Dual::parts`].
//!
//! Release 0.1 is planned to have four sealed traits and one dual number:
//!
//! - `Scalar`: arithmetic and the mathematical functions of every supported number type.
//! - `BaseFloat`: ordering and float facts of a base type (today `f32` and `f64`).
//! - `Real`: the bound of a converted function: `f32`, `f64` and the dual numbers over them.
//! - `Float`: the bound of an `f32`/`f64`-only function. This set never grows.
//! - `Dual<T, N>`: a `Copy` dual number with `N` first derivatives and no allocation.
//!
//! Dual arithmetic and all Scalar functions of a dual number are available.
//!
//! The crate is always `no_std`, has no features and allocates nothing. All transcendental math
//! goes through `libm`, so results are the same bits on every platform with the same `libm`
//! version.

#![no_std]
#![forbid(unsafe_code)]

mod dual;
mod rules;
pub use dual::Dual;
pub mod bulk;
pub mod float;
mod fraction;
pub use fraction::Fraction;
pub mod measured;
pub mod scalar;
pub use float::Float;
pub use scalar::{BaseFloat, Real, Scalar};
