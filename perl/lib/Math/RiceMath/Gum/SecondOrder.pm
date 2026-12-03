package Math::RiceMath::Gum::SecondOrder;
use strict;
use warnings;
use Math::RiceMath::Gum::Combine;
use Math::RiceMath::Gum::Jet qw(mixed_derivatives);
use Exporter 'import';
our @EXPORT_OK = qw(second_order_standard_uncertainty);
my $ROUND  = Math::RiceMath::Gum::Combine->can('_round');
my $BAD    = Math::RiceMath::Gum::Combine->can('_bad');
my $VALUE  = Math::RiceMath::Gum::Combine->can('_value');
my $FINITE = Math::RiceMath::Gum::Combine->can('_finite');
my $CHECK  = Math::RiceMath::Gum::Combine->can('_all_finite');
my $LENGTH = Math::RiceMath::Gum::Combine->can('_check_len');
our $VERSION = '0.1.0';
sub _r { my ($v) = @_; return $ROUND->($v) }

sub second_order_standard_uncertainty {
    my ( $model, $x, $u, $work ) = @_;
    $BAD->( 'x', 'must hold at least one value' ) if !@{$x};
    $CHECK->( 'x', $x );
    $LENGTH->( 'u', $u, scalar @{$x} );
    for my $v ( @{$u} ) {
        $BAD->( 'u', 'must be finite and nonnegative' )
            if !$FINITE->($v) || $v < 0;
    }
    $LENGTH->( 'work', $work, scalar @{$x} );
    my ( $first, $correction ) = ( 0, 0 );
    for my $i ( 0 .. $#{$u} ) {
        my $ui2 = _r( $u->[$i] * $u->[$i] );
        my $ci  = 0;
        for my $j ( 0 .. $#{$u} ) {
            my $d = mixed_derivatives( $model, $x, $i, $j, $work );
            $ci = $d->{d_i} if $i == $j;
            my $s   = $d->{d_ij};
            my $uj2 = _r( $u->[$j] * $u->[$j] );
            $correction = _r(
                $correction + _r(
                    _r( _r( _r( _r( $s * $s ) / 2 ) + _r( $d->{d_i} * $d->{d_ijj} ) ) * $ui2 )
                        * $uj2
                )
            );
        }
        $first = _r( $first + _r( _r( $ci * $ci ) * $ui2 ) );
    }
    my $total = _r( $first + $correction );
    Math::RiceMath::Gum::Error::NoValue->throw('the second-order variance is negative')
        if $total < 0;
    return $VALUE->( sqrt $total );
}
1;
__END__

=head1 NAME

Math::RiceMath::Gum::SecondOrder - uncertainty with second-order normal terms

=head1 SYNOPSIS

    use Math::RiceMath::Gum::SecondOrder qw(second_order_standard_uncertainty);

=head1 FUNCTIONS

=head2 second_order_standard_uncertainty($model, $x, $u, $work)

Returns the standard uncertainty for independent normal inputs. Arrays C<x>,
C<u> and the caller's Jet workspace must have equal, nonzero lengths.
Throws typed errors for invalid inputs or a negative or nonfinite variance.

=cut
