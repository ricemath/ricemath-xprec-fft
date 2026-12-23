package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Math::RiceMath::XprecFft qw(:all);

# Expected values are exact small-integer results, equal to one run of the
# Rust core for the same inputs.
sub hi_of {
    my ($list) = @_;
    return [ map { $_->{hi} } @{$list} ];
}

sub re_of {
    my ($list) = @_;
    return [ map { $_->{re}{hi} } @{$list} ];
}

is( fft_scratch_len(8),           48, 'fft_scratch_len 8' );
is( fft_scratch_len(0),           0,  'fft_scratch_len 0' );
is( convolve_scratch_len( 4, 4 ), 70, 'convolve_scratch_len 4 4' );
ok( czt_scratch_len( 4, 4 ) > 0,   'czt_scratch_len' );
ok( deconvolve_scratch_len(4) > 0, 'deconvolve_scratch_len' );

my $unit = unit( 1, 4 );
is( [ $unit->{re}{hi}, $unit->{im}{hi} ], [ 0, 1 ], 'unit 1 4' );
is( [ @{ unit( 0, 4 ) }{qw(re im)} ],
    [ { hi => 0 + 1, lo => 0 }, { hi => 0, lo => 0 } ],
    'unit 0 4'
);

is( re_of( fft( [ 1, 2, 3, 4 ], 1 ) ),           [ 2.5, -0.5, -0.5, -0.5 ], 'fft 4' );
is( re_of( fft( [ 1, 1 ], 1 ) ),                 [ 1, 0 ],                  'fft 2' );
is( hi_of( irfft( rfft( [ 1, 2, 3, 4 ] ), 4 ) ), [ 1, 2, 3, 4 ],            'rfft then irfft' );
is( hi_of( irfft( rfft( [ 2, 0 ] ), 2 ) ),       [ 2, 0 ],                  'rfft then irfft 2' );

is( hi_of( scalar convolve( [ 1, 2 ], [ 3, 4 ] ) ), [ 3, 10, 8 ], 'convolve 1' );
is( hi_of( scalar convolve( [ 1, 1 ], [ 1, 1 ] ) ), [ 1, 2,  1 ], 'convolve 2' );
is( hi_of( scalar deconvolve( [ 3, 10, 8, 0 ], [ 3, 4, 0, 0 ] ) ),
    [ 1, 2, 0, 0 ],
    'deconvolve padded'
);

my @zero_sd = ( { re => 0, im => 0 } ) x 4;
ok( scalar fft_u( [ 1, 2, 3, 4 ], 1, \@zero_sd ),                       'fft_u runs' );
ok( scalar rfft_u( [ 1, 2, 3, 4 ], \@zero_sd ),                         'rfft_u runs' );
ok( scalar convolve_u( [ 1, 2 ], [ 3, 4 ], [ 0, 0 ], [ 0, 0 ] ),        'convolve_u runs' );
ok( scalar czt( [ { re => 1, im => 0 }, { re => 2, im => 0 } ], 0, 0 ), 'czt runs' );

# One error case per module: class and fields of the C detail.
my $e = dies { fft( [ 1, 2, 3, 4 ], 1, 3 ) };
ok( $e->isa('Math::RiceMath::XprecFft::Error::Length'), 'fourier error class' );
is( [ $e->kind_name, $e->field, $e->reason ],
    [ 'Length',      'out',     'wrong length' ],
    'fourier detail'
);
$e = dies { convolve( [ 1, 2 ], [ 1, 2 ], 2 ) };
ok( $e->isa('Math::RiceMath::XprecFft::Error::Length'), 'products error class' );
is( $e->field, 'out', 'products detail' );
$e = dies { deconvolve( [ 1, 2 ], [ 1, 2, 3 ] ) };
ok( $e->isa('Math::RiceMath::XprecFft::Error::Length'), 'unfold error class' );
is( $e->field, 'h', 'unfold detail' );
$e = dies { unit( 1, 0 ) };
ok( $e->isa('Math::RiceMath::XprecFft::Error::InvalidInput'), 'turn error class' );
is( $e->field, 'n', 'turn detail' );

# Every exported name has POD.
open my $fh, '<', $INC{'Math/RiceMath/XprecFft.pm'} or croak "open: $!";
my $source = do { local $/ = undef; <$fh> };
close $fh or croak "close: $!";
for my $name (@Math::RiceMath::XprecFft::EXPORT_OK) {
    like( $source, qr/^=head2 [ ] \Q$name\E $/mx, "POD for $name" );
}

done_testing;

1;
