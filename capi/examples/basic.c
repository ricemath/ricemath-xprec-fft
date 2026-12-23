#include "ricemath_xprec_fft.h"
#include <stdio.h>

int main(void)
{
    const rm_xprecfft_complex x[] = {{{1.0, 0.0}, {0.0, 0.0}}};
    rm_xprecfft_complex out[1] = {0};
    rm_xprecfft_complex scratch[32] = {0};
    rm_xprecfft_detail error = {0};
    if (rm_xprecfft_fft(x, 1, -1, out, 1, scratch, 32, &error) != 0) {
        return 1;
    }
    (void)printf("fft: %.0f %.0f\n", out[0].re.hi, out[0].im.hi);
    return 0;
}
