package Math::RiceMath::Gum::Normal;
use strict;
use warnings;
use POSIX qw(erfc);
use Math::RiceMath::Gum::Combine;
use Exporter 'import';
our @EXPORT_OK = qw(normal_cdf normal_quantile);
my $ROUND  = Math::RiceMath::Gum::Combine->can('_round');
my $BAD    = Math::RiceMath::Gum::Combine->can('_bad');
my $VALUE  = Math::RiceMath::Gum::Combine->can('_value');
my $FINITE = Math::RiceMath::Gum::Combine->can('_finite');
my $EPS    = Math::RiceMath::Gum::Combine->can('_epsilon');
our $VERSION = '0.1.0';
sub _r { my ($v) = @_; return $ROUND->($v) }

sub normal_cdf {
    my ($z) = @_;
    $BAD->( 'z', 'must not be NaN' ) if $z != $z;
    return $VALUE->( 0.5 * _r( erfc( _r( -$z * _r( sqrt(0.5) ) ) ) ) );
}

sub normal_quantile {
    my ($p) = @_;
    $BAD->( 'p', 'must be finite and strictly between 0 and 1' )
        if !$FINITE->($p) || $p <= 0 || $p >= 1;
    return 0 if $p == 0.5;
    my $upper = $p > 0.5;
    my $q     = $upper ? _r( 1 - $p ) : $p;
    my $log_q = _r( log $q );
    my ( $lo, $hi ) = ( -_r( sqrt( _r( -2 * $log_q ) ) ), 0 );
    my $x              = _r( $lo * 0.5 );
    my $density_factor = _r( 1 / _r( sqrt( _r( 2 * _r( atan2( 0, -1 ) ) ) ) ) );
    my $tol            = 4 * $EPS->();

    for ( 1 .. 100 ) {
        my $cdf      = normal_cdf($x);
        my $residual = _r( log($cdf) ) - $log_q;
        $residual = _r($residual);
        if   ( $residual < 0 ) { $lo = $x }
        else                   { $hi = $x }
        my $density = _r( _r( exp( _r( _r( -0.5 * $x ) * $x ) ) ) * $density_factor );
        my $step    = _r( $residual * _r( $cdf / $density ) );
        return $upper ? -$x : $x if abs($step) <= _r( $tol * abs($x) );
        my $next = _r( $x - $step );
        $next = _r( $lo + _r( _r( $hi - $lo ) * 0.5 ) ) if $next <= $lo || $next >= $hi;
        return $upper ? -$next : $next if abs( _r( $next - $x ) ) <= _r( $tol * abs($x) );
        $x = $next;
    }
    return Math::RiceMath::Gum::Error::NoConvergence->throw(
        'normal quantile did not converge in 100 steps');
}
1;
__END__

=head1 NAME

Math::RiceMath::Gum::Normal - standard normal probabilities and quantiles

=head1 SYNOPSIS

    use Math::RiceMath::Gum::Normal qw(normal_cdf normal_quantile);

=head1 FUNCTIONS

=head2 normal_cdf($z)

Returns the lower-tail probability, including at either infinity. Rejects NaN.

=head2 normal_quantile($p)

Returns the quantile for finite C<0 E<lt> p E<lt> 1>, using bracketed Newton steps.
Precision follows C<$Math::RiceMath::Gum::Combine::PRECISION>.

=cut
