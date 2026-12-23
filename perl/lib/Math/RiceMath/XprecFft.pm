package Math::RiceMath::XprecFft;

use strict;
use warnings;

use Exporter 'import';
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Math::RiceMath::XprecFft::Error;
use Math::RiceMath::XprecFft::FFI;

our $VERSION = '0.0.0';

# Kinds of argument. A Perl argument is a scalar, a list ref (input), or the
# length of a buffer (output, variance, scratch). Item sizes are in bytes.
#   scalar kinds: u64 usize i32 f64
#   input lists:  cin (complex) din (double-double) sd (std dev re/im) f64s (doubles)
#   lengths:      cout dout vout rvar scr
my %SCALAR_TYPE = ( u64 => 'uint64', usize => 'size_t', i32 => 'sint32', f64 => 'double' );
my %ITEM_BYTES  = (
    cin  => 32,
    din  => 16,
    sd   => 16,
    f64s => 8,
    cout => 32,
    dout => 16,
    vout => 24,
    rvar => 8,
    scr  => 32
);

# name, C name, argument names, kinds, default of out, default of scratch, extra outputs.
# Out defaults: x (length of the first list), half (x/2+1), conv (a+b-1), none (required).
# Scratch defaults: fft, conv, czt, dec (the C scratch helpers).
my @TABLE = (
    [ 'unit',            'unit',            [qw(k n)], [qw(u64 u64)], undef, undef, 'cres' ],
    [ 'fft_scratch_len', 'fft_scratch_len', ['n'],     ['usize'],     undef, undef, 'usz' ],
    [ 'fft',   'fft',   [qw(x direction out scratch)], [qw(cin i32 cout scr)], 'x',    'fft' ],
    [ 'rfft',  'rfft',  [qw(x out scratch)],           [qw(din cout scr)],     'half', 'fft' ],
    [ 'irfft', 'irfft', [qw(x out scratch)],           [qw(cin dout scr)],     'none', 'fft' ],
    [   'fft_u', 'fft_u',
        [qw(x direction std_dev out variance scratch)],
        [qw(cin i32 sd cout vout scr)],
        'x', 'fft'
    ],
    [   'rfft_u', 'rfft_u',
        [qw(x std_dev out variance scratch)],
        [qw(din sd cout vout scr)],
        'half', 'fft'
    ],
    [   'convolve_scratch_len', 'convolve_scratch_len', [qw(n m)], [qw(usize usize)], undef, undef,
        'usz'
    ],
    [ 'czt_scratch_len', 'czt_scratch_len', [qw(n count)], [qw(usize usize)], undef, undef, 'usz' ],
    [ 'convolve', 'convolve', [qw(a b out scratch)], [qw(din din dout scr)], 'conv', 'conv' ],
    [   'convolve_u', 'convolve_u',
        [qw(a b std_dev_a std_dev_b out variance scratch)],
        [qw(din din f64s f64s dout rvar scr)],
        'conv', 'conv'
    ],
    [ 'czt', 'czt', [qw(x start step out scratch)], [qw(cin f64 f64 cout scr)], 'x', 'czt' ],
    [   'czt_u', 'czt_u',
        [qw(x start step std_dev out variance scratch)],
        [qw(cin f64 f64 sd cout vout scr)],
        'x', 'czt'
    ],
    [ 'deconvolve_scratch_len', 'deconvolve_scratch_len', ['n'], ['usize'], undef, undef, 'usz' ],
    [   'deconvolve', 'deconvolve', [qw(y h out scratch)], [qw(din din dout scr)], 'x', 'dec',
        'fac'
    ],
    [   'deconvolve_u', 'deconvolve_u',
        [qw(y h std_dev out variance scratch)],
        [qw(din din f64s dout rvar scr)],
        'x', 'dec', 'fac'
    ],
);

our @EXPORT_OK   = map { $_->[0] } @TABLE;
our %EXPORT_TAGS = ( all => [@EXPORT_OK] );

sub _dd {
    my ($v) = @_;
    return ( $v->{hi} // 0, $v->{lo} // 0 ) if ref $v eq 'HASH';
    return ( $v,            0 );
}

sub _cx {
    my ($v) = @_;
    return ( _dd( $v->{re} // 0 ), _dd( $v->{im} // 0 ) ) if ref $v eq 'HASH';
    return ( _dd($v), 0, 0 );
}

sub _sd {
    my ($v) = @_;
    return ( $v->{re} // 0, $v->{im} // 0 ) if ref $v eq 'HASH';
    return ( $v,            0 );
}

sub _plain { my ($v) = @_; return $v }

my %PACK_ITEM = ( cin => \&_cx, din => \&_dd, sd => \&_sd, f64s => \&_plain );

# A list ref becomes a packed buffer. Returns the scalar and its item count.
sub _pack_list {
    my ( $kind, $list ) = @_;
    die "list reference expected\n" if ref $list ne 'ARRAY';
    my $code = $PACK_ITEM{$kind};
    return ( pack( 'd<*', map { $code->($_) } @{$list} ), scalar @{$list} );
}

# Pointer of a buffer; a null pointer for an empty buffer (valid for length 0).
sub _pointer {
    my ($reference) = @_;
    return 0 if !length ${$reference};
    my ($pointer) = scalar_to_buffer( ${$reference} );
    return $pointer;
}

sub _unpack_items {
    my ( $buffer, $width ) = @_;
    my @flat = unpack 'd<*', $buffer;
    my @items;
    push @items, [ splice @flat, 0, $width ] while @flat;
    return @items;
}

my %UNPACK = (
    cout => sub {
        return [
            map {
                { re => { hi => $_->[0], lo => $_->[1] }, im => { hi => $_->[2], lo => $_->[3] } }
            } _unpack_items( $_[0], 4 )
        ];
    },
    dout => sub {
        return [ map { { hi => $_->[0], lo => $_->[1] } } _unpack_items( $_[0], 2 ) ];
    },
    vout => sub {
        return [ map { { re => $_->[0], im => $_->[1], cov => $_->[2] } }
                _unpack_items( $_[0], 3 ) ];
    },
    rvar => sub { return [ unpack 'd<*', $_[0] ] },
);

# Default out length from the lengths of the first two lists.
my %OUT_DEFAULT = (
    x    => sub { return $_[0] },
    half => sub { return int( $_[0] / 2 ) + 1 },
    conv => sub { return $_[0] + $_[1] - 1 },
);

# Scratch length from the C helpers. $x is the first list length, $y the second, $out the out length.
my %SCRATCH_DEFAULT = (
    fft  => sub { return scratch_len( 'fft_scratch_len',      ( $_[0] > $_[2] ? $_[0] : $_[2] ) ) },
    conv => sub { return scratch_len( 'convolve_scratch_len', $_[0], $_[1] ) },
    czt  => sub { return scratch_len( 'czt_scratch_len',      $_[0], $_[2] ) },
    dec  => sub { return scratch_len( 'deconvolve_scratch_len', $_[0] ) },
);

sub scratch_len {
    my ( $c_name, @args ) = @_;
    my $detail = Math::RiceMath::XprecFft::FFI::new_detail();
    my $out    = "\0" x 8;
    my $code
        = Math::RiceMath::XprecFft::FFI::function( "rm_xprecfft_$c_name",
        ( ('size_t') x scalar @args ),
        'opaque', 'detail_t' );
    my $status = $code->( @args, _pointer( \$out ), $detail );
    Math::RiceMath::XprecFft::FFI::check_status( $status, $detail );
    return unpack 'Q<', $out;
}

# Fills the lengths of the lists and the defaults of out and scratch.
sub _lengths {
    my ( $row, $args ) = @_;
    my $kinds = $row->[3];
    my %packed;
    my @lists;
    for my $i ( 0 .. $#{$kinds} ) {
        next if !exists $PACK_ITEM{ $kinds->[$i] };
        my ( $buffer, $count ) = _pack_list( $kinds->[$i], $args->[$i] );
        $packed{$i} = [ $buffer, $count ];
        push @lists, $count;
    }
    return ( \%packed, \@lists );
}

# Builds the C types and arguments of one call.
sub _build_call {
    my ( $row, $args )                                           = @_;
    my ( undef, undef, undef, $kinds, $out_mode, $scratch_mode ) = @{$row};
    my ( $packed, $lists )                                       = _lengths( $row, $args );
    my $out_len;
    my ( @types, @values, @buffers, %outputs );
    for my $i ( 0 .. $#{$kinds} ) {
        my $kind = $kinds->[$i];
        if ( exists $packed->{$i} ) {
            my $buffer = \$packed->{$i}[0];
            my $count  = $packed->{$i}[1];
            push @buffers, $buffer;
            push @types,   'opaque',           'size_t';
            push @values,  _pointer($buffer), $count;
        }
        elsif ( exists $SCALAR_TYPE{$kind} ) {
            push @types,  $SCALAR_TYPE{$kind};
            push @values, $args->[$i];
        }
        else {
            my $length = $args->[$i];
            if ( !defined $length ) {
                $length = _default_length( $kind, $out_mode, $scratch_mode, $lists, $out_len );
            }
            $out_len = $length if $kind =~ /^ [cd] out $/x;
            my $buffer = \( "\0" x ( $length * $ITEM_BYTES{$kind} ) );
            $outputs{$i} = $buffer;
            push @buffers, $buffer;
            push @types,   'opaque',           'size_t';
            push @values,  _pointer($buffer), $length;
        }
    }
    return ( \@types, \@values, \%outputs, \@buffers );
}

sub _default_length {
    my ( $kind, $out_mode, $scratch_mode, $lists, $out_len ) = @_;
    my @sizes = ( @{$lists}, 0, 0 );
    return $out_len if $kind eq 'vout' || $kind eq 'rvar';
    return $SCRATCH_DEFAULT{$scratch_mode}->( @sizes[ 0, 1 ], $out_len // 0 ) if $kind eq 'scr';
    my $rule = $OUT_DEFAULT{$out_mode} or die "argument out is required\n";
    return $rule->( @sizes[ 0, 1 ] );
}

# One call: returns the output values in C order.
sub _call {
    my ( $row, @args ) = @_;
    my ( $name, $c_name, undef, $kinds, undef, undef, $extra ) = @{$row};
    die "$name: expected " . scalar @{$kinds} . " arguments\n" if @args > @{$kinds};
    my ( $types, $values, $outputs, $buffers ) = _build_call( $row, \@args );
    my $detail = Math::RiceMath::XprecFft::FFI::new_detail();
    my ( $result, $scalar ) = _extra_output($extra);
    push @{$types},  @{$scalar};
    push @{$values}, _extra_argument( $extra, $result );
    my $code
        = Math::RiceMath::XprecFft::FFI::function( "rm_xprecfft_$c_name", @{$types}, 'detail_t' );
    Math::RiceMath::XprecFft::FFI::check_status( $code->( @{$values}, $detail ), $detail );
    my @out = map { $UNPACK{ $kinds->[$_] }->( ${ $outputs->{$_} } ) }
        grep { exists $outputs->{$_} && exists $UNPACK{ $kinds->[$_] } } 0 .. $#{$kinds};
    return ( @out, _extra_value( $extra, $result ) );
}

# Types and storage of the extra scalar output (record, size, or factor).
sub _extra_output {
    my ($extra) = @_;
    return ( undef,                                        [] )            if !defined $extra;
    return ( Math::RiceMath::XprecFft::FFI::new_complex(), ['complex_t'] ) if $extra eq 'cres';
    return ( \( "\0" x 8 ),                                ['opaque'] );
}

sub _extra_argument {
    my ( $extra, $result ) = @_;
    return () if !defined $extra;
    return $extra eq 'cres' ? $result : _pointer($result);
}

sub _extra_value {
    my ( $extra, $result ) = @_;
    return () if !defined $extra;
    if ( $extra eq 'cres' ) {
        return {
            re => { hi => $result->re_hi, lo => $result->re_lo },
            im => { hi => $result->im_hi, lo => $result->im_lo },
        };
    }
    return ( $extra eq 'usz' ? unpack( 'Q<', ${$result} ) : unpack( 'd<', ${$result} ) );
}

for my $row (@TABLE) {
    my $name = $row->[0];
    no strict 'refs';    ## no critic (ProhibitNoStrict) -- subs are made from one table
    *{$name} = sub {
        my @out = _call( $row, @_ );
        return wantarray ? @out : $out[0];
    };
}

1;

__END__

=head1 NAME

Math::RiceMath::XprecFft - Perl binding of the ricemath extended-precision FFT C library

=head1 SYNOPSIS

    use Math::RiceMath::XprecFft qw(fft fft_scratch_len);
    my $spectrum = fft( [ 1, 0, 0, 0 ], -1 );
    print $spectrum->[0]{re}{hi}, "\n";

=head1 DESCRIPTION

This module binds the C library of the ricemath extended-precision FFT with
L<FFI::Platypus>. Each function is a line of one table.

A double-double is a hash ref C<{ hi =E<gt> $x, lo =E<gt> $y }>. A complex number is
C<{ re =E<gt> $dd, im =E<gt> $dd }>. Where a function takes such a value, a plain number
is also valid. A standard uncertainty of a complex sample is C<{ re =E<gt> $x, im =E<gt> $y }>.
A variance of a complex value is C<{ re, im, cov }>.

The arguments C<out>, C<variance> and C<scratch> are lengths. When undef or
missing, each gets its natural length (C<out> must be given for C<irfft>).
Each function returns its outputs in the order of the C function: C<out>, then
C<variance>, then (for C<deconvolve>) the factor. In scalar context it returns the first.

=head1 FUNCTIONS

=head2 unit

    my $z = unit( $k, $n );

The unit root C<exp(-2 pi i k / n)> as a complex double-double.

=head2 fft_scratch_len

    my $length = fft_scratch_len($n);

The scratch length in complex items for transforms of length C<n>.

=head2 fft

    my $out = fft( $x, $direction, $out, $scratch );

The complex FFT. C<direction> is -1 (forward, no scale) or +1 (inverse, scale C<1/n>).

=head2 rfft

    my $out = rfft( $x, $out, $scratch );

The FFT of real samples. It gives C<n/2+1> complex items.

=head2 irfft

    my $out = irfft( $x, $out, $scratch );

The inverse of C<rfft>. C<out> is the real length and is required.

=head2 fft_u

    my ( $out, $variance ) = fft_u( $x, $direction, $std_dev, $out, $variance, $scratch );

As C<fft>, with the variances of the output for the standard uncertainties C<std_dev>.

=head2 rfft_u

    my ( $out, $variance ) = rfft_u( $x, $std_dev, $out, $variance, $scratch );

As C<rfft>, with variances.

=head2 convolve_scratch_len

    my $length = convolve_scratch_len( $n, $m );

The scratch length for a convolution of lengths C<n> and C<m>.

=head2 czt_scratch_len

    my $length = czt_scratch_len( $n, $count );

The scratch length for a chirp transform of C<n> samples to C<count> points.

=head2 convolve

    my $out = convolve( $a, $b, $out, $scratch );

The linear convolution of two real lists. It gives C<n+m-1> items.

=head2 convolve_u

    my ( $out, $variance ) = convolve_u( $a, $b, $std_dev_a, $std_dev_b, $out, $variance, $scratch );

As C<convolve>, with real variances. The uncertainties are lists of doubles.

=head2 czt

    my $out = czt( $x, $start, $step, $out, $scratch );

The chirp transform C<exp(-2 pi i j (start + k step))>.

=head2 czt_u

    my ( $out, $variance ) = czt_u( $x, $start, $step, $std_dev, $out, $variance, $scratch );

As C<czt>, with variances.

=head2 deconvolve_scratch_len

    my $length = deconvolve_scratch_len($n);

The scratch length for a deconvolution of length C<n>.

=head2 deconvolve

    my ( $out, $factor ) = deconvolve( $y, $h, $out, $scratch );

The deconvolution of C<y> by the kernel C<h> of the same length. C<factor> is the
largest over the smallest spectral magnitude of C<h>.

=head2 deconvolve_u

    my ( $out, $variance, $factor ) = deconvolve_u( $y, $h, $std_dev, $out, $variance, $scratch );

As C<deconvolve>, with real variances for the uncertainties of C<y>.

=head1 ERRORS

A non-zero C status throws an object of a class of
L<Math::RiceMath::XprecFft::Error>: C<InvalidInput>, C<Length>, C<Overflow>,
C<NullPointer> or C<Internal>, with the fields C<status>, C<kind>, C<field> and
C<reason> of the C detail. A missing library throws C<LibraryNotFound>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
