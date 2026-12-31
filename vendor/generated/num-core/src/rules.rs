//! Shared derivative rules, independent of the value operation.
use crate::BaseFloat;

pub(crate) fn scale<T: BaseFloat>(part: T, factor: T) -> T {
    if part == T::ZERO { part } else { part * factor }
}

pub(crate) fn combine<T: BaseFloat>(a: T, b: T, left: T, right: T) -> T {
    if a == T::ZERO {
        scale(b, right)
    } else if b == T::ZERO {
        scale(a, left)
    } else {
        scale(a, left) + scale(b, right)
    }
}
