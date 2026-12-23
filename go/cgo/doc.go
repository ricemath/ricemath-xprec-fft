// Package xprecfftcgo calls the Rust code of ricemath-xprec-fft itself, through
// the C library of the directory capi/. It is the optional twin of the pure Go
// package xprecfft: a Go user who needs the exact results of the Rust code
// (the same bits) can import this package.
//
// The package needs cgo (CGO_ENABLED=1 and a C compiler) and the static library
// target/release/libricemath_xprec_fft_capi.a. Build it first:
//
//	cargo build --release -p ricemath-xprec-fft-capi
//
// With CGO_ENABLED=0 the package has no function: only this comment is built.
// The pure Go package xprecfft is the default; use this package only when the
// Rust results are needed.
//
// The package takes and gives the types of package xprecfft, with the same
// names and signatures, for these 16 functions of the Rust crate: Unit,
// FftScratchLen, ConvolveScratchLen, CztScratchLen, DeconvolveScratchLen,
// Fft, Rfft, Irfft, FftU, RfftU, Convolve, ConvolveU, Czt, CztU, Deconvolve
// and DeconvolveU. The lists of the types are passed to C without a copy.
//
// The Rust functions without a Go function here stay in the pure Go package
// only: the methods of DoubleDouble (new, from, hi, lo, is_finite, add, sub,
// mul, div, neg, sqrt) and amplitude_phase_uncertainty.
//
// The scratch length differs from the one of package xprecfft: the C library
// needs two more complex items for each output item. Size the scratch lists
// with the ScratchLen functions of this package.
//
// An error has the type of package xprecfft (InvalidInputError, LengthError,
// OverflowError) with the argument name of the C error record. A LengthError
// has no Expected and no Found, because the record has no numbers. A null
// pointer is an InvalidInputError. An internal error or a caught Rust panic is
// an InternalError.
package xprecfftcgo
