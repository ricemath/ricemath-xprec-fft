! Given the scalar C API, when called, then parts, status, and polar results agree.
program test_api
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_xprec_fft
  implicit none
  interface
    function reference_polar(value,variance,out) bind(c) result(status)
      import cx,complex_variance,polar_uncertainty,c_int32_t
      type(cx), value :: value
      type(complex_variance), value :: variance
      type(polar_uncertainty), intent(inout) :: out
      integer(c_int32_t) :: status
    end function
  end interface
  type(dd) :: a, b
  type(cx) :: root
  type(error_detail) :: detail
  type(polar_uncertainty) :: polar, expected
  type(complex_variance) :: variance
  real(c_double) :: value, part
  integer(c_int32_t) :: status, finite, reference_status
  value=1.0_c_double/7.0_c_double
  status=from_float(value,a,detail)
  call good()
  call same([a%hi,a%lo],[value,0.0_c_double])
  status=new(value,value*epsilon(value),a,detail)
  call good()
  status=hi(a,part,detail)
  call good(); call same([part],[a%hi])
  status=lo(a,part,detail)
  call good(); call same([part],[a%lo])
  status=is_finite(a,finite,detail)
  call good()
  if(finite/=1) error stop 'finite value'
  b=dd(ieee_value(value,ieee_positive_inf),0.0_c_double)
  status=is_finite(b,finite,detail)
  call good()
  if(finite/=0) error stop 'infinite value'
  status=neg(a,b,detail)
  call good(); call same([b%hi,b%lo],[-a%hi,-a%lo])
  status=sqrt_dd(b,a,detail)
  if(status==success) error stop 'negative sqrt accepted'
  status=unit(1_c_int64_t,0_c_int64_t,root,detail)
  if(status==success) error stop 'zero denominator accepted'
  if(trim(error_text(detail%name))/='n') error stop 'unit error name'
  root=cx(dd(3.0_c_double,0.0_c_double),dd(4.0_c_double,0.0_c_double))
  variance=complex_variance(0.25_c_double,0.125_c_double,0.03125_c_double)
  status=amplitude_phase_uncertainty(root,variance,polar,detail)
  call good()
  reference_status=reference_polar(root,variance,expected)
  if(reference_status/=success) error stop 'C polar status'
  call same([polar%amplitude,polar%phase],[expected%amplitude,expected%phase])
  root=cx()
  status=amplitude_phase_uncertainty(root,variance,polar,detail)
  if(status==success) error stop 'uncertain zero accepted'
  call same([polar%amplitude,polar%phase],[expected%amplitude,expected%phase])
  print '(a)', 'Fortran scalar API PASS'
contains
  subroutine good()
    if(status/=success) error stop 'scalar status'
  end subroutine
  subroutine same(a,b)
    real(c_double),intent(in) :: a(:),b(:)
    if(any(transfer(a,[0_c_int64_t],size(a))/=transfer(b,[0_c_int64_t],size(b)))) error stop 'scalar bits'
  end subroutine
end program
