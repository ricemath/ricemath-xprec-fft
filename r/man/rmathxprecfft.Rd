\name{rmathxprecfft}
\title{Double double transforms and arithmetic}
\description{Fourier transforms, convolution, chirp transforms and circular deconvolution with about 32 decimal digits.}
\alias{new}
\alias{from_float}
\alias{hi}
\alias{lo}
\alias{is_finite}
\alias{add}
\alias{sub}
\alias{mul}
\alias{div}
\alias{neg}
\alias{sqrt_dd}
\alias{unit}
\alias{fft_scratch_len}
\alias{convolve_scratch_len}
\alias{czt_scratch_len}
\alias{deconvolve_scratch_len}
\alias{fft}
\alias{rfft}
\alias{irfft}
\alias{czt}
\alias{convolve}
\alias{deconvolve}
\alias{amplitude_phase_uncertainty}
\usage{
new(hi, lo)
from_float(value)
hi(value)
lo(value)
is_finite(value)
add(a, b)
sub(a, b)
mul(a, b)
div(a, b)
neg(value)
sqrt_dd(value)
unit(k, n)
fft_scratch_len(n)
convolve_scratch_len(n, m)
czt_scratch_len(n, count)
deconvolve_scratch_len(n)
fft(x, direction = -1, std_dev = NULL)
rfft(x, std_dev = NULL)
irfft(x, n)
czt(x, start, step, count, std_dev = NULL)
convolve(a, b, std_dev = NULL)
deconvolve(y, h, std_dev = NULL)
amplitude_phase_uncertainty(value, variance)
}
\arguments{
\item{hi, lo}{The two real parts of a number.}
\item{value}{A real scalar or hi, lo pair. Polar conversion needs four complex parts.}
\item{a, b, x, y, h}{Numeric sample vectors or matrices. Real matrices have hi, lo columns. Complex matrices have re hi, re lo, im hi, im lo columns. Each row is one sample.}
\item{direction}{Minus one for forward, one for inverse.}
\item{n, m, k, count}{Nonnegative integer counts. Counts must fit the R buffer limit.}
\item{start, step}{Frequencies in turns per sample.}
\item{std_dev}{NULL, or independent standard uncertainties in sample units. A scalar broadcasts. Complex samples can use a two-column matrix. Convolution needs a list for a and b.}
\item{variance}{Real variance, imaginary variance and covariance, in squared sample units.}
}
\details{
Invalid inputs raise an R error with the C status, argument name and reason. Shape errors are checked in R. Arithmetic can produce nonfinite parts on overflow. The inverse divides by the sample count. Real and complex matrices preserve both double double parts.
\subsection{new}{Form a real hi + lo pair. C input errors raise an R error.}
\subsection{from_float}{Convert one real number to a pair. Invalid shapes raise an R error.}
\subsection{hi}{Read the high part in the input unit. Invalid shapes raise an R error.}
\subsection{lo}{Read the low part in the input unit. Invalid shapes raise an R error.}
\subsection{is_finite}{Test whether both parts are finite. Invalid shapes raise an R error.}
\subsection{add}{Add pairs in the same unit. Invalid shapes raise an R error.}
\subsection{sub}{Subtract pairs in the same unit. Invalid shapes raise an R error.}
\subsection{mul}{Multiply pairs in product units. Invalid shapes raise an R error.}
\subsection{div}{Divide pairs in quotient units. Invalid shapes raise an R error.}
\subsection{neg}{Negate a pair in its input unit. Invalid shapes raise an R error.}
\subsection{sqrt_dd}{Take the square root of a pair. Negative values raise an R error.}
\subsection{unit}{Return cosine and sine of 2 pi k / n. Zero n raises an R error.}
\subsection{fft_scratch_len}{Return C workspace length in complex elements. Invalid counts raise errors.}
\subsection{convolve_scratch_len}{Return convolution workspace length. Invalid counts raise errors.}
\subsection{czt_scratch_len}{Return chirp workspace length. Invalid counts raise errors.}
\subsection{deconvolve_scratch_len}{Return deconvolution workspace length. Invalid counts raise errors.}
\subsection{fft}{Fourier transform in sample units. Direction 1 divides by n. Invalid samples, direction or standard deviations raise an R error.}
\subsection{rfft}{Transform real samples to floor(n/2)+1 bins in sample units. Invalid samples or standard deviations raise an R error.}
\subsection{irfft}{Invert a half spectrum to n real samples, with factor 1/n. Invalid spectra or lengths raise an R error.}
\subsection{czt}{Compute bins at start + k step turns per sample in sample units. Invalid samples, frequencies or standard deviations raise an R error.}
\subsection{convolve}{Linear convolution in product units. std_dev is a list for a and b. Invalid samples or uncertainties raise an R error.}
\subsection{deconvolve}{Circular deconvolution in y/h units, with the spectral ratio of h. The kernel is exact. Invalid or singular inputs raise an R error.}
\subsection{amplitude_phase_uncertainty}{Convert complex variance to amplitude and phase standard uncertainties. Phase uses radians. Zero amplitude within uncertainty raises an R error.}
}
\value{Arithmetic returns a pair. Unit returns four complex parts. Transforms return matrices, with one row per output. With std_dev, complex transforms return a list with value and variance matrices. Convolution returns value and std_dev. Deconvolution returns value, factor and optional std_dev. The factor is the largest over the smallest spectral magnitude of h. Length functions return complex workspace counts. Polar conversion returns amplitude and phase standard uncertainties; phase uses radians. Fourier outputs have sample units. Convolution uses product units. Deconvolution uses y units divided by h units.}
\examples{
new(1, 0)
from_float(1)
hi(c(1, 0))
lo(c(1, 0))
is_finite(1)
add(1, 2)
sub(1, 2)
mul(2, 3)
div(3, 2)
neg(2)
sqrt_dd(4)
unit(0, 1)
fft_scratch_len(2)
convolve_scratch_len(2, 2)
czt_scratch_len(2, 2)
deconvolve_scratch_len(2)
fft(c(1, 0))
rfft(c(1, 0))
irfft(rfft(c(1, 0)), 2)
czt(1, 0, 0.25, 2)
convolve(c(1, 2), c(3, 4))
deconvolve(2, 1)
amplitude_phase_uncertainty(c(3, 0, 4, 0), c(1e-6, 4e-6, 0))
stopifnot(identical(convolve(c(1, 2), c(3, 4)), cbind(c(3, 10, 8), 0)))
}
