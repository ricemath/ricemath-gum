package Math::RiceMath::Gum::Conformity;
use strict;
use warnings;
use Math::RiceMath::Gum::Combine;
use Math::RiceMath::Gum::Normal;
use Math::RiceMath::Gum::StudentT;
use POSIX ();
use Exporter 'import';
our @EXPORT_OK = qw(
    conformity_probability nonconformance_probability acceptance_limits guard_band_simple
    acceptance_limits_guarded conformity_decision measurement_capability_index
    test_uncertainty_ratio consumer_risk producer_risk
);
our $VERSION = 'v0.1.2';
my ( $R, $BAD, $VALUE, $FINITE )
    = map { Math::RiceMath::Gum::Combine->can($_) } qw(_round _bad _value _finite);
my $INF = 9**9**9;
my $NAN = $INF - $INF;

# Gauss-Legendre rule with 16 points: positive nodes and weights (from src/conformity_nodes.rs).
my @GL_NODES = (
    0.09501250983763744, 0.2816035507792589, 0.45801677765722737, 0.6178762444026438,
    0.755404408355003,   0.8656312023878318, 0.9445750230732326,  0.9894009349916499
);
my @GL_WEIGHTS = (
    0.1894506104550685,  0.18260341504492358, 0.16915651939500254,  0.14959598881657674,
    0.12462897125553388, 0.09515851168249279, 0.062253523938647894, 0.027152459411754096
);
my $MAX_PANELS = 2_000_000;

sub _positive {
    my ( $name, $v ) = @_;
    $BAD->( $name, 'must be finite and greater than 0' ) if !$FINITE->($v) || $v <= 0;
    return;
}

sub _limits {
    my ( $lower, $upper ) = @_;
    $BAD->( 'lower', 'limits must not be NaN and lower must be below upper' )
        if $lower != $lower || $upper != $upper || $lower >= $upper;
    return;
}

sub _check_dof {
    my ($nu) = @_;
    $BAD->( 'nu', 'must be greater than 0 (infinity gives the normal)' ) if $nu != $nu || $nu <= 0;
    return;
}

sub _check_probability {
    my ( $name, $p ) = @_;
    $BAD->( $name, 'must be finite and strictly between 0 and 1' )
        if !$FINITE->($p) || $p <= 0 || $p >= 1;
    return;
}

sub _cdf {
    my ( $x, $nu ) = @_;
    return $FINITE->($nu)
        ? Math::RiceMath::Gum::StudentT::student_t_cdf( $x, $nu )
        : Math::RiceMath::Gum::Normal::normal_cdf($x);
}

sub _between {
    my ( $a, $b, $nu ) = @_;
    my $p
        = $a >= 0
        ? $R->( _cdf( -$a, $nu ) - _cdf( -$b, $nu ) )
        : $R->( _cdf( $b,  $nu ) - _cdf( $a,  $nu ) );
    return $p > 0 ? $p : 0;
}

sub conformity_probability {
    my ( $y, $u, $nu, $lower, $upper ) = @_;
    ( $y, $u, $nu, $lower, $upper ) = map { $R->($_) } ( $y, $u, $nu, $lower, $upper );
    $BAD->( 'y', 'must be finite' ) if !$FINITE->($y);
    _positive( 'u', $u );
    _check_dof($nu);
    _limits( $lower, $upper );
    return $VALUE->( _between( $R->( ( $lower - $y ) / $u ), $R->( ( $upper - $y ) / $u ), $nu ) );
}

sub nonconformance_probability {
    my ( $y, $u, $nu, $lower, $upper ) = @_;
    ( $y, $u, $nu, $lower, $upper ) = map { $R->($_) } ( $y, $u, $nu, $lower, $upper );
    $BAD->( 'y', 'must be finite' ) if !$FINITE->($y);
    _positive( 'u', $u );
    _check_dof($nu);
    _limits( $lower, $upper );
    return $VALUE->(
        $R->(
            _cdf( $R->( ( $lower - $y ) / $u ), $nu ) + _cdf( $R->( -( $upper - $y ) / $u ), $nu )
        )
    );
}

sub _upper_root {
    my ( $lower, $upper, $u, $p ) = @_;
    my $lo = $R->( ( $lower + $upper ) * 0.5 );
    my $hi = $R->( $upper + $R->( 50 * $u ) );
    for ( 1 .. 400 ) {
        my $mid = $R->( ( $lo + $hi ) * 0.5 );
        last if $mid <= $lo || $mid >= $hi;
        if   ( conformity_probability( $mid, $u, $INF, $lower, $upper ) >= $p ) { $lo = $mid }
        else                                                                    { $hi = $mid }
    }
    return $lo;
}

sub acceptance_limits {
    my ( $lower, $upper, $u, $p ) = @_;
    ( $lower, $upper, $u, $p ) = map { $R->($_) } ( $lower, $upper, $u, $p );
    _limits( $lower, $upper );
    _positive( 'u', $u );
    _check_probability( 'min_probability', $p );
    my $z = Math::RiceMath::Gum::Normal::normal_quantile($p);
    return ( -$INF, $INF ) if !$FINITE->($lower) && !$FINITE->($upper);
    return ( -$INF, $VALUE->( $upper - $R->( $z * $u ) ) ) if !$FINITE->($lower);
    return ( $VALUE->( $lower + $R->( $z * $u ) ), $INF )  if !$FINITE->($upper);
    my $mid = $R->( ( $lower + $upper ) * 0.5 );
    Math::RiceMath::Gum::Error::NoValue->throw('no measured value reaches the minimum probability')
        if conformity_probability( $mid, $u, $INF, $lower, $upper ) < $p;
    my $a_upper = _upper_root( $lower, $upper, $u, $p );
    return ( $R->( $R->( $lower + $upper ) - $a_upper ), $a_upper );
}

sub guard_band_simple {
    my ( $expanded_uncertainty, $multiplier ) = @_;
    ( $expanded_uncertainty, $multiplier )
        = map { $R->($_) } ( $expanded_uncertainty, $multiplier );
    $BAD->( 'expanded_uncertainty', 'must be finite and at least 0' )
        if !$FINITE->($expanded_uncertainty) || $expanded_uncertainty < 0;
    $BAD->( 'multiplier', 'must be finite' ) if !$FINITE->($multiplier);
    return $VALUE->( $multiplier * $expanded_uncertainty );
}

sub acceptance_limits_guarded {
    my ( $lower, $upper, $w ) = @_;
    ( $lower, $upper, $w ) = map { $R->($_) } ( $lower, $upper, $w );
    _limits( $lower, $upper );
    $BAD->( 'w', 'must be finite' ) if !$FINITE->($w);
    my ( $a_lower, $a_upper ) = ( $R->( $lower + $w ), $R->( $upper - $w ) );
    $BAD->( 'w', 'the guard band leaves no acceptance interval' ) if $a_lower > $a_upper;
    return ( $a_lower, $a_upper );
}

# Returns ( decision, probability ); decision is 'accept' or 'reject'.
# rule: 0 simple acceptance, 1 guard band (parameter w), 2 minimum probability (parameter p).
sub conformity_decision {    ## no critic (Subroutines::ProhibitManyArgs) -- C signature
    my ( $y, $u, $lower, $upper, $rule, $parameter ) = @_;
    ( $y, $u, $lower, $upper, $parameter )
        = map { $R->($_) } ( $y, $u, $lower, $upper, $parameter );
    my $probability = conformity_probability( $y, $u, $INF, $lower, $upper );
    my $accept;
    if    ( $rule == 0 ) { $accept = $lower <= $y && $y <= $upper }
    elsif ( $rule == 1 ) {
        $BAD->( 'w', 'must be finite' ) if !$FINITE->($parameter);
        $accept = $R->( $lower + $parameter ) <= $y && $y <= $R->( $upper - $parameter );
    }
    elsif ( $rule == 2 ) {
        _check_probability( 'p', $parameter );
        $accept = $probability >= $parameter;
    }
    else { $BAD->( 'rule', 'must be 0, 1 or 2' ) }
    return ( $accept ? 'accept' : 'reject', $probability );
}

sub _finite_limits {
    my ( $lower, $upper ) = @_;
    $BAD->( 'lower', 'limits must be finite and lower below upper' )
        if !$FINITE->($lower) || !$FINITE->($upper) || $lower >= $upper;
    return;
}

sub measurement_capability_index {
    my ( $lower, $upper, $u ) = @_;
    ( $lower, $upper, $u ) = map { $R->($_) } ( $lower, $upper, $u );
    _finite_limits( $lower, $upper );
    _positive( 'u', $u );
    return $VALUE->( $R->( $upper - $lower ) / $R->( 4 * $u ) );
}

sub test_uncertainty_ratio {
    my ( $lower, $upper, $expanded_uncertainty ) = @_;
    ( $lower, $upper, $expanded_uncertainty )
        = map { $R->($_) } ( $lower, $upper, $expanded_uncertainty );
    _finite_limits( $lower, $upper );
    _positive( 'expanded_uncertainty', $expanded_uncertainty );
    return $VALUE->( $R->( $upper - $lower ) / $R->( 2 * $expanded_uncertainty ) );
}

sub _tail {
    my ($x) = @_;
    my $v = eval { Math::RiceMath::Gum::Normal::normal_cdf($x) };
    return defined $v ? $v : 0;
}

sub _rejected {
    my ( $eta, $a_lower, $a_upper, $u_m ) = @_;
    return $R->( _tail( $R->( ( $a_lower - $eta ) / $u_m ) )
            + _tail( $R->( -( $a_upper - $eta ) / $u_m ) ) );
}

sub _accepted {
    my ( $eta, $a_lower, $a_upper, $u_m ) = @_;
    my $p = eval {
        _between( $R->( ( $a_lower - $eta ) / $u_m ), $R->( ( $a_upper - $eta ) / $u_m ), $INF );
    };
    return defined $p ? $p : 0;
}

sub _panels {
    my ( $from, $to, $h, $g0, $f ) = @_;
    return 0 if $to <= $from;
    my $count = POSIX::ceil( ( $to - $from ) / $h );
    Math::RiceMath::Gum::Error::NoValue->throw(
        'the risk integral needs too many panels (u_m is too small for u0)')
        if $count > $MAX_PANELS;
    my $n     = $count > 1 ? $count : 1;
    my $width = ( $to - $from ) / $n;
    my $half  = $width * 0.5;
    my $total = 0;

    for my $k ( 0 .. $n - 1 ) {
        my $centre = $from + ( $k + 0.5 ) * $width;
        my $sum    = 0;
        for my $i ( 0 .. $#GL_NODES ) {
            my $d = $half * $GL_NODES[$i];
            my ( $p, $m ) = ( $centre + $d, $centre - $d );
            $sum += $GL_WEIGHTS[$i] * ( $g0->($p) * $f->($p) + $g0->($m) * $f->($m) );
        }
        $total += $sum * $half;
    }
    return $total;
}

sub _risk {    ## no critic (Subroutines::ProhibitManyArgs) -- Rust signature
    my ( $inside, $y0, $u0, $lower, $upper, $a_lower, $a_upper, $u_m ) = @_;
    ( $y0, $u0, $lower, $upper, $a_lower, $a_upper, $u_m )
        = map { $R->($_) } ( $y0, $u0, $lower, $upper, $a_lower, $a_upper, $u_m );
    $BAD->( 'y0', 'must be finite' ) if !$FINITE->($y0);
    _positive( 'u0', $u0 );
    _limits( $lower, $upper );
    $BAD->( 'a_lower', 'limits must not be NaN and a_lower must not exceed a_upper' )
        if $a_lower != $a_lower || $a_upper != $a_upper || $a_lower > $a_upper;
    _positive( 'u_m', $u_m );
    my $norm = 1 / ( $u0 * sqrt( 2 * 3.14159265358979323846 ) );
    my $g0
        = sub { my ($t) = @_; my $z = ( $t - $y0 ) / $u0; return $norm * exp( -( $z * $z ) * 0.5 ) };
    my $h    = $u0 < $u_m ? $u0 : $u_m;
    my $span = 10 * $u0;
    my ( $r_lo, $r_hi ) = ( $y0 - $span, $y0 + $span );
    my $total;

    if ($inside) {
        my $f = sub { _rejected( $_[0], $a_lower, $a_upper, $u_m ) };
        $total = _panels( $lower > $r_lo ? $lower : $r_lo, $upper < $r_hi ? $upper : $r_hi, $h, $g0,
            $f );
    }
    else {
        my $f = sub { _accepted( $_[0], $a_lower, $a_upper, $u_m ) };
        $total = _panels( $r_lo, $lower < $r_hi ? $lower : $r_hi, $h, $g0, $f )
            + _panels( $upper > $r_lo ? $upper : $r_lo, $r_hi, $h, $g0, $f );
    }
    return $VALUE->($total);
}

sub consumer_risk {
    my @args = @_;
    return _risk( 0, @args );
}

sub producer_risk {
    my @args = @_;
    return _risk( 1, @args );
}

1;

__END__

=head1 NAME

Math::RiceMath::Gum::Conformity - conformity assessment, guard bands and risks See L<Math::RiceMath::Gum>.

=cut
