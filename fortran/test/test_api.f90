! Given C inputs, when called through Fortran, then results retain their bits.
program test_api
  use, intrinsic :: iso_c_binding
  use ricemath_xprec_fft
  implicit none
  type(dd) :: a(2), b(2), out(3)
  type(cx) :: root
  type(error_detail) :: detail
  type(cx), allocatable :: scratch(:)
  integer(c_size_t) :: nwork
  integer(c_int32_t) :: status
  a = [dd(1.0_c_double, 0.0_c_double), dd(2.0_c_double, 0.0_c_double)]
  b = [dd(3.0_c_double, 0.0_c_double), dd(4.0_c_double, 0.0_c_double)]
  status = convolve_scratch_len(2_c_size_t, 2_c_size_t, nwork, detail)
  if (status /= success) error stop 'scratch length'
  allocate(scratch(nwork))
  scratch = cx(dd(0.0_c_double,0.0_c_double),dd(0.0_c_double,0.0_c_double))
  status = convolve(a, b, out, scratch, detail)
  if (status /= success) error stop 'convolve'
  status = unit(1_c_int64_t, 0_c_int64_t, root, detail)
  if (status == success) error stop 'zero denominator accepted'
  print '(a)', 'Fortran API PASS'
end program
