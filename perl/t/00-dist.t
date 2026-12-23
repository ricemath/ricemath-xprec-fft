use strict;
use warnings;
use Test2::V0;
use File::Find ();
use FindBin    ();
use File::Spec ();

my $perl_dir = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );
chdir $perl_dir or die "chdir: $!";

my %on_disk;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub { -f $_ and $on_disk{$_} = 1 },
    },
    'lib', 't',
    'Makefile.PL',
    'MANIFEST',
    '.perlcriticrc',
    '.perltidyrc'
);

open my $fh, '<', 'MANIFEST' or die "MANIFEST: $!";
my %listed = map { chomp; $_ => 1 } grep {/\S/} <$fh>;
close $fh;

is [ grep { !$listed{$_} } sort keys %on_disk ], [], 'every file is in MANIFEST';
is [ grep { !-e $_ } sort keys %listed ],        [], 'every MANIFEST line exists';

open my $cf, '<', '../Cargo.toml' or die "Cargo.toml: $!";
my ($cargo) = map { /^version\s*=\s*"([^"]+)"/ ? $1 : () } <$cf>;
close $cf;

require Math::RiceMath::XprecFft;
is $Math::RiceMath::XprecFft::VERSION, $cargo, 'VERSION equals Cargo.toml';
ok( Math::RiceMath::XprecFft->can('VERSION'), 'module loads' );

done_testing;
