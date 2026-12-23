# Fixture inputs and Rust reference bits come from the repository, without edits.
root <- Sys.getenv("RM_XPRECFFT_ROOT")
reference_path <- Sys.getenv("RM_XPRECFFT_REFERENCE")
nums <- function(x) as.double(strsplit(x, ",", fixed = TRUE)[[1]])
flat <- function(x) if (is.matrix(x)) as.double(t(x)) else as.double(x)
pairs <- function(x, width) matrix(nums(x), ncol = width, byrow = TRUE)
bits <- function(x) writeBin(as.double(x), raw(), size = 8, endian = "big")
hexraw <- function(x) {
  hex <- paste0(strsplit(x, ",", fixed = TRUE)[[1]], collapse = "")
  starts <- seq.int(1, nchar(hex), by = 2)
  as.raw(strtoi(substring(hex, starts, starts + 1), 16L))
}
reference <- function() {
  lines <- strsplit(readLines(reference_path), "\t", fixed = TRUE)
  setNames(lapply(lines, function(x) hexraw(x[3])),
           vapply(lines, function(x) paste(x[1], x[2], sep = ":"), ""))
}

test_that("Given generated fixtures, When every scalar runs, Then precision agrees", {
  skip_if(root == "", "fixture checkout is required")
  rows <- read.delim(file.path(root, "tests/fixtures/values.tsv"), skip = 1,
                     colClasses = "character", check.names = FALSE)
  checked <- 0
  for (i in seq_len(nrow(rows))) {
    row <- rows[i, ]
    name <- row[["function"]]
    if (!(name %in% c("add", "sub", "mul", "div", "sqrt", "unit"))) next
    if (name == "unit") {
      a <- as.double(strsplit(row$args, ";", fixed = TRUE)[[1]])
      value <- unit(a[1], a[2])
    } else {
      a <- nums(row$args)
      value <- if (name == "sqrt") sqrt_dd(a) else get(name)(a[1:2], a[3:4])
    }
    want <- nums(row$value)
    for (j in seq.int(1, length(want), by = 2)) {
      delta <- sub(value[j:(j+1)], want[j:(j+1)])
      expect_lte(abs(sum(delta)), as.double(row$scale) * 2^-100,
                 info = paste(name, i))
    }
    checked <- checked + 1
  }
  expect_gte(checked, 470)
})

test_that("Given transform fixtures, When wrappers run, Then all Rust bits agree", {
  skip_if(root == "" || reference_path == "", "fixture checkout and reference are required")
  ref <- reference()
  rows <- read.delim(file.path(root, "tests/fixtures/values.tsv"), skip = 1,
                     colClasses = "character", check.names = FALSE)
  indices <- list(dft = 0L, rfft = 0L, convolve = 0L, czt = 0L, deconvolve = 0L)
  checked <- 0
  for (i in seq_len(nrow(rows))) {
    name <- rows[["function"]][i]
    if (!(name %in% names(indices))) next
    a <- strsplit(rows$args[i], ";", fixed = TRUE)[[1]]
    result <- switch(name,
      dft = flat(fft(pairs(a[2], 4), as.double(a[1]))),
      rfft = flat(rfft(pairs(a[1], 2))),
      convolve = flat(convolve(pairs(a[1], 2), pairs(a[2], 2))),
      czt = flat(czt(pairs(a[4], 4), as.double(a[1]), as.double(a[2]), as.double(a[3]))),
      deconvolve = {
        x <- deconvolve(pairs(a[1], 2), pairs(a[2], 2))
        c(flat(x$value), x$factor)
      })
    key <- paste(name, indices[[name]], sep = ":")
    expect_identical(bits(result), ref[[key]], info = key)
    indices[[name]] <- indices[[name]] + 1L
    checked <- checked + 1L
  }
  expect_gte(checked, 40)
})

sample_value <- function(i, k) ((i * 37 + k * 11 + 5) %% 17)/8 - 1
sd_value <- function(i) ((i * 5 + 3) %% 7)/16

test_that("Given uncertainty cases, When optional std_dev is used, Then C values agree", {
  skip_if(reference_path == "", "Rust reference is required")
  ref <- reference()
  for (n in c(6, 5, 4)) {
    i <- 0:(n-1)
    x <- complex(real = sample_value(i, 0), imaginary = sample_value(i, 1))
    s <- if (n == 4) matrix(c(0.125, 0.25), ncol = 2) else cbind(sd_value(i), sd_value(i+3))
    for (d in 0:1) {
      result <- fft(x, c(-1, 1)[d+1], std_dev = s)
      expect_identical(bits(c(flat(result$value), flat(result$variance))), ref[[paste0("fft_u:", n*10+d)]])
      expect_identical(result$value, fft(x, c(-1, 1)[d+1]))
    }
    real <- sample_value(i, 2)
    result <- rfft(real, std_dev = if (n == 4) 0.125 else sd_value(i))
    expect_identical(bits(c(flat(result$value), flat(result$variance))), ref[[paste0("rfft_u:", n)]])
    result <- czt(x, 0.125, 0.0625, 7, std_dev = s)
    expect_identical(bits(c(flat(result$value), flat(result$variance))), ref[[paste0("czt_u:", n)]])
    expect_identical(result$value, czt(x, 0.125, 0.0625, 7))
    expect_true(all(fft(x, std_dev = 0)$variance == 0))
  }
  a <- sample_value(0:4, 3); b <- sample_value(0:2, 4)
  result <- convolve(a, b, std_dev = list(sd_value(0:4), 0.0625))
  want <- readBin(ref[["convolve_u:0"]], "double", n = 21, size = 8, endian = "big")
  expect_identical(bits(flat(result$value)), bits(want[1:14]))
  expect_identical(result$std_dev, sqrt(want[15:21]))
  expect_identical(result$value, convolve(a, b))
  y <- sample_value(0:5, 5); h <- c(4, 1, 0, 0, 0, 1)
  result <- deconvolve(y, h, std_dev = sd_value(0:5))
  want <- readBin(ref[["deconvolve_u:0"]], "double", n = 19, size = 8, endian = "big")
  expect_identical(bits(flat(result$value)), bits(want[1:12]))
  expect_identical(result$std_dev, sqrt(want[13:18]))
  expect_identical(result$factor, want[19])
  expect_identical(result$value, deconvolve(y, h)$value)
  expect_true(all(convolve(a, b, std_dev = list(0, 0))$std_dev == 0))
  expect_true(all(deconvolve(y, h, std_dev = 0)$std_dev == 0))
})
