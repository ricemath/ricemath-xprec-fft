package main;

use strict;
use warnings;

use Math::RiceMath::XprecFft qw(unit fft rfft convolve deconvolve fft_scratch_len);

# Print the real part of each complex item with one decimal.
sub show_complex {
    my ( $label, $list ) = @_;
    my @text = map { sprintf '%.1f%+.1fi', $_->{re}{hi}, $_->{im}{hi} } @{$list};
    print "$label: @text\n";
    return;
}

# Print the high part of each double-double item with one decimal.
sub show_real {
    my ( $label, $list ) = @_;
    my @text = map { sprintf '%.1f', $_->{hi} } @{$list};
    print "$label: @text\n";
    return;
}

my $root = unit( 1, 8 );
printf "unit(1, 8): %.4f%+.4fi\n", $root->{re}{hi}, $root->{im}{hi};
print 'fft_scratch_len(8): ', fft_scratch_len(8), "\n";
show_complex( 'fft',  fft( [ 1, 2, 3, 4 ], -1 ) );
show_complex( 'rfft', rfft( [ 1, 2, 3, 4 ] ) );
show_real( 'convolve', convolve( [ 1, 2, 3 ], [ 4, 5 ] ) );
my ( $x, $factor ) = deconvolve( [ 1, 2, 3, 4 ], [ 1, 0, 0, 0 ] );
show_real( 'deconvolve', $x );
printf "factor: %.1f\n", $factor;

# An out length of 2 is too short for 4 samples: the C library reports a length error.
my $ok = eval { fft( [ 1, 2, 3, 4 ], -1, 2 ); 1 };
if ( !$ok && ref $@ && $@->isa('Math::RiceMath::XprecFft::Error') ) {
    print 'error: ', $@->kind_name, ' in ', $@->field, "\n";
}
else {
    print "no error\n";
}

1;
