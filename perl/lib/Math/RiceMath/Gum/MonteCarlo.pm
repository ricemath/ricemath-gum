package Math::RiceMath::Gum::MonteCarlo;
use strict;
use warnings;
use Math::RiceMath::Gum::Sampling;
use Math::RiceMath::Gum::Summary;
my $F_SAMPLE     = Math::RiceMath::Gum::Sampling->can('sample');
my $F_MC_SUMMARY = Math::RiceMath::Gum::Summary->can('mc_summary');
our $VERSION = '0.1.0';
my $PROB = Math::RiceMath::Gum::Summary->can('_prob');
my ( $R, $BAD, $VAL, $LEN, $ALL, $EPS )
    = map { Math::RiceMath::Gum::Combine->can($_) }
    qw(_round _bad _value _check_len _all_finite _epsilon);

sub _check {
    my ( $inputs, $p, $x ) = @_;
    $BAD->( 'inputs', 'must not be empty' ) if !@{$inputs};
    $LEN->( 'x', $x, scalar @{$inputs} );
    $PROB->($p);
    return;
}

sub _trials {
    my ( $model, $inputs, $rng, $x, $values ) = @_;
    for my $y ( @{$values} ) {
        for my $i ( 0 .. $#{$inputs} ) { $x->[$i] = $F_SAMPLE->( $inputs->[$i], $rng ) }
        $y = $VAL->( $model->eval($x) );
    }
    return;
}

sub monte_carlo_fixed {    ## no critic (Subroutines::ProhibitManyArgs) -- Rust signature
    my ( $model, $inputs, $rng, $p, $x, $values ) = @_;
    _check( $inputs, $p, $x );
    _trials( $model, $inputs, $rng, $x, $values );
    return $F_MC_SUMMARY->( $values, $p );
}

sub _cholesky {
    my ( $v, $n, $l ) = @_;
    my $top = 0;
    for ( 0 .. $n - 1 ) { $top = $v->[ $_ * $n + $_ ] if $v->[ $_ * $n + $_ ] > $top }
    my $tol = $R->( $R->( $R->($n) * $EPS->() ) * $top );
    for my $j ( 0 .. $n - 1 ) {
        my $pivot = $v->[ $j * $n + $j ];
        for my $k ( 0 .. $j - 1 ) {
            $pivot = $R->( $pivot - $R->( $l->[ $j * $n + $k ] * $l->[ $j * $n + $k ] ) );
        }
        Math::RiceMath::Gum::Error::NoValue->throw('covariance is not positive semidefinite')
            if $pivot < -$tol;
        my $zero = $pivot <= $tol;
        my $root = $zero ? 0 : $R->( sqrt($pivot) );
        $l->[ $j * $n + $j ] = $root;
        for my $i ( $j + 1 .. $n - 1 ) {
            my $s = $v->[ $i * $n + $j ];
            for my $k ( 0 .. $j - 1 ) {
                $s = $R->( $s - $R->( $l->[ $i * $n + $k ] * $l->[ $j * $n + $k ] ) );
            }
            $l->[ $i * $n + $j ] = $zero ? 0 : $R->( $s / $root );
        }
        for my $i ( 0 .. $j - 1 ) { $l->[ $i * $n + $j ] = 0 }
    }
    return;
}

sub monte_carlo_fixed_correlated {    ## no critic (Subroutines::ProhibitManyArgs) -- Rust signature
    my ( $model, $mean, $v, $rng, $p, $work, $values ) = @_;
    $BAD->( 'mean', 'must not be empty' ) if !@{$mean};
    $ALL->( 'mean', $mean );
    my $n = @{$mean};
    $LEN->( 'v', $v, $n * $n );
    $ALL->( 'v', $v );
    for my $i ( 0 .. $n - 1 ) {
        for my $j ( 0 .. $i - 1 ) {
            $BAD->( 'v', 'must be symmetric' )
                if pack( 'd', $v->[ $i * $n + $j ] ) ne pack( 'd', $v->[ $j * $n + $i ] );
        }
    }
    $BAD->( 'v', 'negative diagonal' ) if grep { $v->[ $_ * $n + $_ ] < 0 } 0 .. $n - 1;
    $PROB->($p);
    $BAD->( 'work', 'too short' ) if @{$work} < $n * $n + 2 * $n;
    _cholesky( $v, $n, $work );
    my $unit = Math::RiceMath::Gum::Distribution->new(
        kind               => 'normal',
        mean               => 0,
        standard_deviation => 1
    );
    for my $y ( @{$values} ) {
        my @z = map { $F_SAMPLE->( $unit, $rng ) } 1 .. $n;
        my @x;
        for my $i ( 0 .. $n - 1 ) {
            my $s = $mean->[$i];
            for my $j ( 0 .. $i ) { $s = $R->( $s + $R->( $work->[ $i * $n + $j ] * $z[$j] ) ) }
            $x[$i] = $s;
        }
        @{$work}[ $n * $n .. $n * $n + 2 * $n - 1 ] = ( @z, @x );
        $y = $VAL->( $model->eval( \@x ) );
    }
    return $F_MC_SUMMARY->( $values, $p );
}

sub _full {
    return Math::RiceMath::Gum::Error::NoConvergence->throw('buffer cannot hold another batch');
}

sub _sum {
    my ($v) = @_;
    return Math::RiceMath::Gum::Summary->can('_sum')->($v)
        if $Math::RiceMath::Gum::Combine::PRECISION == 32;
    my ( $s, $c ) = ( 0, 0 );
    for my $a ( @{$v} ) {
        my $next = $s + $a;
        $c += abs($s) >= abs($a) ? ( $s - $next ) + $a : ( $a - $next ) + $s;
        $s = $next;
    }
    return $s + $c;
}

sub _tolerance {
    my ( $v, $digits ) = @_;
    my $sum = \&_sum;
    my $n   = @{$v};
    $BAD->( 'values', 'too many values' ) if $n > 4_294_967_295;
    my $mean = $VAL->( $R->( $sum->($v) / $R->($n) ) );
    my $sq   = $sum->( [ map { $R->( $R->( $_ - $mean ) * $R->( $_ - $mean ) ) } @{$v} ] );
    my $u    = $VAL->( sqrt( $R->( $sq / $R->( $n - 1 ) ) ) );
    return 0 if $u <= 0;
    my $e = 0;
    $e-- while 10**$e > $u;
    $e++ while 10**( $e + 1 ) <= $u;
    return $R->( 0.5 * 10**( $e - $digits + 1 ) );
}

sub monte_carlo_adaptive {    ## no critic (Subroutines::ProhibitManyArgs) -- Rust signature
    my ( $model, $inputs, $rng, $p, $digits, $x, $values ) = @_;
    _check( $inputs, $p, $x );
    $BAD->( 'significant_digits', 'must be from 1 to 15' ) if $digits < 1 || $digits > 15;
    my $m = 10_000;
    while ( $R->( $R->($m) * $R->( 1 - $p ) ) < 100 ) {
        $m += 10_000;
        _full() if $m > 4_294_967_295 || $m > @{$values};
    }
    return _adaptive_loop( $model, $inputs, $rng, $p, $digits, $x, $values, $m );
}

sub _adaptive_loop {    ## no critic (Subroutines::ProhibitManyArgs) -- adaptive state
    my ( $model, $inputs, $rng, $p, $digits, $x, $values, $m ) = @_;
    my ( @means, @sq );
    @means = (0) x 4;
    @sq    = (0) x 4;
    my ( $h, $end ) = ( 0, 0 );
    while (1) {
        my $next = $end + $m;
        _full() if $next > @{$values};
        my @batch = (0) x $m;
        _trials( $model, $inputs, $rng, $x, \@batch );
        my $s = $F_MC_SUMMARY->( \@batch, $p );
        @{$values}[ $end .. $next - 1 ] = @batch;
        $h++;
        my @stats = @{$s}{qw(mean standard_uncertainty symmetric_low symmetric_high)};

        for my $i ( 0 .. 3 ) {
            my $d = $R->( $stats[$i] - $means[$i] );
            $means[$i] = $R->( $means[$i] + $R->( $d / $R->($h) ) );
            $sq[$i]    = $R->( $sq[$i] + $R->( $d * $R->( $stats[$i] - $means[$i] ) ) );
        }
        $end = $next;
        next if $h < 2;
        my @all   = @{$values}[ 0 .. $end - 1 ];
        my $delta = _tolerance( \@all, $digits );
        my $div   = $R->( $R->( $h - 1 ) * $R->($h) );
        next if grep { $R->( 2 * $R->( sqrt( $R->( $_ / $div ) ) ) ) > $delta } @sq;
        my $summary = $F_MC_SUMMARY->( \@all, $p );
        @{$values}[ 0 .. $end - 1 ] = @all;
        return Math::RiceMath::Gum::MonteCarlo::McResult->new(
            summary             => $summary,
            trials              => $end,
            batches             => $h,
            numerical_tolerance => $delta
        );
    }
    return;
}

package Math::RiceMath::Gum::MonteCarlo::McResult;    ## no critic (Modules::ProhibitMultiplePackages) -- one file per Rust module
sub new { my ( $class, %arg ) = @_; return bless {%arg}, $class }
1;
__END__

=head1 NAME

Math::RiceMath::Gum::MonteCarlo - fixed and adaptive propagation of distributions

=head1 DESCRIPTION

See L<Math::RiceMath::Gum> for signatures. C<McResult-E<gt>new(%fields)> stores
C<summary>, C<trials>, C<batches> and C<numerical_tolerance> in a hash.
The caller supplies the random source and mutable buffers; summaries sort values.

=cut
