package Math::RiceMath::XprecFft;

use strict;
use warnings;

our $VERSION   = '0.0.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::XprecFft - Perl binding of the ricemath extended-precision FFT C library

=head1 SYNOPSIS

    use Math::RiceMath::XprecFft ();
    print $Math::RiceMath::XprecFft::VERSION, "\n";

=head1 DESCRIPTION

This module binds the C library of the ricemath extended-precision FFT with
L<FFI::Platypus>. Later versions add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
