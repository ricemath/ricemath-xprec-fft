package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin ();
use lib "$FindBin::Bin/lib";
use Replay qw(read_results run_line missing_names);

my $path = $ENV{RICEMATH_XPREC_FFT_RESULTS};
if ( !defined $path || $path eq q{} ) {
    croak 'RICEMATH_XPREC_FFT_RESULTS is not set: it names the fixture results file of the Rust core';
}

# Fixture functions with no public Perl sub (double-double arithmetic has no C export).
my @expected_missing = qw(add div mul sqrt sub);

my ( $rows, $end ) = read_results($path);

# Function names of the fixture file.
my $fixtures = "$FindBin::Bin/../../tests/fixtures/values.tsv";
open my $fh, '<', $fixtures or croak "open $fixtures: $!";
my ( %fixture_count, $seen_header );
while ( my $line = <$fh> ) {
    next if $line =~ m{\A \#}xms;
    if ( !$seen_header ) { $seen_header = 1; next }
    my ($name) = split /\t/xms, $line, 2;
    $fixture_count{$name}++;
}
close $fh or croak "close $fixtures: $!";

my %line_count;
$line_count{ $_->{name} }++ for @{$rows};

is( scalar @{$rows},           $end,                         'R count equals END' );
is( [ sort keys %line_count ], [ sort keys %fixture_count ], 'every function has a line' );
is( \%line_count, \%fixture_count, 'line count of each function equals its fixture rows' );
is( missing_names( keys %line_count ), \@expected_missing, 'functions with no public Perl sub' );

my ( @difference, %replayed, %skipped );
for my $row ( @{$rows} ) {
    if ( grep { $_ eq $row->{name} } @expected_missing ) {
        $skipped{ $row->{name} }++;
        next;
    }
    my $got  = run_line($row);
    my @want = $row->{results} eq q{-} ? () : split /,/xms, $row->{results};
    $replayed{ $row->{name} }++;
    my @bad;
    push @bad, "status $got->{status} want $row->{status}" if $got->{status} != $row->{status};
    push @bad, "detail $got->{detail} want $row->{detail}" if $got->{detail} ne $row->{detail};
    push @bad, 'result bits differ' if join( q{,}, @{ $got->{results} } ) ne join q{,}, @want;
    push @difference, "$row->{id}: " . join '; ', @bad if @bad;
}

my $replayed = 0;
$replayed += $_ for values %replayed;
my $skipped = 0;
$skipped += $_ for values %skipped;
note("replayed $replayed lines, skipped $skipped lines (no public sub), $end in END");
note($_) for @difference[ 0 .. ( @difference > 10 ? 9 : $#difference ) ];
note( 'differences: ' . scalar @difference );

is( scalar @difference, 0, 'every replayed line has the same status, bits and detail field' );
ok( $replayed > 0, 'some lines were replayed' );
is( $replayed + $skipped, $end, 'every line is replayed or listed as having no public sub' );

done_testing;

1;
