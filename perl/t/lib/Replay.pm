package Replay;

use strict;
use warnings;
use Carp qw(croak);
use Exporter 'import';
use Math::RiceMath::XprecFft qw(:all);

our @EXPORT_OK = qw(read_results run_line bits_of function_names missing_names);

# Fixture functions that have a public Perl sub, with the kinds of their arguments.
# Kinds: i = integer, f = double, s = list of doubles.
my %TABLE = (
    unit       => { kinds => 'ii',   code => \&_unit },
    dft        => { kinds => 'is',   code => \&_dft },
    rfft       => { kinds => 's',    code => \&_rfft },
    convolve   => { kinds => 'ss',   code => \&_convolve },
    czt        => { kinds => 'ffis', code => \&_czt },
    deconvolve => { kinds => 'ss',   code => \&_deconvolve },
);

sub bits_of {
    my ($value) = @_;
    return sprintf '%016x', unpack 'Q<', pack 'd<', $value;
}

sub _double_of {
    my ($hex) = @_;
    return unpack 'd>', pack 'H16', $hex;
}

sub _slurp_lines {
    my ($path) = @_;
    open my $fh, '<', $path or croak "cannot open $path: $!";
    my @lines = <$fh>;
    close $fh or croak "close $path: $!";
    return @lines;
}

# Reads the results file: returns the R lines (as hashes) and the END count.
sub read_results {
    my ($path) = @_;
    my @lines = _slurp_lines($path);
    my ( @rows, $end );
    my $lineno = 0;
    for my $line (@lines) {
        $lineno++;
        chomp $line;
        my @field = split /\t/xms, $line, -1;
        if ( $field[0] eq 'R' ) {
            croak "bad R line $lineno: expected 8 fields" if @field != 8;
            my %row;
            @row{qw(tag type number id args results status detail)} = @field;
            ( $row{name}, $row{case} ) = split /:/xms, $row{id};
            push @rows, \%row;
        }
        elsif ( my ($count) = $line =~ m{\A END [ \t] (\d+) \z}xms ) {
            $end = $count;
        }
        else {
            croak "bad line $lineno: unknown tag";
        }
    }
    croak "no END line in $path" if !defined $end;
    return ( \@rows, $end );
}

# Splits an argument text into items: integers, doubles and lists of doubles.
sub _parse_args {
    my ( $text, $kinds ) = @_;
    my @token = $text eq q{-} ? () : split /,/xms, $text;
    my @item;
    for my $kind ( split //xms, $kinds ) {
        my $token = shift @token;
        croak "missing argument for kind $kind" if !defined $token;
        if ( $kind eq 'i' ) {
            my ($int) = $token =~ m{\A i (-?\d+) \z}xms;
            croak "integer expected: $token" if !defined $int;
            push @item, $int + 0;
        }
        elsif ( $kind eq 'f' ) {
            push @item, _double_of($token);
        }
        else {
            my ($count) = $token =~ m{\A n (\d+) \z}xms;
            croak "list expected: $token" if !defined $count;
            croak 'list is too short'     if @token < $count;
            push @item, [ map { _double_of($_) } splice @token, 0, $count ];
        }
    }
    croak 'extra argument tokens' if @token;
    return @item;
}

sub _double_doubles {
    my ($flat) = @_;
    return [ map { { hi => $flat->[ 2 * $_ ], lo => $flat->[ 2 * $_ + 1 ] } } 0 .. $#{$flat} / 2 ];
}

sub _complexes {
    my ($flat) = @_;
    return [
        map {
            {   re => { hi => $flat->[ 4 * $_ ],     lo => $flat->[ 4 * $_ + 1 ] },
                im => { hi => $flat->[ 4 * $_ + 2 ], lo => $flat->[ 4 * $_ + 3 ] }
            }
        } 0 .. $#{$flat} / 4
    ];
}

sub _flat_dd {
    my ($list) = @_;
    return map { ( $_->{hi}, $_->{lo} ) } @{$list};
}

sub _flat_cx {
    my ($list) = @_;
    return map { ( $_->{re}{hi}, $_->{re}{lo}, $_->{im}{hi}, $_->{im}{lo} ) } @{$list};
}

sub _unit {
    my ( $k, $n ) = @_;
    return _flat_cx( [ unit( $k, $n ) ] );
}

sub _dft {
    my ( $direction, $x ) = @_;
    return _flat_cx( fft( _complexes($x), $direction ) );
}

sub _rfft {
    my ($x) = @_;
    return _flat_cx( rfft( _double_doubles($x) ) );
}

sub _convolve {
    my ( $a, $b ) = @_;
    return _flat_dd( scalar convolve( _double_doubles($a), _double_doubles($b) ) );
}

sub _czt {
    my ( $start, $step, $count, $x ) = @_;
    return _flat_cx( scalar czt( _complexes($x), $start, $step, $count ) );
}

sub _deconvolve {
    my ( $y, $h )      = @_;
    my ( $x, $factor ) = deconvolve( _double_doubles($y), _double_doubles($h) );
    return ( _flat_dd($x), $factor );
}

# Function names that the fixture rows use and that the table has no public sub for.
sub missing_names {
    my (@name) = @_;
    return [ sort grep { !exists $TABLE{$_} } @name ];
}

sub function_names {
    return [ sort keys %TABLE ];
}

# Runs one R line. Returns { status, detail, results } with results as bit strings.
sub run_line {
    my ($row) = @_;
    my $entry = $TABLE{ $row->{name} } or croak "no public sub for $row->{name}";
    my @arg   = _parse_args( $row->{args}, $entry->{kinds} );
    my @flat;
    my $ok = eval { @flat = $entry->{code}->(@arg); 1 };
    if ($ok) {
        return { status => 0, detail => q{-}, results => [ map { bits_of($_) } @flat ] };
    }
    my $error = $@;
    croak "call died without a C status: $error" if !ref $error || !$error->can('status');
    return { status => $error->status, detail => $error->field // q{-}, results => [] };
}

1;

__END__

=head1 NAME

Replay - helpers of the fixture replay test of Math::RiceMath::XprecFft

=head1 DESCRIPTION

Reads the results file of the Rust core and runs each line through the public subs.

=cut
