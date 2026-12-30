// Package xprecfft calculates Fourier transforms, convolutions, chirp
// z-transforms and deconvolutions with about 32 decimal digits. A value is a
// pair of float64 numbers (DoubleDouble), so the result keeps digits that
// float64 loses. Each function that takes measured samples has a version with
// the suffix U, which also gives the variance of every output.
//
// Example: the unit root for k = 1 and n = 4 (the cos and sin of pi/2):
//
//	p, err := xprecfft.Unit(1, 4)
//	if err != nil {
//		return err
//	}
//	fmt.Println(p.Re.Hi(), p.Im.Hi()) // 6.123233995736766e-17 1
//
// The module path is ricemath.com/xprec-fft and the package name is xprecfft.
// It uses the Go standard library only. The caller gives the out and scratch
// slices, so the functions do not allocate.
//
// The functions are listed in the Go guide at
// https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/go.md and in
// the function guide at
// https://github.com/ricemath/ricemath-xprec-fft/blob/main/docs/pages/functions.md.
package xprecfft
