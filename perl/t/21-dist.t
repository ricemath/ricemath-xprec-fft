package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Copy ();
use File::Find ();
use File::Path qw(make_path);
use File::Spec ();
use File::Temp qw(tempdir);
use FindBin    ();

my $make      = $ENV{MAKE} // 'make';
my $have_make = system( $make, '--version' ) == 0;
skip_all('make is not installed') if !$have_make;

my $perl_dir = File::Spec->rel2abs( File::Spec->catdir( $FindBin::Bin, File::Spec->updir ) );
my $work     = tempdir( CLEANUP => 1 );
my $copy     = File::Spec->catdir( $work, 'perl' );

# Copy the dist tree to a directory outside the repository.
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            my $from = $File::Find::name;
            my $rel  = File::Spec->abs2rel( $from, $perl_dir );
            my $to   = File::Spec->catfile( $copy, $rel );
            if   ( -d $from ) { make_path($to) }
            else              { File::Copy::copy( $from, $to ) or croak "copy $from: $!" }
        },
    },
    $perl_dir
);

# Run one command in the copy; the output is quiet unless it fails.
sub in_copy {
    my @command = @_;
    my $log     = File::Spec->catfile( $work, 'log.txt' );
    my $pid     = fork;
    croak "fork: $!" if !defined $pid;
    if ( !$pid ) {
        chdir $copy or croak "chdir: $!";
        open STDOUT, '>',  $log     or croak "log: $!";
        open STDERR, '>&', \*STDOUT or croak "log: $!";
        exec @command or croak "exec: $!";
    }
    waitpid $pid, 0;
    my $status = $?;
    if ($status) {
        open my $fh, '<', $log or croak "log: $!";
        local $/ = undef;
        diag(<$fh>);
        close $fh or croak "close: $!";
    }
    return $status;
}

is in_copy( $^X,   'Makefile.PL' ), 0, 'perl Makefile.PL works';
is in_copy( $make, 'distcheck' ),   0, 'make distcheck works';
is in_copy( $make, 'dist' ),        0, 'make dist works';
my @tarballs = glob File::Spec->catfile( $copy, '*.tar.gz' );
is scalar @tarballs, 1, 'make dist made one tarball';

done_testing;

1;
