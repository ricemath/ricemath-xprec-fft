! Generated from the repository C header by fortran/tools/gen_bindings.py.
! Every call returns a status. See README.md for errors and examples.
module ricemath_xprec_fft_c
  use, intrinsic :: iso_c_binding
  implicit none
  integer(c_int32_t), parameter :: success = 0
  integer(c_int32_t), parameter :: invalid_input = 1
  integer(c_int32_t), parameter :: length_error = 2
  integer(c_int32_t), parameter :: overflow = 3
  integer(c_int32_t), parameter :: null_pointer = 4
  integer(c_int32_t), parameter :: internal_error = 5
  type, bind(c) :: dd
    real(c_double) :: hi = 0.0_c_double
    real(c_double) :: lo = 0.0_c_double
  end type
  type, bind(c) :: cx
    type(dd) :: re = dd()
    type(dd) :: im = dd()
  end type
  type, bind(c) :: complex_variance
    real(c_double) :: re = 0.0_c_double
    real(c_double) :: im = 0.0_c_double
    real(c_double) :: cov = 0.0_c_double
  end type
  type, bind(c) :: sample_std_dev
    real(c_double) :: re = 0.0_c_double
    real(c_double) :: im = 0.0_c_double
  end type
  type, bind(c) :: error_detail
    integer(c_int32_t) :: kind = 0
    character(kind=c_char) :: name(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type
  type, bind(c) :: polar_uncertainty
    real(c_double) :: amplitude = 0.0_c_double
    real(c_double) :: phase = 0.0_c_double
  end type
  type, bind(c) :: ratio
    integer(c_int64_t) :: num = 0
    integer(c_int64_t) :: den = 0
  end type
  interface
    !> C new: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_new( &
      hi, &
      lo, &
      out, &
      detail) bind(c, name="rm_xprecfft_new") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: hi
      real(c_double), value :: lo
      type(dd), intent(inout) :: out
      type(error_detail), intent(inout) :: detail
    end function
    !> C from: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_from( &
      value, &
      out, &
      detail) bind(c, name="rm_xprecfft_from") result(status)
      import
      integer(c_int32_t) :: status
      real(c_double), value :: value
      type(dd), intent(inout) :: out
      type(error_detail), intent(inout) :: detail
    end function
    !> C hi: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_hi( &
      value, &
      out, &
      detail) bind(c, name="rm_xprecfft_hi") result(status)
      import
      integer(c_int32_t) :: status
      type(dd), value :: value
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout) :: detail
    end function
    !> C lo: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_lo( &
      value, &
      out, &
      detail) bind(c, name="rm_xprecfft_lo") result(status)
      import
      integer(c_int32_t) :: status
      type(dd), value :: value
      real(c_double), intent(inout) :: out
      type(error_detail), intent(inout) :: detail
    end function
    !> C is_finite: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_is_finite( &
      value, &
      out, &
      detail) bind(c, name="rm_xprecfft_is_finite") result(status)
      import
      integer(c_int32_t) :: status
      type(dd), value :: value
      integer(c_int32_t), intent(inout) :: out
      type(error_detail), intent(inout) :: detail
    end function
    !> C add: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_add( &
      a, &
      b, &
      out, &
      detail) bind(c, name="rm_xprecfft_add") result(status)
      import
      integer(c_int32_t) :: status
      type(dd), value :: a
      type(dd), value :: b
      type(dd), intent(inout) :: out
      type(error_detail), intent(inout) :: detail
    end function
    !> C sub: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_sub( &
      a, &
      b, &
      out, &
      detail) bind(c, name="rm_xprecfft_sub") result(status)
      import
      integer(c_int32_t) :: status
      type(dd), value :: a
      type(dd), value :: b
      type(dd), intent(inout) :: out
      type(error_detail), intent(inout) :: detail
    end function
    !> C mul: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_mul( &
      a, &
      b, &
      out, &
      detail) bind(c, name="rm_xprecfft_mul") result(status)
      import
      integer(c_int32_t) :: status
      type(dd), value :: a
      type(dd), value :: b
      type(dd), intent(inout) :: out
      type(error_detail), intent(inout) :: detail
    end function
    !> C div: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_div( &
      a, &
      b, &
      out, &
      detail) bind(c, name="rm_xprecfft_div") result(status)
      import
      integer(c_int32_t) :: status
      type(dd), value :: a
      type(dd), value :: b
      type(dd), intent(inout) :: out
      type(error_detail), intent(inout) :: detail
    end function
    !> C neg: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_neg( &
      value, &
      out, &
      detail) bind(c, name="rm_xprecfft_neg") result(status)
      import
      integer(c_int32_t) :: status
      type(dd), value :: value
      type(dd), intent(inout) :: out
      type(error_detail), intent(inout) :: detail
    end function
    !> C sqrt: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_sqrt( &
      value, &
      out, &
      detail) bind(c, name="rm_xprecfft_sqrt") result(status)
      import
      integer(c_int32_t) :: status
      type(dd), value :: value
      type(dd), intent(inout) :: out
      type(error_detail), intent(inout) :: detail
    end function
    !> C unit: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_unit( &
      k, &
      n, &
      out, &
      detail) bind(c, name="rm_xprecfft_unit") result(status)
      import
      integer(c_int32_t) :: status
      integer(c_int64_t), value :: k
      integer(c_int64_t), value :: n
      type(cx), intent(inout) :: out
      type(error_detail), intent(inout) :: detail
    end function
    !> C fft_scratch_len: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_fft_scratch_len( &
      n, &
      out, &
      detail) bind(c, name="rm_xprecfft_fft_scratch_len") result(status)
      import
      integer(c_int32_t) :: status
      integer(c_size_t), value :: n
      integer(c_size_t), intent(inout) :: out
      type(error_detail), intent(inout) :: detail
    end function
    !> C convolve_scratch_len: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_convolve_scratch_len( &
      n, &
      m, &
      out, &
      detail) bind(c, name="rm_xprecfft_convolve_scratch_len") result(status)
      import
      integer(c_int32_t) :: status
      integer(c_size_t), value :: n
      integer(c_size_t), value :: m
      integer(c_size_t), intent(inout) :: out
      type(error_detail), intent(inout) :: detail
    end function
    !> C czt_scratch_len: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_czt_scratch_len( &
      n, &
      count, &
      out, &
      detail) bind(c, name="rm_xprecfft_czt_scratch_len") result(status)
      import
      integer(c_int32_t) :: status
      integer(c_size_t), value :: n
      integer(c_size_t), value :: count
      integer(c_size_t), intent(inout) :: out
      type(error_detail), intent(inout) :: detail
    end function
    !> C deconvolve_scratch_len: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_deconvolve_scratch_len( &
      n, &
      out, &
      detail) bind(c, name="rm_xprecfft_deconvolve_scratch_len") result(status)
      import
      integer(c_int32_t) :: status
      integer(c_size_t), value :: n
      integer(c_size_t), intent(inout) :: out
      type(error_detail), intent(inout) :: detail
    end function
    !> C fft: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_fft( &
      x, &
      x_len, &
      direction, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_xprecfft_fft") result(status)
      import
      integer(c_int32_t) :: status
      type(cx), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: direction
      type(cx), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(cx), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail), intent(inout) :: detail
    end function
    !> C rfft: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_rfft( &
      x, &
      x_len, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_xprecfft_rfft") result(status)
      import
      integer(c_int32_t) :: status
      type(dd), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      type(cx), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(cx), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail), intent(inout) :: detail
    end function
    !> C irfft: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_irfft( &
      x, &
      x_len, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_xprecfft_irfft") result(status)
      import
      integer(c_int32_t) :: status
      type(cx), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      type(dd), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(cx), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail), intent(inout) :: detail
    end function
    !> C fft_u: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_fft_u( &
      x, &
      x_len, &
      direction, &
      std_dev, &
      std_dev_len, &
      out, &
      out_len, &
      variance, &
      variance_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_xprecfft_fft_u") result(status)
      import
      integer(c_int32_t) :: status
      type(cx), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int32_t), value :: direction
      type(sample_std_dev), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      type(cx), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(complex_variance), intent(inout) :: variance(*)
      integer(c_size_t), value :: variance_len
      type(cx), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail), intent(inout) :: detail
    end function
    !> C rfft_u: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_rfft_u( &
      x, &
      x_len, &
      std_dev, &
      std_dev_len, &
      out, &
      out_len, &
      variance, &
      variance_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_xprecfft_rfft_u") result(status)
      import
      integer(c_int32_t) :: status
      type(dd), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      type(sample_std_dev), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      type(cx), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(complex_variance), intent(inout) :: variance(*)
      integer(c_size_t), value :: variance_len
      type(cx), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail), intent(inout) :: detail
    end function
    !> C convolve: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_convolve( &
      a, &
      a_len, &
      b, &
      b_len, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_xprecfft_convolve") result(status)
      import
      integer(c_int32_t) :: status
      type(dd), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      type(dd), intent(in) :: b(*)
      integer(c_size_t), value :: b_len
      type(dd), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(cx), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail), intent(inout) :: detail
    end function
    !> C convolve_u: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_convolve_u( &
      a, &
      a_len, &
      b, &
      b_len, &
      std_dev_a, &
      std_dev_a_len, &
      std_dev_b, &
      std_dev_b_count, &
      out, &
      out_len, &
      variance, &
      variance_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_xprecfft_convolve_u") result(status)
      import
      integer(c_int32_t) :: status
      type(dd), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      type(dd), intent(in) :: b(*)
      integer(c_size_t), value :: b_len
      real(c_double), intent(in) :: std_dev_a(*)
      integer(c_size_t), value :: std_dev_a_len
      real(c_double), intent(in) :: std_dev_b(*)
      integer(c_size_t), value :: std_dev_b_count
      type(dd), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_double), intent(inout) :: variance(*)
      integer(c_size_t), value :: variance_len
      type(cx), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail), intent(inout) :: detail
    end function
    !> C czt: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_czt( &
      x, &
      x_len, &
      start, &
      step, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_xprecfft_czt") result(status)
      import
      integer(c_int32_t) :: status
      type(cx), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: start
      real(c_double), value :: step
      type(cx), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(cx), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail), intent(inout) :: detail
    end function
    !> C czt_u: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_czt_u( &
      x, &
      x_len, &
      start, &
      step, &
      std_dev, &
      std_dev_len, &
      out, &
      out_len, &
      variance, &
      variance_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_xprecfft_czt_u") result(status)
      import
      integer(c_int32_t) :: status
      type(cx), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: start
      real(c_double), value :: step
      type(sample_std_dev), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      type(cx), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(complex_variance), intent(inout) :: variance(*)
      integer(c_size_t), value :: variance_len
      type(cx), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail), intent(inout) :: detail
    end function
    !> C deconvolve: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_deconvolve( &
      y, &
      y_len, &
      h, &
      h_len, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      factor, &
      detail) bind(c, name="rm_xprecfft_deconvolve") result(status)
      import
      integer(c_int32_t) :: status
      type(dd), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      type(dd), intent(in) :: h(*)
      integer(c_size_t), value :: h_len
      type(dd), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(cx), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      real(c_double), intent(inout) :: factor
      type(error_detail), intent(inout) :: detail
    end function
    !> C deconvolve_u: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_deconvolve_u( &
      y, &
      y_len, &
      h, &
      h_len, &
      std_dev, &
      std_dev_len, &
      out, &
      out_len, &
      variance, &
      variance_len, &
      scratch, &
      scratch_len, &
      factor, &
      detail) bind(c, name="rm_xprecfft_deconvolve_u") result(status)
      import
      integer(c_int32_t) :: status
      type(dd), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      type(dd), intent(in) :: h(*)
      integer(c_size_t), value :: h_len
      real(c_double), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      type(dd), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_double), intent(inout) :: variance(*)
      integer(c_size_t), value :: variance_len
      type(cx), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      real(c_double), intent(inout) :: factor
      type(error_detail), intent(inout) :: detail
    end function
    !> C amplitude_phase_uncertainty: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_amplitude_phase_uncertainty( &
      value, &
      variance, &
      out, &
      detail) bind(c, name="rm_xprecfft_amplitude_phase_uncertainty") result(status)
      import
      integer(c_int32_t) :: status
      type(cx), value :: value
      type(complex_variance), value :: variance
      type(polar_uncertainty), intent(inout) :: out
      type(error_detail), intent(inout) :: detail
    end function
    !> C czt_f32: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_czt_f32( &
      x, &
      x_len, &
      start, &
      step, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_xprecfft_czt_f32") result(status)
      import
      integer(c_int32_t) :: status
      type(cx), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: start
      real(c_float), value :: step
      type(cx), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(cx), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail), intent(inout) :: detail
    end function
    !> C czt_ratio: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_czt_ratio( &
      x, &
      x_len, &
      start, &
      step, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_xprecfft_czt_ratio") result(status)
      import
      integer(c_int32_t) :: status
      type(cx), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      type(ratio), value :: start
      type(ratio), value :: step
      type(cx), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(cx), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail), intent(inout) :: detail
    end function
    !> C czt_i64: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_czt_i64( &
      x, &
      x_len, &
      start, &
      step, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_xprecfft_czt_i64") result(status)
      import
      integer(c_int32_t) :: status
      type(cx), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_int64_t), value :: start
      integer(c_int64_t), value :: step
      type(cx), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(cx), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail), intent(inout) :: detail
    end function
    !> C deconvolve_f32: returns status and leaves results unchanged on error.
!> See README.md for its rule, units, and tested examples.
    function c_deconvolve_f32( &
      y, &
      y_len, &
      h, &
      h_len, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      factor, &
      detail) bind(c, name="rm_xprecfft_deconvolve_f32") result(status)
      import
      integer(c_int32_t) :: status
      type(dd), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      type(dd), intent(in) :: h(*)
      integer(c_size_t), value :: h_len
      type(dd), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(cx), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      real(c_float), intent(inout) :: factor
      type(error_detail), intent(inout) :: detail
    end function
  end interface
end module
