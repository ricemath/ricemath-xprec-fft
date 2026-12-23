!> Double-double arrays. All functions return a C status; zero means success.
module ricemath_xprec_fft
  use, intrinsic :: iso_c_binding
  use ricemath_xprec_fft_c, only: dd, cx, complex_variance, sample_std_dev, &
    error_detail, polar_uncertainty, success, invalid_input, length_error, &
    overflow, null_pointer, internal_error
  use ricemath_xprec_fft_c, only: new => c_new
  use ricemath_xprec_fft_c, only: from_float => c_from
  use ricemath_xprec_fft_c, only: hi => c_hi
  use ricemath_xprec_fft_c, only: lo => c_lo
  use ricemath_xprec_fft_c, only: is_finite => c_is_finite
  use ricemath_xprec_fft_c, only: add => c_add
  use ricemath_xprec_fft_c, only: sub => c_sub
  use ricemath_xprec_fft_c, only: mul => c_mul
  use ricemath_xprec_fft_c, only: div => c_div
  use ricemath_xprec_fft_c, only: neg => c_neg
  use ricemath_xprec_fft_c, only: sqrt_dd => c_sqrt
  use ricemath_xprec_fft_c, only: unit => c_unit
  use ricemath_xprec_fft_c, only: fft_scratch_len => c_fft_scratch_len
  use ricemath_xprec_fft_c, only: convolve_scratch_len => c_convolve_scratch_len
  use ricemath_xprec_fft_c, only: czt_scratch_len => c_czt_scratch_len
  use ricemath_xprec_fft_c, only: deconvolve_scratch_len => c_deconvolve_scratch_len
  use ricemath_xprec_fft_c, only: amplitude_phase_uncertainty => c_amplitude_phase_uncertainty
  use ricemath_xprec_fft_c, only: c_fft, c_fft_u
  use ricemath_xprec_fft_c, only: c_rfft, c_rfft_u
  use ricemath_xprec_fft_c, only: c_irfft
  use ricemath_xprec_fft_c, only: c_convolve, c_convolve_u
  use ricemath_xprec_fft_c, only: c_czt, c_czt_u
  use ricemath_xprec_fft_c, only: c_deconvolve, c_deconvolve_u
  implicit none
  private
  public :: dd, cx, complex_variance, sample_std_dev, error_detail, polar_uncertainty
  public :: success, invalid_input, length_error, overflow, null_pointer, internal_error
  public :: fft, rfft, irfft, convolve, czt, deconvolve, convolution_std_dev, error_text
  public :: new
  public :: from_float
  public :: hi
  public :: lo
  public :: is_finite
  public :: add
  public :: sub
  public :: mul
  public :: div
  public :: neg
  public :: sqrt_dd
  public :: unit
  public :: fft_scratch_len
  public :: convolve_scratch_len
  public :: czt_scratch_len
  public :: deconvolve_scratch_len
  public :: amplitude_phase_uncertainty
  !> Standard uncertainties for two independent convolution inputs.
  type :: convolution_std_dev
    real(c_double), allocatable :: a(:), b(:)
  end type
contains
  !> Read a zero-terminated C error field. See the error example in README.md.
  function error_text(bytes) result(text)
    character(c_char), intent(in) :: bytes(:)
    character(len=size(bytes)) :: text
    integer :: i
    text = ''
    do i = 1, size(bytes)
      if (bytes(i) == c_null_char) exit
      text(i:i) = bytes(i)
    end do
  end function
  function optional_error(detail) result(status)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    character(len=*), parameter :: field = "std_dev"
    character(len=*), parameter :: reason = "supply std_dev and variance together"
    integer :: i
    status = length_error
    detail%kind = status
    detail%name = c_null_char
    detail%reason = c_null_char
    do i = 1, len("std_dev")
      detail%name(i) = field(i:i)
    end do
    do i = 1, len(reason)
      detail%reason(i) = reason(i:i)
    end do
  end function
  !> fft: arrays follow the C rules; errors leave out unchanged.
  !> Example (fixture replay): status = fft(x,direction,out,scratch,detail)
  !> See README.md for units, errors, and the tested basic example.
  function fft(x, direction, out, scratch, detail, std_dev, variance) result(status)
    type(cx), intent(in) :: x(:)
    integer(c_int32_t), intent(in) :: direction
    type(cx), intent(inout) :: out(:)
    type(cx), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    type(sample_std_dev), intent(in), optional :: std_dev(:)
    type(complex_variance), intent(inout), optional :: variance(:)
    if (present(std_dev) .neqv. present(variance)) then
      status = optional_error(detail)
      return
    end if
    if (present(std_dev) .and. present(variance)) then
      status = c_fft_u( &
        x, &
        size(x, kind=c_size_t), &
        direction, &
        std_dev, &
        size(std_dev, kind=c_size_t), &
        out, &
        size(out, kind=c_size_t), &
        variance, &
        size(variance, kind=c_size_t), &
        scratch, &
        size(scratch, kind=c_size_t), &
        detail)
    else
      status = c_fft( &
        x, &
        size(x, kind=c_size_t), &
        direction, &
        out, &
        size(out, kind=c_size_t), &
        scratch, &
        size(scratch, kind=c_size_t), &
        detail)
    end if
  end function
  !> rfft: arrays follow the C rules; errors leave out unchanged.
  !> Example (fixture replay): status = rfft(x,out,scratch,detail)
  !> See README.md for units, errors, and the tested basic example.
  function rfft(x, out, scratch, detail, std_dev, variance) result(status)
    type(dd), intent(in) :: x(:)
    type(cx), intent(inout) :: out(:)
    type(cx), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    type(sample_std_dev), intent(in), optional :: std_dev(:)
    type(complex_variance), intent(inout), optional :: variance(:)
    if (present(std_dev) .neqv. present(variance)) then
      status = optional_error(detail)
      return
    end if
    if (present(std_dev) .and. present(variance)) then
      status = c_rfft_u( &
        x, &
        size(x, kind=c_size_t), &
        std_dev, &
        size(std_dev, kind=c_size_t), &
        out, &
        size(out, kind=c_size_t), &
        variance, &
        size(variance, kind=c_size_t), &
        scratch, &
        size(scratch, kind=c_size_t), &
        detail)
    else
      status = c_rfft( &
        x, &
        size(x, kind=c_size_t), &
        out, &
        size(out, kind=c_size_t), &
        scratch, &
        size(scratch, kind=c_size_t), &
        detail)
    end if
  end function
  !> irfft: arrays follow the C rules; errors leave out unchanged.
  !> Example (fixture replay): status = irfft(x,out,scratch,detail)
  !> See README.md for units, errors, and the tested basic example.
  function irfft(x, out, scratch, detail) result(status)
    type(cx), intent(in) :: x(:)
    type(dd), intent(inout) :: out(:)
    type(cx), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_irfft( &
      x, &
      size(x, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function
  !> convolve: arrays follow the C rules; errors leave out unchanged.
  !> Example (fixture replay): status = convolve(a,b,out,scratch,detail)
  !> See README.md for units, errors, and the tested basic example.
  function convolve(a, b, out, scratch, detail, std_dev, variance) result(status)
    type(dd), intent(in) :: a(:)
    type(dd), intent(in) :: b(:)
    type(dd), intent(inout) :: out(:)
    type(cx), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    type(convolution_std_dev), intent(in), optional :: std_dev
    real(c_double), intent(inout), optional :: variance(:)
    if (present(std_dev) .neqv. present(variance)) then
      status = optional_error(detail)
      return
    end if
    if (present(std_dev) .and. present(variance)) then
      if (.not. allocated(std_dev%a) .or. .not. allocated(std_dev%b)) then
        status = optional_error(detail)
        return
      end if
      status = c_convolve_u( &
        a, &
        size(a, kind=c_size_t), &
        b, &
        size(b, kind=c_size_t), &
        std_dev%a, &
        size(std_dev%a, kind=c_size_t), &
        std_dev%b, &
        size(std_dev%b, kind=c_size_t), &
        out, &
        size(out, kind=c_size_t), &
        variance, &
        size(variance, kind=c_size_t), &
        scratch, &
        size(scratch, kind=c_size_t), &
        detail)
    else
      status = c_convolve( &
        a, &
        size(a, kind=c_size_t), &
        b, &
        size(b, kind=c_size_t), &
        out, &
        size(out, kind=c_size_t), &
        scratch, &
        size(scratch, kind=c_size_t), &
        detail)
    end if
  end function
  !> czt: arrays follow the C rules; errors leave out unchanged.
  !> Example (fixture replay): status = czt(x,start,step,out,scratch,detail)
  !> See README.md for units, errors, and the tested basic example.
  function czt(x, start, step, out, scratch, detail, std_dev, variance) result(status)
    type(cx), intent(in) :: x(:)
    real(c_double), intent(in) :: start
    real(c_double), intent(in) :: step
    type(cx), intent(inout) :: out(:)
    type(cx), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    type(sample_std_dev), intent(in), optional :: std_dev(:)
    type(complex_variance), intent(inout), optional :: variance(:)
    if (present(std_dev) .neqv. present(variance)) then
      status = optional_error(detail)
      return
    end if
    if (present(std_dev) .and. present(variance)) then
      status = c_czt_u( &
        x, &
        size(x, kind=c_size_t), &
        start, &
        step, &
        std_dev, &
        size(std_dev, kind=c_size_t), &
        out, &
        size(out, kind=c_size_t), &
        variance, &
        size(variance, kind=c_size_t), &
        scratch, &
        size(scratch, kind=c_size_t), &
        detail)
    else
      status = c_czt( &
        x, &
        size(x, kind=c_size_t), &
        start, &
        step, &
        out, &
        size(out, kind=c_size_t), &
        scratch, &
        size(scratch, kind=c_size_t), &
        detail)
    end if
  end function
  !> deconvolve: arrays follow the C rules; errors leave out unchanged.
  !> Example (fixture replay): status = deconvolve(y,h,out,scratch,factor,detail)
  !> See README.md for units, errors, and the tested basic example.
  function deconvolve(y, h, out, scratch, factor, detail, std_dev, variance) result(status)
    type(dd), intent(in) :: y(:)
    type(dd), intent(in) :: h(:)
    type(dd), intent(inout) :: out(:)
    type(cx), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    real(c_double), intent(inout) :: factor
    real(c_double), intent(in), optional :: std_dev(:)
    real(c_double), intent(inout), optional :: variance(:)
    if (present(std_dev) .neqv. present(variance)) then
      status = optional_error(detail)
      return
    end if
    if (present(std_dev) .and. present(variance)) then
      status = c_deconvolve_u( &
        y, &
        size(y, kind=c_size_t), &
        h, &
        size(h, kind=c_size_t), &
        std_dev, &
        size(std_dev, kind=c_size_t), &
        out, &
        size(out, kind=c_size_t), &
        variance, &
        size(variance, kind=c_size_t), &
        scratch, &
        size(scratch, kind=c_size_t), &
        factor, &
        detail)
    else
      status = c_deconvolve( &
        y, &
        size(y, kind=c_size_t), &
        h, &
        size(h, kind=c_size_t), &
        out, &
        size(out, kind=c_size_t), &
        scratch, &
        size(scratch, kind=c_size_t), &
        factor, &
        detail)
    end if
  end function
end module
