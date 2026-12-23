package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin    ();
use File::Spec ();

my $perl_dir = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );
my $root_dir = File::Spec->catdir( $perl_dir,     File::Spec->updir );
my $example  = File::Spec->catfile( $perl_dir, 'examples', 'example.pl' );
my $document = File::Spec->catfile( $root_dir, 'docs',     'perl.md' );

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "close: $!";
    return $text;
}

my $doc    = slurp($document);
my $script = slurp($example);

# The text block after the marker.
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ($expected) = $doc =~ m{\Q$marker\E\s*```text\n(.*?)```}xms;
ok( defined $expected, 'the document has the marker and a text block' )
    or BAIL_OUT('no expected output in docs/perl.md');

# Run the example with the same module path as this test.
my @include = map {"-I$_"} @INC;
open my $run, '-|', $^X, @include, $example or croak "run: $!";
local $/ = undef;
my $actual = <$run>;
close $run or croak "example failed: $?";

my @want = split /\n/xms, $expected;
my @have = split /\n/xms, $actual;
for my $i ( 0 .. ( @want > @have ? $#want : $#have ) ) {
    my $want = $want[$i] // '(no line)';
    my $have = $have[$i] // '(no line)';
    is $have, $want, 'output line ' . ( $i + 1 ) . " equals the document: $want";
}

# The perl block equals the script.
my @blocks = $doc =~ m{```perl\n(.*?)```}xmsg;
ok( ( scalar grep { $_ eq $script } @blocks ), 'a perl block of the document equals the script' );

# Every exported name is in the document.
require Math::RiceMath::XprecFft;
my @names = @Math::RiceMath::XprecFft::EXPORT_OK;
ok( scalar @names, 'the module exports names' );
for my $name (@names) {
    ok( index( $doc, "### `$name`" ) >= 0, "the document has a section for $name" );
}

done_testing;

1;
