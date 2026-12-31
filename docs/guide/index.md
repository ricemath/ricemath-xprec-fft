# Guides

One page for each common task. Each page has a Rust example and the same call in Python. The gate runs the examples.

- [Find the frequencies in real data](find-the-frequencies-in-real-data.md): `rfft` on real samples.
- [Convolve two lists](convolve-two-lists.md): `convolve`, the product of two polynomials or a filter on a signal.
- [Get the spectrum at chosen frequencies](spectrum-at-chosen-frequencies.md): `czt`, a zoom on a narrow band.
- [Undo a smearing](undo-a-smearing.md): `deconvolve`, the inverse of a circular filter.
- [Add numbers with 32 digits](add-numbers-with-32-digits.md): `DoubleDouble` arithmetic.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): the calls that take a standard deviation for each input.

## Which function do I need?

| Question or other name | Page |
|---|---|
| How do I get the frequencies of measured data? FFT, DFT, power spectrum, real input | [Find the frequencies in real data](find-the-frequencies-in-real-data.md) |
| How do I multiply two polynomials? Smooth a signal with a filter? Moving average, FIR filter | [Convolve two lists](convolve-two-lists.md) |
| How do I look at a narrow frequency band? Zoom FFT, chirp z-transform, Bluestein | [Get the spectrum at chosen frequencies](spectrum-at-chosen-frequencies.md) |
| How do I remove a blur or a filter from data? Inverse filter, unfolding | [Undo a smearing](undo-a-smearing.md) |
| My `f64` result lost all digits. How do I keep more? Double-double, quad precision | [Add numbers with 32 digits](add-numbers-with-32-digits.md) |
| How sure is the output? Error bars, variance, standard deviation | [Numbers with an uncertainty](numbers-with-an-uncertainty.md) |
