package Math::RiceMath::Gum::Error;

use strict;
use warnings;

our $VERSION = '0.1.0';

use overload
    q{""}    => sub { $_[0]->message },
    fallback => 1;

sub new {
    my ( $class, %arg ) = @_;
    return bless {%arg}, $class;
}

sub throw {
    my ( $class, %arg ) = @_;
    die $class->new(%arg);
}

sub kind    { return $_[0]->{kind} }
sub message { return $_[0]->{message} }

package Math::RiceMath::Gum::Error::InvalidInput;
our @ISA = ('Math::RiceMath::Gum::Error');

sub throw {
    my ( $class, $name, $reason ) = @_;
    die $class->new(
        kind    => 'InvalidInput',
        name    => $name,
        reason  => $reason,
        message => "invalid input $name: $reason",
    );
}

sub name   { return $_[0]->{name} }
sub reason { return $_[0]->{reason} }

package Math::RiceMath::Gum::Error::NoValue;
our @ISA = ('Math::RiceMath::Gum::Error');

sub throw {
    my ( $class, $reason ) = @_;
    die $class->new( kind => 'NoValue', reason => $reason, message => "no value: $reason" );
}

sub reason { return $_[0]->{reason} }

package Math::RiceMath::Gum::Error::NoConvergence;
our @ISA = ('Math::RiceMath::Gum::Error');

sub throw {
    my ( $class, $reason ) = @_;
    die $class->new(
        kind    => 'NoConvergence',
        reason  => $reason,
        message => "no convergence: $reason",
    );
}

sub reason { return $_[0]->{reason} }

1;

__END__

=head1 NAME

Math::RiceMath::Gum::Error - the error classes of the functions

=head1 SYNOPSIS

    use Math::RiceMath::Gum::Error;
    eval { Math::RiceMath::Gum::Error::NoValue->throw('why') };
    print "$@";    # no value: why

=head1 DESCRIPTION

One class per variant of the Rust C<Error>: C<InvalidInput> (fields C<name>
and C<reason>), C<NoValue> and C<NoConvergence> (field C<reason>). Each is a
subclass of C<Math::RiceMath::Gum::Error>. An object stringifies to the text
of the Rust C<Display>.

=head1 METHODS

=head2 throw

Dies with a new object of the class.

=head2 kind

The variant name.

=head2 message

The text of the error.

=head2 name

The argument name (C<InvalidInput> only).

=head2 reason

What is wrong.

=cut
