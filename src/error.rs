//! The error type of the crate.

use core::fmt;

/// Why a function gave no result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An argument breaks an input rule.
    InvalidInput {
        /// The name of the argument in the signature.
        name: &'static str,
        /// The rule that the argument breaks.
        reason: &'static str,
    },
    /// A slice has the wrong length.
    Length {
        /// The name of the argument in the signature.
        name: &'static str,
        /// The smallest length that is correct.
        expected: usize,
        /// The length of the slice.
        found: usize,
    },
    /// The result, or an exact intermediate value, does not fit in its type.
    Overflow {
        /// The name of the function.
        function: &'static str,
    },
    /// The writer that the caller gave reported an error.
    Write,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "{name}: {reason}"),
            Self::Length {
                name,
                expected,
                found,
            } => write!(f, "{name}: length {found}, expected {expected}"),
            Self::Overflow { function } => write!(f, "{function}: the value does not fit"),
            Self::Write => f.write_str("the writer reported an error"),
        }
    }
}

impl core::error::Error for Error {}
