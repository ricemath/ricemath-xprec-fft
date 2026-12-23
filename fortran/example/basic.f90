program basic
  use, intrinsic :: iso_c_binding
  use ricemath_xprec_fft
  implicit none
  type(dd) :: a(2), b(2), out(3)
  type(cx), allocatable :: scratch(:)
  type(error_detail) :: detail
  integer(c_size_t) :: count
  integer(c_int32_t) :: status
  a = [dd(1.0_c_double,0.0_c_double), dd(2.0_c_double,0.0_c_double)]
  b = [dd(3.0_c_double,0.0_c_double), dd(4.0_c_double,0.0_c_double)]
  out = dd()
  status = convolve_scratch_len(2_c_size_t,2_c_size_t,count,detail)
  if (status /= success) then
    print *, trim(error_text(detail%name)), ': ', trim(error_text(detail%reason))
    stop 1
  end if
  allocate(scratch(count))
  scratch = cx()
  status = convolve(a,b,out,scratch,detail)
  if (status /= success) then
    print *, trim(error_text(detail%name)), ': ', trim(error_text(detail%reason))
    stop 1
  end if
  print '(3(f4.0,1x))', out%hi
end program
