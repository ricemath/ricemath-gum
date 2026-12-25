package Math::RiceMath::Gum::Comparison;
use strict;
use warnings;
use POSIX qw(erfc lgamma);
use Math::RiceMath::Gum::Combine;
use Exporter 'import';
our @EXPORT_OK = qw(
    en_number zeta_score z_score z_prime_score score_class degree_of_equivalence
    pairwise_degree_of_equivalence degree_of_equivalence_to_weighted_mean
    consistency_chi_square consensus_dersimonian_laird consensus_mandel_paule
);
our $VERSION = 'v0.1.2';
my ( $R, $BAD, $VALUE, $FINITE, $ALL_FINITE )
    = map { Math::RiceMath::Gum::Combine->can($_) } qw(_round _bad _value _finite _all_finite);
my $INF           = 9**9**9;
my $BRACKET_STEPS = 2000;
my $BISECT_STEPS  = 4000;

sub _finite_arg {
    my ( $name, $v ) = @_;
    $BAD->( $name, 'must be finite' ) if !$FINITE->($v);
    return;
}

sub _non_negative {
    my ( $name, $v ) = @_;
    $BAD->( $name, 'must be finite and at least 0' ) if !$FINITE->($v) || $v < 0;
    return;
}

sub _positive {
    my ( $name, $v ) = @_;
    $BAD->( $name, 'must be finite and greater than 0' ) if !$FINITE->($v) || $v <= 0;
    return;
}

sub _rss {
    my ( $p0, $p1 ) = @_;
    my ( $a,  $b )  = ( abs $p0, abs $p1 );
    my $m = $a > $b ? $a : $b;
    return 0 if $m == 0;
    my ( $p, $q ) = ( $R->( $a / $m ), $R->( $b / $m ) );
    return $R->( $m * $R->( sqrt $R->( $R->( $p * $p ) + $R->( $q * $q ) ) ) );
}

sub _ratio {
    my ( $num, $den ) = @_;
    Math::RiceMath::Gum::Error::NoValue->throw('the denominator of the score is 0') if $den == 0;
    return $VALUE->( $R->( $num / $den ) );
}

sub en_number {
    my ( $x, $eux, $xr, $eur ) = @_;
    ( $x, $eux, $xr, $eur ) = map { $R->($_) } ( $x, $eux, $xr, $eur );
    _finite_arg( 'x', $x );
    _non_negative( 'expanded_u_x', $eux );
    _finite_arg( 'x_ref', $xr );
    _non_negative( 'expanded_u_ref', $eur );
    return _ratio( $R->( $x - $xr ), _rss( $eux, $eur ) );
}

sub zeta_score {
    my ( $x, $ux, $xr, $ur ) = @_;
    ( $x, $ux, $xr, $ur ) = map { $R->($_) } ( $x, $ux, $xr, $ur );
    _finite_arg( 'x', $x );
    _non_negative( 'u_x', $ux );
    _finite_arg( 'x_ref', $xr );
    _non_negative( 'u_ref', $ur );
    return _ratio( $R->( $x - $xr ), _rss( $ux, $ur ) );
}

sub z_score {
    my ( $x, $assigned, $sigma ) = @_;
    ( $x, $assigned, $sigma ) = map { $R->($_) } ( $x, $assigned, $sigma );
    _finite_arg( 'x',        $x );
    _finite_arg( 'assigned', $assigned );
    _positive( 'sigma_pt', $sigma );
    return _ratio( $R->( $x - $assigned ), $sigma );
}

sub z_prime_score {
    my ( $x, $assigned, $sigma, $ua ) = @_;
    ( $x, $assigned, $sigma, $ua ) = map { $R->($_) } ( $x, $assigned, $sigma, $ua );
    _finite_arg( 'x',        $x );
    _finite_arg( 'assigned', $assigned );
    _positive( 'sigma_pt', $sigma );
    _non_negative( 'u_assigned', $ua );
    return _ratio( $R->( $x - $assigned ), _rss( $sigma, $ua ) );
}

# kind: 0 En, 1 zeta, 2 z, 3 z prime. Class: 0 satisfactory, 1 questionable, 2 unsatisfactory.
sub score_class {
    my ( $score, $kind ) = @_;
    $score = $R->($score);
    _finite_arg( 'score', $score );
    $BAD->( 'kind', 'must be 0, 1, 2 or 3' )
        if $kind != 0 && $kind != 1 && $kind != 2 && $kind != 3;
    my $a = abs $score;
    my ( $first, $limit ) = $kind == 0 ? ( 1, 1 ) : ( 2, 3 );
    return $a <= $first ? 0 : $a <= $limit ? 1 : 2;
}

sub degree_of_equivalence {
    my ( $x, $ux, $xr, $ur, $cov ) = @_;
    ( $x, $ux, $xr, $ur, $cov ) = map { $R->($_) } ( $x, $ux, $xr, $ur, $cov );
    _finite_arg( 'x', $x );
    _non_negative( 'u_x', $ux );
    _finite_arg( 'x_ref', $xr );
    _non_negative( 'u_ref', $ur );
    _finite_arg( 'covariance', $cov );
    my $var = $R->( $R->( $R->( $ux * $ux ) + $R->( $ur * $ur ) ) - $R->( 2 * $cov ) );
    Math::RiceMath::Gum::Error::NoValue->throw('the variance of the difference is negative')
        if $var < 0;
    my $u_d = $VALUE->( sqrt $var );
    return ( $VALUE->( $R->( $x - $xr ) ), $u_d, $VALUE->( $R->( 2 * $u_d ) ) );
}

sub pairwise_degree_of_equivalence {
    my ( $xi, $ui, $xj, $uj ) = @_;
    return degree_of_equivalence( $xi, $ui, $xj, $uj, 0 );
}

sub _check_lists {
    my ( $values, $unc ) = @_;
    $BAD->( 'values', 'must hold at least two values' ) if @{$values} < 2;
    $ALL_FINITE->( 'values', $values );
    $BAD->( 'uncertainties', 'has the wrong length' ) if @{$unc} != @{$values};
    for my $u ( @{$unc} ) {
        $BAD->( 'uncertainties', 'each value must be finite and greater than 0' )
            if !$FINITE->($u) || $u <= 0;
    }
    return;
}

sub _weighted {
    my ( $v, $u, $tau2 ) = @_;
    my ( $sw, $swx ) = ( 0, 0 );
    for my $k ( 0 .. $#{$v} ) {
        my $w = $R->( 1 / $R->( $R->( $u->[$k] * $u->[$k] ) + $tau2 ) );
        $sw  = $R->( $sw + $w );
        $swx = $R->( $swx + $R->( $w * $v->[$k] ) );
    }
    return ( $R->( $swx / $sw ), $sw );
}

sub _chi_sum {
    my ( $v, $u, $tau2, $m ) = @_;
    my $s = 0;
    for my $k ( 0 .. $#{$v} ) {
        my $d = $R->( $v->[$k] - $m );
        $s = $R->( $s + $R->( $R->( $d * $d ) / $R->( $R->( $u->[$k] * $u->[$k] ) + $tau2 ) ) );
    }
    return $s;
}

sub degree_of_equivalence_to_weighted_mean {
    my ( $values, $unc, $i ) = @_;
    $values = [ map { $R->($_) } @{$values} ];
    $unc    = [ map { $R->($_) } @{$unc} ];
    _check_lists( $values, $unc );
    $BAD->( 'i', 'must be less than the number of values' ) if $i < 0 || $i >= @{$values};
    my ( $x_ref, $sw ) = _weighted( $values, $unc, 0 );
    my $var = $R->( $R->( $unc->[$i] * $unc->[$i] ) - $R->( 1 / $sw ) );
    Math::RiceMath::Gum::Error::NoValue->throw('the variance of the difference is not positive')
        if $var != $var || $var < 0;
    my $u_d = $VALUE->( sqrt $var );
    return ( $VALUE->( $R->( $values->[$i] - $x_ref ) ), $u_d, $VALUE->( $R->( 2 * $u_d ) ) );
}

sub _chi_square_upper {
    my ( $chi2, $dof ) = @_;
    return 1 if $chi2 <= 0;
    my $h    = $chi2 * 0.5;
    my $ln_h = log $h;
    my $sum  = 0;
    if ( $dof % 2 == 0 ) {
        $sum += exp( -$h + $_ * $ln_h - lgamma( $_ + 1 ) ) for 0 .. $dof / 2 - 1;
    }
    else {
        $sum += exp( -$h + ( $_ - 0.5 ) * $ln_h - lgamma( $_ + 0.5 ) ) for 1 .. ( $dof - 1 ) / 2;
        $sum += erfc( sqrt $h );
    }
    return $R->( $sum > 1 ? 1 : $sum );
}

sub consistency_chi_square {
    my ( $values, $unc ) = @_;
    $values = [ map { $R->($_) } @{$values} ];
    $unc    = [ map { $R->($_) } @{$unc} ];
    _check_lists( $values, $unc );
    my ($m)  = _weighted( $values, $unc, 0 );
    my $chi2 = $VALUE->( _chi_sum( $values, $unc, 0, $m ) );
    my $dof  = @{$values} - 1;
    return ( $chi2, $dof, _chi_square_upper( $chi2, $dof ) );
}

sub _consensus_from {
    my ( $values, $unc, $tau2 ) = @_;
    my ( $m, $sw ) = _weighted( $values, $unc, $tau2 );
    return ( $VALUE->($m), $VALUE->( sqrt $R->( 1 / $sw ) ), $tau2 );
}

sub consensus_dersimonian_laird {
    my ( $values, $unc ) = @_;
    $values = [ map { $R->($_) } @{$values} ];
    $unc    = [ map { $R->($_) } @{$unc} ];
    _check_lists( $values, $unc );
    my ( $m, $s1 ) = _weighted( $values, $unc, 0 );
    my $q  = _chi_sum( $values, $unc, 0, $m );
    my $s2 = 0;
    for my $u ( @{$unc} ) {
        my $w = $R->( 1 / $R->( $u * $u ) );
        $s2 = $R->( $s2 + $R->( $w * $w ) );
    }
    my $dof  = @{$values} - 1;
    my $tau2 = $VALUE->( $R->( $R->( $q - $dof ) / $R->( $s1 - $R->( $s2 / $s1 ) ) ) );
    $tau2 = 0 if $tau2 < 0;
    return _consensus_from( $values, $unc, $tau2 );
}

sub _mp_f {
    my ( $values, $unc, $tau2, $dof ) = @_;
    my ($m) = _weighted( $values, $unc, $tau2 );
    return $R->( _chi_sum( $values, $unc, $tau2, $m ) - $dof );
}

sub consensus_mandel_paule {
    my ( $values, $unc ) = @_;
    $values = [ map { $R->($_) } @{$values} ];
    $unc    = [ map { $R->($_) } @{$unc} ];
    _check_lists( $values, $unc );
    my $dof = @{$values} - 1;
    return _consensus_from( $values, $unc, 0 ) if _mp_f( $values, $unc, 0, $dof ) <= 0;
    my ( $lo, $hi ) = ( 0, 1 );
    my ( $min, $max ) = ( $INF, -$INF );

    for my $v ( @{$values} ) {
        $min = $v if $v < $min;
        $max = $v if $v > $max;
    }
    my $spread = $R->( $max - $min );
    $hi = $R->( $spread * $spread ) if $spread > 0;
    my $bracketed = 0;
    for ( 1 .. $BRACKET_STEPS ) {
        if ( _mp_f( $values, $unc, $hi, $dof ) <= 0 ) { $bracketed = 1; last }
        $lo = $hi;
        $hi = $R->( $hi * 2 );
        last if !$FINITE->($hi);
    }
    Math::RiceMath::Gum::Error::NoConvergence->throw('no bracket of the Mandel-Paule root')
        if !$bracketed;
    for ( 1 .. $BISECT_STEPS ) {
        my $mid = $R->( $lo + $R->( $R->( $hi - $lo ) * 0.5 ) );
        last if $mid <= $lo || $mid >= $hi;
        if   ( _mp_f( $values, $unc, $mid, $dof ) > 0 ) { $lo = $mid }
        else                                            { $hi = $mid }
    }
    return _consensus_from( $values, $unc, $R->( $lo + $R->( $R->( $hi - $lo ) * 0.5 ) ) );
}

1;

__END__

=head1 NAME

Math::RiceMath::Gum::Comparison - conformity comparison scores and consensus values See L<Math::RiceMath::Gum>.

=cut
