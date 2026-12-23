package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find ();
use FindBin    ();
use File::Spec ();

my $perl_dir = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );
chdir $perl_dir or croak "chdir: $!";

my %on_disk;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            my $name = $File::Find::name;
            $name =~ s{\A\./}{}xms;
            -f $name and $on_disk{$name} = 1;
        },
    },
    q{.}
);

open my $manifest, '<', 'MANIFEST' or croak "MANIFEST: $!";
my @lines = grep {m{\S}xms} <$manifest>;
close $manifest or croak "close: $!";
chomp @lines;
my %listed = map { $_ => 1 } @lines;

is [ grep { !$listed{$_} } sort keys %on_disk ], [], 'every file is in MANIFEST';
is [ grep { !-e $_ } sort keys %listed ],        [], 'every MANIFEST line exists';

open my $cargo_fh, '<', '../Cargo.toml' or croak "Cargo.toml: $!";
my ($cargo) = map { m{\Aversion\s*=\s*"([^"]+)"}xms ? $1 : () } <$cargo_fh>;
close $cargo_fh or croak "close: $!";

require Math::RiceMath::XprecFft;
is $Math::RiceMath::XprecFft::VERSION, $cargo, 'VERSION equals Cargo.toml';
ok( Math::RiceMath::XprecFft->can('VERSION'), 'module loads' );

done_testing;

1;
