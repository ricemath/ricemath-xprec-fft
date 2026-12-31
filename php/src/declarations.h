enum { RM_XPRECFFT_SUCCESS = 0, RM_XPRECFFT_INVALID_INPUT = 1, RM_XPRECFFT_LENGTH = 2, RM_XPRECFFT_OVERFLOW = 3, RM_XPRECFFT_NULL_POINTER = 4, RM_XPRECFFT_INTERNAL = 5 };
typedef struct {
    double hi;
    double lo;
} rm_xprecfft_double;
typedef struct {
    rm_xprecfft_double re;
    rm_xprecfft_double im;
} rm_xprecfft_complex;
typedef struct {
    double re;
    double im;
    double cov;
} rm_xprecfft_variance;
typedef struct {
    double re;
    double im;
} rm_xprecfft_std_dev;
typedef struct {
    int32_t kind;
    uint8_t name[32];
    uint8_t reason[128];
} rm_xprecfft_detail;
typedef struct {
    double amplitude;
    double phase;
} rm_xprecfft_polar_uncertainty;
typedef struct {
    int64_t num;
    int64_t den;
} rm_ratio;
int32_t rm_xprecfft_new(double hi, double lo, rm_xprecfft_double * out, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_from(double value, rm_xprecfft_double * out, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_hi(rm_xprecfft_double value, double * out, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_lo(rm_xprecfft_double value, double * out, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_is_finite(rm_xprecfft_double value, int32_t * out, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_add(rm_xprecfft_double a, rm_xprecfft_double b, rm_xprecfft_double * out, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_sub(rm_xprecfft_double a, rm_xprecfft_double b, rm_xprecfft_double * out, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_mul(rm_xprecfft_double a, rm_xprecfft_double b, rm_xprecfft_double * out, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_div(rm_xprecfft_double a, rm_xprecfft_double b, rm_xprecfft_double * out, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_neg(rm_xprecfft_double value, rm_xprecfft_double * out, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_sqrt(rm_xprecfft_double value, rm_xprecfft_double * out, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_unit(uint64_t k, uint64_t n, rm_xprecfft_complex * out, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_fft_scratch_len(size_t n, size_t * out, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_convolve_scratch_len(size_t n, size_t m, size_t * out, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_czt_scratch_len(size_t n, size_t count, size_t * out, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_deconvolve_scratch_len(size_t n, size_t * out, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_fft(const rm_xprecfft_complex * x, size_t x_len, int32_t direction, rm_xprecfft_complex * out, size_t out_len, rm_xprecfft_complex * scratch, size_t scratch_len, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_rfft(const rm_xprecfft_double * x, size_t x_len, rm_xprecfft_complex * out, size_t out_len, rm_xprecfft_complex * scratch, size_t scratch_len, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_irfft(const rm_xprecfft_complex * x, size_t x_len, rm_xprecfft_double * out, size_t out_len, rm_xprecfft_complex * scratch, size_t scratch_len, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_fft_u(const rm_xprecfft_complex * x, size_t x_len, int32_t direction, const rm_xprecfft_std_dev * std_dev, size_t std_dev_len, rm_xprecfft_complex * out, size_t out_len, rm_xprecfft_variance * variance, size_t variance_len, rm_xprecfft_complex * scratch, size_t scratch_len, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_rfft_u(const rm_xprecfft_double * x, size_t x_len, const rm_xprecfft_std_dev * std_dev, size_t std_dev_len, rm_xprecfft_complex * out, size_t out_len, rm_xprecfft_variance * variance, size_t variance_len, rm_xprecfft_complex * scratch, size_t scratch_len, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_convolve(const rm_xprecfft_double * a, size_t a_len, const rm_xprecfft_double * b, size_t b_len, rm_xprecfft_double * out, size_t out_len, rm_xprecfft_complex * scratch, size_t scratch_len, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_convolve_u(const rm_xprecfft_double * a, size_t a_len, const rm_xprecfft_double * b, size_t b_len, const double * std_dev_a, size_t std_dev_a_len, const double * std_dev_b, size_t std_dev_b_count, rm_xprecfft_double * out, size_t out_len, double * variance, size_t variance_len, rm_xprecfft_complex * scratch, size_t scratch_len, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_czt(const rm_xprecfft_complex * x, size_t x_len, double start, double step, rm_xprecfft_complex * out, size_t out_len, rm_xprecfft_complex * scratch, size_t scratch_len, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_czt_u(const rm_xprecfft_complex * x, size_t x_len, double start, double step, const rm_xprecfft_std_dev * std_dev, size_t std_dev_len, rm_xprecfft_complex * out, size_t out_len, rm_xprecfft_variance * variance, size_t variance_len, rm_xprecfft_complex * scratch, size_t scratch_len, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_deconvolve(const rm_xprecfft_double * y, size_t y_len, const rm_xprecfft_double * h, size_t h_len, rm_xprecfft_double * out, size_t out_len, rm_xprecfft_complex * scratch, size_t scratch_len, double * factor, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_deconvolve_u(const rm_xprecfft_double * y, size_t y_len, const rm_xprecfft_double * h, size_t h_len, const double * std_dev, size_t std_dev_len, rm_xprecfft_double * out, size_t out_len, double * variance, size_t variance_len, rm_xprecfft_complex * scratch, size_t scratch_len, double * factor, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_amplitude_phase_uncertainty(rm_xprecfft_complex value, rm_xprecfft_variance variance, rm_xprecfft_polar_uncertainty * out, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_czt_f32(const rm_xprecfft_complex * x, size_t x_len, float start, float step, rm_xprecfft_complex * out, size_t out_len, rm_xprecfft_complex * scratch, size_t scratch_len, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_czt_ratio(const rm_xprecfft_complex * x, size_t x_len, rm_ratio start, rm_ratio step, rm_xprecfft_complex * out, size_t out_len, rm_xprecfft_complex * scratch, size_t scratch_len, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_czt_i64(const rm_xprecfft_complex * x, size_t x_len, int64_t start, int64_t step, rm_xprecfft_complex * out, size_t out_len, rm_xprecfft_complex * scratch, size_t scratch_len, rm_xprecfft_detail * detail);
int32_t rm_xprecfft_deconvolve_f32(const rm_xprecfft_double * y, size_t y_len, const rm_xprecfft_double * h, size_t h_len, rm_xprecfft_double * out, size_t out_len, rm_xprecfft_complex * scratch, size_t scratch_len, float * factor, rm_xprecfft_detail * detail);
