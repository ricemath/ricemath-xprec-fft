package Math::RiceMath::XprecFft::FFI;

use strict;
use warnings;
 
use Cwd            qw(abs_path);
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use Math::RiceMath::XprecFft::Error;

our $VERSION = '0.1.0';

# Records of the C header. Field order and types follow rm_xprecfft_detail
# and rm_xprecfft_complex.
{

    package Math::RiceMath::XprecFft::FFI::Detail;    ## no critic (Modules::ProhibitMultiplePackages) -- record classes
    use FFI::Platypus::Record;
    record_layout_1( sint32 => 'kind', 'string(32)' => 'name', 'string(128)' => 'reason' );
}
{

    package Math::RiceMath::XprecFft::FFI::Complex;    ## no critic (Modules::ProhibitMultiplePackages) -- record classes
    use FFI::Platypus::Record;
    record_layout_1( double => 're_hi', double => 're_lo', double => 'im_hi', double => 'im_lo' );
}

my $FFI;
my %FUNCTION;

sub _library_name {
    return $^O eq 'darwin' ? 'libricemath_xprec_fft_capi.dylib' : 'libricemath_xprec_fft_capi.so';
}

sub _repository_root {
    my $here = dirname( abs_path(__FILE__) );
    return abs_path( File::Spec->catdir( $here, ( File::Spec->updir ) x 5 ) );
}

sub library_path {
    my $env = $ENV{RICEMATH_XPREC_FFT_LIB};
    return $env if defined $env && length $env && -f $env;
    my $built = File::Spec->catfile( _repository_root(), 'target', 'release', _library_name() );
    return $built if -f $built;
    my $named = defined $env && length $env ? $env : '(unset)';
    Math::RiceMath::XprecFft::Error::LibraryNotFound->throw(
        message => "library not found: RICEMATH_XPREC_FFT_LIB=$named; default path $built",
        reason  => "searched $named and $built",
    );
    return;
}

sub ffi {
    return $FFI if $FFI;
    my $ffi = FFI::Platypus->new( api => 2, lib => [ library_path() ] );
    $ffi->type( 'record(Math::RiceMath::XprecFft::FFI::Detail)*'  => 'detail_t' );
    $ffi->type( 'record(Math::RiceMath::XprecFft::FFI::Complex)*' => 'complex_t' );
    $FFI = $ffi;
    return $FFI;
}

# A C function that returns int32. $types is the list of C argument types.
sub function {
    my ( $c_name, @types ) = @_;
    return $FUNCTION{$c_name} //= ffi()->function( $c_name => [@types] => 'sint32' );
}

sub new_detail {
    return Math::RiceMath::XprecFft::FFI::Detail->new( kind => 0, name => q{}, reason => q{} );
}

sub new_complex {
    return Math::RiceMath::XprecFft::FFI::Complex->new(
        re_hi => 0,
        re_lo => 0,
        im_hi => 0,
        im_lo => 0
    );
}

# The text of a fixed-size C string field, up to the first zero byte.
sub _text {
    my ($raw) = @_;
    $raw //= q{};
    $raw =~ s/\0.*//sx;
    return $raw;
}

# Throws the class of a non-zero status, with the fields of the detail record.
sub check_status {
    my ( $status, $detail ) = @_;
    return 1 if $status == 0;
    my $class = Math::RiceMath::XprecFft::Error->class_for_kind( $detail->kind || $status );
    my ( $field, $reason ) = map { _text($_) } $detail->name, $detail->reason;
    $class->throw(
        status => $status,
        kind   => $detail->kind || $status,
        field  => $field,
        reason => $reason,
    );
    return;
}

1;

__END__

=head1 NAME

Math::RiceMath::XprecFft::FFI - internal FFI::Platypus layer

=head1 DESCRIPTION

Internal. It finds the C library, makes the records of the C header and
checks the status of a call. Do not use it outside this dist.

=head2 library_path

Returns the library path from C<RICEMATH_XPREC_FFT_LIB>, else the path
C<target/release/libricemath_xprec_fft_capi.so> (C<.dylib> on macOS) under the
repository root. Throws C<Math::RiceMath::XprecFft::Error::LibraryNotFound>
that names both places when neither exists.

=head2 ffi

Returns the shared L<FFI::Platypus> object.

=head2 function

Returns the code for a C function that returns C<int32_t>.

=head2 new_detail

Returns a new detail record.

=head2 new_complex

Returns a new complex record.

=head2 check_status

Returns true for status zero, else throws the error class of the detail kind.

=cut
