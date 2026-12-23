! Given repository fixtures, when replayed, then Fortran matches Rust bits.
program test_fixtures
  use, intrinsic :: iso_c_binding
  use ricemath_xprec_fft
  implicit none
  character(len=65536) :: row, reference
  character(len=:), allocatable :: name, args, expected
  real(c_double), allocatable :: v(:), actual(:), wanted(:)
  type(dd), allocatable :: a(:), b(:), r(:)
  type(cx), allocatable :: x(:), z(:), work(:)
  type(dd) :: answer
  type(cx) :: root
  type(error_detail) :: detail
  integer :: fixtures, refs, io, count, direction, m
  integer(c_int32_t) :: status
  integer(c_size_t) :: nwork
  real(c_double) :: factor, scale
  open(newunit=fixtures, file='../tests/fixtures/values.tsv', status='old', action='read')
  open(newunit=refs, file='../target/fortran-reference.txt', status='old', action='read')
  read(fixtures,'(a)') row
  read(fixtures,'(a)') row
  count = 0
  do
    read(fixtures,'(a)',iostat=io) row
    if (io /= 0) exit
    name = field(trim(row), achar(9), 1)
    args = field(trim(row), achar(9), 2)
    expected = field(trim(row), achar(9), 4)
    status = success
    select case(name)
    case('add','sub','mul','div','sqrt','unit')
      v = numbers(args)
      select case(name)
      case('add')
        status = add(dd(v(1),v(2)),dd(v(3),v(4)),answer,detail)
      case('sub')
        status = sub(dd(v(1),v(2)),dd(v(3),v(4)),answer,detail)
      case('mul')
        status = mul(dd(v(1),v(2)),dd(v(3),v(4)),answer,detail)
      case('div')
        status = div(dd(v(1),v(2)),dd(v(3),v(4)),answer,detail)
      case('sqrt')
        status = sqrt_dd(dd(v(1),v(2)),answer,detail)
      case('unit')
        status = unit(int(v(1),c_int64_t),int(v(2),c_int64_t),root,detail)
      end select
      call check_status()
      if (name == 'unit') then
        actual = flat_cx([root])
      else
        actual = flat_dd([answer])
      end if
      wanted = numbers(expected)
      read(row(index(row,achar(9),back=.true.)+1:),*) scale
      call near(actual, wanted, scale)
    case('dft','rfft','convolve','czt','deconvolve')
      if (allocated(work)) deallocate(work)
      if (allocated(z)) deallocate(z)
      if (allocated(r)) deallocate(r)
      select case(name)
      case('dft')
        v = numbers(field(args,';',2)); x = complex_values(v)
        read(args(:index(args,';')-1),*) direction
        allocate(z(size(x))); z = cx()
        status = fft_scratch_len(size(x,kind=c_size_t),nwork,detail)
        call check_status(); allocate(work(nwork)); work = cx()
        status = fft(x,int(direction,c_int32_t),z,work,detail)
        actual = flat_cx(z)
      case('rfft')
        v = numbers(args); a = real_values(v)
        allocate(z(size(a)/2+1)); z = cx()
        status = fft_scratch_len(size(a,kind=c_size_t),nwork,detail)
        call check_status(); allocate(work(nwork)); work = cx()
        status = rfft(a,z,work,detail)
        actual = flat_cx(z)
        call check_status()
        allocate(r(size(a))); r = dd()
        status = irfft(z,r,work,detail)
        call check_status()
        call near(flat_dd(r),flat_dd(a),maxval(abs(v)))
      case('convolve')
        v = numbers(field(args,';',1)); a = real_values(v)
        v = numbers(field(args,';',2)); b = real_values(v)
        allocate(r(size(a)+size(b)-1)); r = dd()
        status = convolve_scratch_len(size(a,kind=c_size_t),size(b,kind=c_size_t),nwork,detail)
        call check_status(); allocate(work(nwork)); work = cx()
        status = convolve(a,b,r,work,detail)
        actual = flat_dd(r)
      case('czt')
        v = numbers(field(args,';',1)); factor = v(1)
        v = numbers(field(args,';',2)); scale = v(1)
        v = numbers(field(args,';',3)); m = int(v(1))
        v = numbers(field(args,';',4)); x = complex_values(v)
        allocate(z(m)); z = cx()
        status = czt_scratch_len(size(x,kind=c_size_t),int(m,c_size_t),nwork,detail)
        call check_status(); allocate(work(nwork)); work = cx()
        status = czt(x,factor,scale,z,work,detail)
        actual = flat_cx(z)
      case('deconvolve')
        v = numbers(field(args,';',1)); a = real_values(v)
        v = numbers(field(args,';',2)); b = real_values(v)
        allocate(r(size(a))); r = dd()
        status = deconvolve_scratch_len(size(a,kind=c_size_t),nwork,detail)
        call check_status(); allocate(work(nwork)); work = cx()
        status = deconvolve(a,b,r,work,factor,detail)
        actual = [flat_dd(r),factor]
      end select
      call check_status()
      read(refs,'(a)',iostat=io) reference
      if (io /= 0) error stop 'missing reference'
      if (field(trim(reference),achar(9),1) /= name) error stop 'reference order'
      wanted = bits_values(field(trim(reference),achar(9),3))
      if (size(actual) /= size(wanted)) error stop 'reference shape'
      if (any(transfer(actual,[0_c_int64_t],size(actual)) /= &
              transfer(wanted,[0_c_int64_t],size(wanted)))) error stop 'reference bits'
    case default
      error stop 'unhandled fixture'
    end select
    count = count + 1
  end do
  close(fixtures); close(refs)
  if (count < 500) error stop 'fixture coverage'
  print '(a,i0)', 'Fortran fixtures PASS: ',count
contains
  function field(text,separator,index) result(value)
    character(len=*), intent(in) :: text,separator
    integer, intent(in) :: index
    character(len=:), allocatable :: value
    integer :: start,finish,j
    start = 1
    do j=1,index-1
      finish = scan(text(start:),separator)
      if (finish == 0) error stop 'missing field'
      start = start + finish
    end do
    finish = scan(text(start:),separator)
    if (finish == 0) finish = len(text)-start+2
    value = text(start:start+finish-2)
  end function
  function numbers(text) result(values)
    character(len=*), intent(in) :: text
    real(c_double), allocatable :: values(:)
    integer :: j,n
    character(len=len(text)) :: numeric
    numeric=text
    do j=1,len(text)
      if(numeric(j:j)==";") numeric(j:j)=","
    end do
    n=1
    do j=1,len(text)
      if (numeric(j:j)==',') n=n+1
    end do
    allocate(values(n)); read(numeric,*) values
  end function
  function bits_values(text) result(values)
    character(len=*), intent(in) :: text
    real(c_double), allocatable :: values(:)
    character(len=:), allocatable :: token
    integer(c_int64_t) :: bits
    integer :: j,n
    n=(len(text)+1)/17
    allocate(values(n))
    do j=1,n
      token=field(text,',',j); read(token,'(z16)') bits
      values(j)=transfer(bits,0.0_c_double)
    end do
  end function
  function real_values(values) result(result)
    real(c_double), intent(in) :: values(:)
    type(dd), allocatable :: result(:)
    integer :: j
    allocate(result(size(values)/2))
    do j=1,size(result)
      status=new(values(2*j-1),values(2*j),result(j),detail)
      call check_status()
    end do
  end function
  function complex_values(values) result(result)
    real(c_double), intent(in) :: values(:)
    type(cx), allocatable :: result(:)
    type(dd), allocatable :: parts(:)
    integer :: j
    parts=real_values(values); allocate(result(size(parts)/2))
    do j=1,size(result)
      result(j)=cx(parts(2*j-1),parts(2*j))
    end do
  end function
  function flat_dd(values) result(result)
    type(dd), intent(in) :: values(:)
    real(c_double) :: result(2*size(values))
    integer :: j
    do j=1,size(values)
      result(2*j-1:2*j)=[values(j)%hi,values(j)%lo]
    end do
  end function
  function flat_cx(values) result(result)
    type(cx), intent(in) :: values(:)
    real(c_double) :: result(4*size(values))
    integer :: j
    do j=1,size(values)
      result(4*j-3:4*j)=flat_dd([values(j)%re,values(j)%im])
    end do
  end function
  subroutine near(actual,wanted,scale)
    real(c_double), intent(in) :: actual(:),wanted(:),scale
    integer :: j
    real(c_double) :: delta
    if(size(actual)/=size(wanted)) error stop 'fixture shape'
    do j=1,size(actual),2
      delta=(actual(j)-wanted(j))+(actual(j+1)-wanted(j+1))
      if(abs(delta)>max(abs(scale)*1e-28_c_double,1e-290_c_double)) then
        print *,name,actual,wanted
        error stop 'fixture value'
      end if
    end do
  end subroutine
  subroutine check_status()
    if(status/=success) then
      print *,name,trim(error_text(detail%name)),trim(error_text(detail%reason))
      error stop 'fixture status'
    end if
  end subroutine
end program
