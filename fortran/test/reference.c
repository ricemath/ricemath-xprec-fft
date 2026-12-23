/* The C compiler checks the structs used by the Fortran polar call. */
#include "ricemath_xprec_fft.h"
int32_t reference_polar(rm_xprecfft_complex value,
                        rm_xprecfft_variance variance,
                        rm_xprecfft_polar_uncertainty *out) {
    return rm_xprecfft_amplitude_phase_uncertainty(value, variance, out, NULL);
}
