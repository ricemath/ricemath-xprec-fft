! Given independent errors, when optional std_dev is used, then C results agree.
program test_uncertainty
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_xprec_fft
  use ricemath_xprec_fft_c, only: c_fft_u, c_rfft_u, c_czt_u, c_convolve_u, c_deconvolve_u
  implicit none
  type(cx) :: x(7), z(7), expected_z(7), work(512)
  type(dd) :: a(7), b(7), r(13), expected_r(13)
  type(complex_variance) :: variance(7), expected_variance(7)
  type(sample_std_dev) :: std_dev(7), real_sd(7)
  type(convolution_std_dev) :: pair
  type(error_detail) :: detail
  real(c_double) :: vr(13), expected_vr(13), sa(7), sb(7), factor, expected_factor
  integer(c_int32_t) :: status, reference_status
  integer :: n, i, m, s, direction
  x=cx(); z=cx(); expected_z=cx(); work=cx(); a=dd(); b=dd(); r=dd(); expected_r=dd()
  variance=complex_variance(); expected_variance=complex_variance(); vr=0; expected_vr=0
  do n=1,7
    do i=1,n
      x(i)=cx(dd(sample(i-1,0),0.0_c_double),dd(sample(i-1,1),0.0_c_double))
      a(i)=dd(sample(i-1,2),0.0_c_double)
      b(i)=dd(sample(i-1,3),0.0_c_double)
      std_dev(i)=sample_std_dev(sd(i-1),sd(i+2))
      real_sd(i)=sample_std_dev(sd(i-1),0.0_c_double)
      sa(i)=sd(i-1); sb(i)=sd(i+2)
    end do
    ! One entry broadcasts; n entries describe separate samples.
    do s=1,n,max(1,n-1)
      do direction=-1,1,2
        status=fft(x(:n),int(direction,c_int32_t),z(:n),work,detail,std_dev(:s),variance(:n))
        reference_status=c_fft_u(x,int(n,c_size_t),int(direction,c_int32_t),std_dev,int(s,c_size_t), &
          expected_z,int(n,c_size_t),expected_variance,int(n,c_size_t),work,size(work,kind=c_size_t),detail)
        call check_status()
        call same_cx(z(:n),expected_z(:n)); call same_variance(variance(:n),expected_variance(:n))
      end do
      m=n/2+1
      status=rfft(a(:n),z(:m),work,detail,real_sd(:s),variance(:m))
      reference_status=c_rfft_u(a,int(n,c_size_t),real_sd,int(s,c_size_t),expected_z,int(m,c_size_t), &
        expected_variance,int(m,c_size_t),work,size(work,kind=c_size_t),detail)
      call check_status()
      call same_cx(z(:m),expected_z(:m)); call same_variance(variance(:m),expected_variance(:m))
      status=czt(x(:n),0.125_c_double,0.0625_c_double,z,work,detail,std_dev(:s),variance)
      reference_status=c_czt_u(x,int(n,c_size_t),0.125_c_double,0.0625_c_double,std_dev,int(s,c_size_t), &
        expected_z,size(z,kind=c_size_t),expected_variance,size(variance,kind=c_size_t), &
        work,size(work,kind=c_size_t),detail)
      call check_status()
      call same_cx(z,expected_z); call same_variance(variance,expected_variance)
      pair=convolution_std_dev(sa(:s),sb(:s))
      m=2*n-1
      status=convolve(a(:n),b(:n),r(:m),work,detail,pair,vr(:m))
      reference_status=c_convolve_u(a,int(n,c_size_t),b,int(n,c_size_t),sa,int(s,c_size_t), &
        sb,int(s,c_size_t),expected_r,int(m,c_size_t),expected_vr,int(m,c_size_t), &
        work,size(work,kind=c_size_t),detail)
      call check_status()
      call same_dd(r(:m),expected_r(:m)); call same(vr(:m),expected_vr(:m))
      b=dd(); b(1)=dd(2.0_c_double,0.0_c_double)
      status=deconvolve(a(:n),b(:n),r(:n),work,factor,detail,sa(:s),vr(:n))
      reference_status=c_deconvolve_u(a,int(n,c_size_t),b,int(n,c_size_t),sa,int(s,c_size_t), &
        expected_r,int(n,c_size_t),expected_vr,int(n,c_size_t),work,size(work,kind=c_size_t), &
        expected_factor,detail)
      call check_status()
      call same_dd(r(:n),expected_r(:n)); call same(vr(:n),expected_vr(:n))
      call same([factor],[expected_factor])
    end do
  end do
  ! Given invalid inputs, when called, then status is nonzero and outputs stay intact.
  expected_z=z; expected_r=r; expected_variance=variance; expected_vr=vr
  status=fft(x,0_c_int32_t,z,work,detail)
  call rejected(); call same_cx(z,expected_z)
  status=fft(x,-1_c_int32_t,z,work,detail,std_dev=std_dev)
  call rejected(); call same_cx(z,expected_z)
  status=fft(x,-1_c_int32_t,z,work,detail,variance=variance)
  call rejected(); call same_variance(variance,expected_variance)
  std_dev(1)%re=-1
  status=fft(x,-1_c_int32_t,z,work,detail,std_dev,variance)
  call rejected(); call same_cx(z,expected_z); call same_variance(variance,expected_variance)
  real_sd(1)%re=ieee_value(0.0_c_double,ieee_quiet_nan)
  status=rfft(a,z(:4),work,detail,real_sd,variance(:4))
  call rejected(); call same_cx(z,expected_z)
  status=czt(x,ieee_value(0.0_c_double,ieee_positive_inf),0.0_c_double,z,work,detail)
  call rejected(); call same_cx(z,expected_z)
  status=convolve(a,b,r(:2),work,detail)
  call rejected(); call same_dd(r,expected_r)
  pair=convolution_std_dev(sa(:2),sb(:1))
  status=convolve(a,b,r,work,detail,pair,vr)
  call rejected(); call same_dd(r,expected_r); call same(vr,expected_vr)
  if(allocated(pair%a)) deallocate(pair%a)
  status=convolve(a,b,r,work,detail,pair,vr)
  call rejected()
  b=dd()
  status=deconvolve(a,b,r(:7),work,factor,detail)
  call rejected(); call same_dd(r,expected_r)
  status=irfft(z,r(:7),work(:0),detail)
  call rejected(); call same_dd(r,expected_r)
  status=fft(x(:0),-1_c_int32_t,z(:0),work,detail)
  call rejected(); call same_cx(z,expected_z)
  ! Given zero uncertainties, when transformed, then values keep their bits.
  status=fft(x,-1_c_int32_t,expected_z,work,detail)
  reference_status=success
  call check_status()
  std_dev=sample_std_dev()
  status=fft(x,-1_c_int32_t,z,work,detail,std_dev,variance)
  call check_status(); call same_cx(z,expected_z)
  call same(transfer(variance,[0.0_c_double],21),spread(0.0_c_double,1,21))
  ! Success after all rejections proves the process can continue.
  status=fft(x,-1_c_int32_t,z,work,detail)
  reference_status=success
  call check_status()
  print '(a)', 'Fortran uncertainty and errors PASS'
contains
  real(c_double) function sample(i,k)
    integer,intent(in) :: i,k
    sample=real(mod(i*37+k*11+5,17),c_double)/8.0_c_double-1.0_c_double
  end function
  real(c_double) function sd(i)
    integer,intent(in) :: i
    sd=real(mod(i*5+3,7),c_double)/16.0_c_double
  end function
  subroutine check_status()
    if(status/=success.or.reference_status/=success) then
      print *, status,reference_status,trim(error_text(detail%name)),trim(error_text(detail%reason))
      error stop 'C parity status'
    end if
  end subroutine
  subroutine rejected()
    if(status==success.or.detail%kind/=status) error stop 'missing error status'
    if(len_trim(error_text(detail%name))==0) error stop 'missing error name'
    if(len_trim(error_text(detail%reason))==0) error stop 'missing error reason'
  end subroutine
  subroutine same(a,b)
    real(c_double),intent(in) :: a(:),b(:)
    if(size(a)/=size(b)) error stop 'C parity size'
    if(any(transfer(a,[0_c_int64_t],size(a))/=transfer(b,[0_c_int64_t],size(b)))) error stop 'C parity bits'
  end subroutine
  subroutine same_dd(a,b)
    type(dd),intent(in) :: a(:),b(:)
    call same(transfer(a,[0.0_c_double],2*size(a)),transfer(b,[0.0_c_double],2*size(b)))
  end subroutine
  subroutine same_cx(a,b)
    type(cx),intent(in) :: a(:),b(:)
    call same(transfer(a,[0.0_c_double],4*size(a)),transfer(b,[0.0_c_double],4*size(b)))
  end subroutine
  subroutine same_variance(a,b)
    type(complex_variance),intent(in) :: a(:),b(:)
    call same(transfer(a,[0.0_c_double],3*size(a)),transfer(b,[0.0_c_double],3*size(b)))
  end subroutine
end program
