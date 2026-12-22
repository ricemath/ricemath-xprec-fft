/* Exercise every export from a C99 translation unit. */
#include "ricemath_xprec_fft.h"
#include <assert.h>
#include <math.h>
#include <stdio.h>

static void scalars(void)
{
    rm_xprecfft_double a = {0.0, 0.0};
    rm_xprecfft_double b = {0.0, 0.0};
    double part = 0.0;
    int32_t finite = 0;
    assert(rm_xprecfft_new(1.0, 0.0, &a, NULL) == 0);
    assert(rm_xprecfft_from(1.0, &b, NULL) == 0);
    assert(rm_xprecfft_hi(a, &part, NULL) == 0 && part == 1.0);
    assert(rm_xprecfft_lo(a, &part, NULL) == 0 && part == 0.0);
    assert(rm_xprecfft_is_finite(a, &finite, NULL) == 0 && finite == 1);
}

static void arithmetic(void)
{
    rm_xprecfft_double a = {1.0, 0.0};
    rm_xprecfft_double b = {1.0, 0.0};
    assert(rm_xprecfft_add(a, b, &b, NULL) == 0 && b.hi == 2.0);
    assert(rm_xprecfft_sub(b, a, &b, NULL) == 0 && b.hi == 1.0);
    assert(rm_xprecfft_mul(a, b, &b, NULL) == 0 && b.hi == 1.0);
    assert(rm_xprecfft_div(a, b, &b, NULL) == 0 && b.hi == 1.0);
    assert(rm_xprecfft_neg(a, &b, NULL) == 0 && b.hi == -1.0);
    assert(rm_xprecfft_sqrt(a, &b, NULL) == 0 && b.hi == 1.0);
}

static void roots_and_lengths(void)
{
    rm_xprecfft_complex z = {{0.0, 0.0}, {0.0, 0.0}};
    size_t length = 0;
    assert(rm_xprecfft_unit(0, 1, &z, NULL) == 0 && z.re.hi == 1.0);
    assert(rm_xprecfft_fft_scratch_len(1, &length, NULL) == 0 && length >= 2);
    assert(rm_xprecfft_convolve_scratch_len(1, 1, &length, NULL) == 0);
    assert(rm_xprecfft_czt_scratch_len(1, 1, &length, NULL) == 0);
    assert(rm_xprecfft_deconvolve_scratch_len(1, &length, NULL) == 0);
}

static void transforms(void)
{
    const rm_xprecfft_double x[] = {{1.0, 0.0}};
    const rm_xprecfft_complex z[] = {{{1.0, 0.0}, {0.0, 0.0}}};
    rm_xprecfft_double out[] = {{0.0, 0.0}};
    rm_xprecfft_complex spectrum[] = {{{0.0, 0.0}, {0.0, 0.0}}};
    rm_xprecfft_complex scratch[256] = {0};
    double factor = 0.0;
    assert(rm_xprecfft_fft(z, 1, -1, spectrum, 1, scratch, 256, NULL) == 0);
    assert(spectrum[0].re.hi == 1.0);
    assert(rm_xprecfft_rfft(x, 1, spectrum, 1, scratch, 256, NULL) == 0);
    assert(rm_xprecfft_irfft(z, 1, out, 1, scratch, 256, NULL) == 0);
    assert(rm_xprecfft_convolve(x, 1, x, 1, out, 1, scratch, 256, NULL) == 0);
    /* Writable buffers must not overlap any other buffer. */
    assert(rm_xprecfft_convolve(x, 1, out, 1, out, 1, scratch, 256, NULL) == 1);
    {
        const rm_xprecfft_double h[] = {{1.0, 0.0}};
        assert(rm_xprecfft_convolve(x, 1, h, 1, out, 1, scratch, 256, NULL) == 0);
        assert(rm_xprecfft_deconvolve(x, 1, h, 1, out, 1, scratch, 256, &factor, NULL) == 0);
    }
    assert(rm_xprecfft_czt(z, 1, 0.0, 0.25, spectrum, 1, scratch, 256, NULL) == 0);
    assert(out[0].hi == 1.0 && factor == 1.0);
}

static void uncertainties(void)
{
    const rm_xprecfft_double x[] = {{1.0, 0.0}};
    const rm_xprecfft_double h[] = {{1.0, 0.0}};
    const rm_xprecfft_complex z[] = {{{1.0, 0.0}, {0.0, 0.0}}};
    const rm_xprecfft_std_dev sd[] = {{0.5, 0.25}};
    const double sa[] = {0.5};
    const double sb[] = {0.25};
    rm_xprecfft_double out[] = {{0.0, 0.0}};
    rm_xprecfft_complex spectrum[] = {{{0.0, 0.0}, {0.0, 0.0}}};
    rm_xprecfft_complex scratch[256] = {0};
    rm_xprecfft_variance variance[] = {{0.0, 0.0, 0.0}};
    double real_variance[] = {0.0};
    double factor = 0.0;
    rm_xprecfft_polar_uncertainty polar = {0.0, 0.0};
    assert(rm_xprecfft_fft_u(z, 1, -1, sd, 1, spectrum, 1, variance, 1, scratch, 256, NULL) == 0);
    assert(variance[0].re == 0.25 && variance[0].im == 0.0625);
    assert(rm_xprecfft_amplitude_phase_uncertainty(spectrum[0], variance[0], &polar, NULL) == 0);
    assert(polar.amplitude == 0.5 && polar.phase == 0.25);
    assert(rm_xprecfft_rfft_u(x, 1, sd, 1, spectrum, 1, variance, 1, scratch, 256, NULL) == 0);
    assert(rm_xprecfft_convolve_u(x, 1, h, 1, sa, 1, sb, 1, out, 1, real_variance, 1, scratch, 256, NULL) == 0);
    assert(rm_xprecfft_czt_u(z, 1, 0.0, 0.25, sd, 1, spectrum, 1, variance, 1, scratch, 256, NULL) == 0);
    assert(rm_xprecfft_deconvolve_u(x, 1, h, 1, sa, 1, out, 1, real_variance, 1, scratch, 256, &factor, NULL) == 0);
    assert(real_variance[0] == 0.25);
}

int main(void)
{
    scalars();
    arithmetic();
    roots_and_lengths();
    transforms();
    uncertainties();
    (void)puts("C smoke passed");
    return 0;
}
