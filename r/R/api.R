# The C boundary owns its buffers. Matrices have one row per sample.
.call <- function(op, ...) .Call(C_rm_call, op, lapply(list(...), as.double))
.count <- function(x, name = "n") {
  if (!is.numeric(x) || length(x) != 1L || !is.finite(x) ||
      x < 0 || x != floor(x) || x > .Machine$integer.max / 16)
    stop(name, ": must be a nonnegative integer within the R buffer limit")
  as.double(x)
}
.parts <- function(x, width, name = "x") {
  if (is.matrix(x)) {
    if (!is.numeric(x) || ncol(x) != width) stop(name, ": wrong number of columns")
    return(as.double(t(x)))
  }
  if (!is.numeric(x) && !is.complex(x)) stop(name, ": must be a numeric array")
  if (length(x) == 0L) return(numeric())
  if (width == 2L) {
    if (is.complex(x) && any(Im(x) != 0)) stop(name, ": must be real")
    return(as.double(rbind(Re(x), 0)))
  }
  as.double(rbind(Re(x), 0, Im(x), 0))
}
.scalar <- function(x) {
  if (!is.numeric(x) || !(length(x) %in% c(1L, 2L))) stop("value: needs one number or a hi, lo pair")
  if (is.complex(x)) stop("value: must be real")
  c(as.double(x), 0)[1:2]
}
.std <- function(x, real = FALSE) {
  if (is.matrix(x)) return(.parts(x, 2L, "std_dev"))
  if (!is.numeric(x) || is.complex(x)) stop("std_dev: must be real")
  as.double(rbind(x, if (real) 0 else x))
}
.rows <- function(x, width) matrix(x, ncol = width, byrow = TRUE)
#' Form a real hi + lo pair. C input errors raise an R error.
#' @examples new(1, 0)
new <- function(hi, lo) .call("new", hi, lo)
#' Convert one real number to a pair. Invalid shapes raise an R error.
#' @examples from_float(1)
from_float <- function(value) .call("from", value)
#' Read the high part in the input unit. Invalid shapes raise an R error.
#' @examples hi(c(1, 0))
hi <- function(value) .call("hi", .scalar(value))
#' Read the low part in the input unit. Invalid shapes raise an R error.
#' @examples lo(c(1, 0))
lo <- function(value) .call("lo", .scalar(value))
#' Test whether both parts are finite. Invalid shapes raise an R error.
#' @examples is_finite(1)
is_finite <- function(value) as.logical(.call("is_finite", .scalar(value)))
#' Add pairs in the same unit. Invalid shapes raise an R error.
#' @examples add(1, 2)
add <- function(a, b) .call("add", .scalar(a), .scalar(b))
#' Subtract pairs in the same unit. Invalid shapes raise an R error.
#' @examples sub(1, 2)
sub <- function(a, b) .call("sub", .scalar(a), .scalar(b))
#' Multiply pairs in product units. Invalid shapes raise an R error.
#' @examples mul(2, 3)
mul <- function(a, b) .call("mul", .scalar(a), .scalar(b))
#' Divide pairs in quotient units. Invalid shapes raise an R error.
#' @examples div(3, 2)
div <- function(a, b) .call("div", .scalar(a), .scalar(b))
#' Negate a pair in its input unit. Invalid shapes raise an R error.
#' @examples neg(2)
neg <- function(value) .call("neg", .scalar(value))
#' Take the square root of a pair. Negative values raise an R error.
#' @examples sqrt_dd(4)
sqrt_dd <- function(value) .call("sqrt", .scalar(value))
#' Return cosine and sine of 2 pi k / n. Zero n raises an R error.
#' @examples unit(0, 1)
unit <- function(k, n) .call("unit", .count(k, "k"), .count(n))
#' Return C workspace length in complex elements. Invalid counts raise errors.
#' @examples fft_scratch_len(2)
fft_scratch_len <- function(n) .call("fft_scratch_len", .count(n))
#' Return convolution workspace length. Invalid counts raise errors.
#' @examples convolve_scratch_len(2, 2)
convolve_scratch_len <- function(n, m) .call("convolve_scratch_len", .count(n), .count(m, "m"))
#' Return chirp workspace length. Invalid counts raise errors.
#' @examples czt_scratch_len(2, 2)
czt_scratch_len <- function(n, count) .call("czt_scratch_len", .count(n), .count(count, "count"))
#' Return deconvolution workspace length. Invalid counts raise errors.
#' @examples deconvolve_scratch_len(2)
deconvolve_scratch_len <- function(n) .call("deconvolve_scratch_len", .count(n))
.transform <- function(op, x, count, extras, std_dev, real = FALSE) {
  x <- .parts(x, if (real) 2L else 4L)
  if (length(x) == 0L) stop("x: must not be empty")
  result <- .call(op, x, count, extras,
                  if (is.null(std_dev)) numeric() else .std(std_dev, real),
                  as.double(!is.null(std_dev)))
  if (is.null(std_dev)) return(.rows(result[[1]], if (op == "irfft") 2L else 4L))
  list(value = .rows(result[[1]], 4L), variance = .rows(result[[2]], 3L))
}
#' Fourier transform in sample units. Direction 1 divides by n.
#' Invalid samples, direction or standard deviations raise an R error.
#' @examples fft(c(1, 0))
fft <- function(x, direction = -1, std_dev = NULL) {
  if (length(direction) != 1L || is.na(direction) || !(direction %in% c(-1, 1))) stop("direction: must be -1 or 1")
  .transform("fft", x, if (is.matrix(x)) nrow(x) else length(x), direction, std_dev)
}
#' Transform real samples to floor(n/2)+1 bins in sample units.
#' Invalid samples or standard deviations raise an R error.
#' @examples rfft(c(1, 0))
rfft <- function(x, std_dev = NULL) .transform("rfft", x, floor((if (is.matrix(x)) nrow(x) else length(x))/2)+1, numeric(), std_dev, TRUE)
#' Invert a half spectrum to n real samples, with factor 1/n.
#' Invalid spectra or lengths raise an R error.
#' @examples irfft(rfft(c(1, 0)), 2)
irfft <- function(x, n) .transform("irfft", x, .count(n), numeric(), NULL)
#' Compute bins at start + k step turns per sample in sample units.
#' Invalid samples, frequencies or standard deviations raise an R error.
#' @examples czt(1, 0, 0.25, 2)
czt <- function(x, start, step, count, std_dev = NULL) .transform("czt", x, .count(count, "count"), c(start, step), std_dev)
.product <- function(op, a, b, std_dev) {
  uncertain <- !is.null(std_dev)
  if (op == "convolve" && uncertain && (!is.list(std_dev) || length(std_dev) != 2L)) stop("std_dev: needs a list of uncertainties for a and b")
  sa <- if (!uncertain) numeric() else if (op == "convolve") std_dev[[1]] else std_dev
  sb <- if (uncertain && op == "convolve") std_dev[[2]] else numeric()
  if (!is.numeric(sa) || is.complex(sa) || !is.numeric(sb) || is.complex(sb)) stop("std_dev: must be real")
  result <- .call(op, .parts(a, 2L, "a"), .parts(b, 2L, "b"), sa, sb, as.double(uncertain))
  value <- .rows(result[[1]], 2L)
  if (op == "convolve") {
    if (!uncertain) return(value)
    return(list(value = value, std_dev = sqrt(result[[2]])))
  }
  out <- list(value = value, factor = result[[3]])
  if (uncertain) out$std_dev <- sqrt(result[[2]])
  out
}
#' Linear convolution in product units. std_dev is a list for a and b.
#' Invalid samples or uncertainties raise an R error.
#' @examples convolve(c(1, 2), c(3, 4))
convolve <- function(a, b, std_dev = NULL) .product("convolve", a, b, std_dev)
#' Circular deconvolution in y/h units, with the spectral ratio of h.
#' The kernel is exact. Invalid or singular inputs raise an R error.
#' @examples deconvolve(2, 1)
deconvolve <- function(y, h, std_dev = NULL) .product("deconvolve", y, h, std_dev)
#' Convert complex variance to amplitude and phase standard uncertainties.
#' Phase uses radians. Zero amplitude within uncertainty raises an R error.
#' @examples amplitude_phase_uncertainty(c(3, 0, 4, 0), c(1e-6, 4e-6, 0))
amplitude_phase_uncertainty <- function(value, variance) {
  if (!is.numeric(value) || length(value) != 4L || !is.numeric(variance) || length(variance) != 3L) stop("value and variance: need four and three parts")
  setNames(.call("amplitude_phase_uncertainty", value, variance), c("amplitude", "phase"))
}
