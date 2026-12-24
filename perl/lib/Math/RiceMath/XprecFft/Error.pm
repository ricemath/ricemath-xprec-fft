package Math::RiceMath::XprecFft::Error;

use strict;
use warnings;

use overload '""' => \&message, 'bool' => sub {1}, fallback => 1;

our $VERSION = '0.1.0';

# One subclass per C status kind. Kind 0 is success and has no class.
our %KIND_NAME = (
    1 => 'InvalidInput',
    2 => 'Length',
    3 => 'Overflow',
    4 => 'NullPointer',
    5 => 'Internal',
);

for my $name ( values %KIND_NAME, 'LibraryNotFound' ) {
    no strict 'refs';    ## no critic (ProhibitNoStrict) -- classes are made from one list
    @{"Math::RiceMath::XprecFft::Error::${name}::ISA"} = ('Math::RiceMath::XprecFft::Error');
}

sub class_for_kind {
    my ( $class, $kind ) = @_;
    my $name = $KIND_NAME{$kind} // 'Internal';
    return "Math::RiceMath::XprecFft::Error::$name";
}

sub throw {
    my ( $class, %field ) = @_;
    my $self = bless {%field}, $class;
    die $self;    ## no critic (ErrorHandling::RequireCarping) -- throws an object
}

sub status    { my ($self) = @_; return $self->{status} }
sub kind      { my ($self) = @_; return $self->{kind} }
sub field     { my ($self) = @_; return $self->{field} }                                          ## no critic (Subroutines::ProhibitBuiltinHomonyms) -- accessor name
sub reason    { my ($self) = @_; return $self->{reason} }
sub position  { my ($self) = @_; return $self->{position} }
sub kind_name { my ($self) = @_; return $KIND_NAME{ $self->{kind} // 0 } // 'LibraryNotFound' }

sub message {
    my ($self) = @_;
    return $self->{message} if defined $self->{message};
    my $text = $self->kind_name;
    $text .= " in '$self->{field}'" if defined $self->{field}  && length $self->{field};
    $text .= ": $self->{reason}"    if defined $self->{reason} && length $self->{reason};
    return $text;
}

1;

__END__

=head1 NAME

Math::RiceMath::XprecFft::Error - error classes of Math::RiceMath::XprecFft

=head1 SYNOPSIS

    use Scalar::Util qw(blessed);
    my $ok = eval { Math::RiceMath::XprecFft::fft_scratch_len(0); 1 };
    if ( !$ok && blessed $@ ) { print $@->kind_name, ' ', $@->field, "\n" }

=head1 DESCRIPTION

A function that gets a non-zero C status throws an object of one class for the
C kind. All classes inherit from this base class. The object stringifies to its message.

=head1 CLASSES

C<InvalidInput> (kind 1), C<Length> (2), C<Overflow> (3), C<NullPointer> (4),
C<Internal> (5), each under C<Math::RiceMath::XprecFft::Error::>, and
C<Math::RiceMath::XprecFft::Error::LibraryNotFound> for a missing library.

=head1 METHODS

=head2 throw

    Math::RiceMath::XprecFft::Error::Length->throw( status => 2, kind => 2, field => 'out' );

Dies with a new object made of the fields given.

=head2 class_for_kind

Returns the class name for a C kind number.

=head2 status

The C status code.

=head2 kind

The C kind number of the detail record.

=head2 kind_name

The kind as a name, for example C<InvalidInput>.

=head2 field

The name of the argument that the C detail names.

=head2 reason

The reason text of the C detail.

=head2 position

The position of the item in error, or undef when the detail has none.

=head2 message

The text of the error. The object stringifies to it.

=cut
