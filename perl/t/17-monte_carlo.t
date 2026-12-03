package main;
use strict;
use warnings;
use Test2::V0;
use Carp    qw(croak);
use FindBin qw($Bin);
use lib "$FindBin::Bin/../lib", "$FindBin::Bin/lib";
use Fixture qw(read_rows num check_error check_value);
use Math::RiceMath::Gum
    qw(monte_carlo_fixed monte_carlo_fixed_correlated monte_carlo_adaptive effective_degrees_of_freedom type_b_degrees_of_freedom type_b_rectangular type_b_triangular type_b_arcsine type_b_trapezoidal type_b_curvilinear_trapezoidal uncertainty_budget uncertainty_contributions contribution_shares relative_uncertainty_power_model);
my $R = Math::RiceMath::Gum::Combine->can('_round');
my ( %CACHE, $EPS );
my %FIELD = (
    u          => 'standard_uncertainty',
    sym_low    => 'symmetric_low',
    sym_high   => 'symmetric_high',
    short_low  => 'shortest_low',
    short_high => 'shortest_high',
    low        => 'symmetric_low',
    high       => 'symmetric_high',
    uc         => 'combined_standard_uncertainty',
    nu_eff     => 'effective_degrees_of_freedom',
    k          => 'coverage_factor',
    U          => 'expanded_uncertainty'
);

sub nums {
    my ($s) = @_;
    return [ map { $R->( num($_) ) } grep { $_ ne q{-} } split /,/x, $s ];
}

sub rng {
    my ($state) = @_;
    my ( $inc, $mul1, $mul2 )
        = map { unpack( 'Q>', pack( 'H*', $_ ) ) }
        qw(9E3779B97F4A7C15 BF58476D1CE4E5B9 94D049BB133111EB);
    return Math::RiceMath::Gum::RandomSource->new(
        next_u64 => sub {
            { use integer; $state += $inc; }
            my $z = $state ^ ( $state >> 30 );
            { use integer; $z *= $mul1; }
            $z ^= $z >> 27;
            { use integer; $z *= $mul2; }
            return $z ^ ( $z >> 31 );
        }
    );
}
my %MODELS = (
    first     => sub { $_[0] },
    square    => sub { $_[0] * $_[0] },
    product2  => sub { $_[0] * $_[1] },
    linear    => sub { $_[0] + 2 * $_[1] - 3 * $_[2] },
    product   => sub { $_[0] * $_[1] / $_[2] },
    power     => sub { $_[0]->powi(2) * $_[1]->sqrt / $_[2]->powi(3) },
    decay     => sub { $_[0] * ( -( $_[1] * $_[2] ) )->exp },
    trig      => sub { $_[0] * $_[1]->sin + ( $_[0] * $_[1] )->cos },
    log_ratio => sub { $_[2] * ( $_[0] / $_[1] )->ln },
    gauge     => sub { ( $_[0] * ( 1 + $_[1] * $_[2] ) + $_[3] ) / ( 1 + $_[4] * $_[2] ) }
);

sub model {
    my ($name) = @_;
    return Math::RiceMath::Gum::Model->new( 'eval' => sub { $MODELS{$name}->( @{ $_[0] } ) } );
}

sub mc {
    my ( $f, $a ) = @_;
    my @v     = split m{/}x, $f->{variant};
    my $field = pop @v;
    my $key   = join q{/}, $f->{function}, @v, $f->{args};
    croak $CACHE{$key} if exists $CACHE{$key} && ref( $CACHE{$key} ) !~ /McSummary$/x;
    if ( !exists $CACHE{$key} ) {
        my %fields = (
            normal      => [qw(mean standard_deviation)],
            rectangular => [qw(lower upper)],
            triangular  => [qw(lower mode upper)],
            arcsine     => [qw(lower upper)],
            student_t   => [qw(mean scale degrees_of_freedom)]
        );
        my @args = @{$a};
        my @d;
        for my $kind ( split /[.]/x, $v[1] ) {
            my %d;
            @d{ @{ $fields{$kind} } } = splice @args, 0, scalar @{ $fields{$kind} };
            push @d, Math::RiceMath::Gum::Distribution->new( kind => $kind, %d );
        }
        my $adaptive = $f->{function} eq 'monte_carlo_adaptive';
        my $size     = $adaptive ? 400_000 : substr $v[3], 1;
        my @y        = (0) x $size;
        my @x        = (0) x $f->{n};
        my @call     = ( model( $v[0] ), \@d, rng( substr $v[2], 1 ), $a->[-1] );
        $CACHE{$key} = eval {
            $adaptive
                ? monte_carlo_adaptive( @call, substr( $v[3], 1 ), \@x, \@y )->{summary}
                : monte_carlo_fixed( @call, \@x, \@y );
        };
        if ($@) { $CACHE{$key} = $@; croak $CACHE{$key} }
    }
    return $CACHE{$key}{ $FIELD{$field} // $field };
}

sub main_row {
    my ($f) = @_;
    my $a   = nums( $f->{args} );
    my $n   = $f->{n};
    my $fn  = Math::RiceMath::Gum->can( $f->{function} );
    return mc( $f, $a ) if $f->{function} =~ /^monte_carlo/x;
    return $fn->( [ splice @{$a}, 0, $n ], [ splice @{$a}, 0, $n ], $a )
        if $f->{function} eq 'effective_degrees_of_freedom';
    return $fn->( @{$a} ) if $f->{function} eq 'type_b_degrees_of_freedom';
    my ( $m, $corr, $field ) = split m{/}x, $f->{variant};
    my ( $x, $u, $nu ) = map { [ splice @{$a}, 0, $n ] } 1 .. 3;
    my $p = pop @{$a};
    my $b = uncertainty_budget(
        model($m), $x, $u, $nu, $corr eq 'corr' ? $a : undef,
        $p,
        [ (0) x $n ],
        [ (0) x $n ]
    );
    return $b->{ $FIELD{$field} // $field };
}

sub extra_row {
    my ($f) = @_;
    my $fn = Math::RiceMath::Gum->can( $f->{function} );
    return [ $fn->( $R->( num( $f->{a} ) ), $R->( num( $f->{b} ) ) ) ]
        if $f->{function} =~ /^type_b_/x;
    my ( $c, $x, $u ) = map { nums( $f->{$_} ) } qw(c x u);
    my @out = (0) x $f->{outlen};
    return [ $fn->( $c, $x, $u ) ] if $f->{function} eq 'relative_uncertainty_power_model';
    return [ $fn->( $c, $u, \@out ), @out ];
}

sub correlated {
    my ($f) = @_;
    my $a   = nums( $f->{args} );
    my $n   = $f->{n};
    my ( $seed, $field ) = split m{/}x, $f->{x};
    my $key = join q{/}, $f->{args}, $seed, $field eq 'work';
    if ( !exists $CACHE{$key} ) {
        my ( $mean, $v, $c )
            = ( [ splice @{$a}, 0, $n ], [ splice @{$a}, 0, $n * $n ], [ splice @{$a}, 0, $n ] );
        my $m = Math::RiceMath::Gum::Model->new(
            eval => sub {
                my $s = 0;
                for my $i ( 0 .. $n - 1 ) { $s = $R->( $s + $R->( $c->[$i] * $_[0][$i] ) ) }
                return $s;
            }
        );
        $CACHE{$key} = monte_carlo_fixed_correlated(
            $m, $mean, $v, rng( substr $seed, 1 ),
            $a->[0],
            [ (0) x ( $n * $n + 2 * $n - ( $field eq 'work' ) ) ],
            [ (0) x 200_000 ]
        );
    }
    return $CACHE{$key}{ $FIELD{$field} // $field };
}

sub replay {
    my ( $rows, $code, $kind ) = @_;
    my @fail;
    for my $f ( @{$rows} ) {
        my $got = eval { $code->($f) };
        my $err = $@;
        my $why;
        if    ( $f->{error} ne q{-} ) { $why = check_error( $f->{error}, $err ) }
        elsif ( $err ne q{} )         { $why = "unexpected $err" }
        else                          { $why = compare( $f, $got, $kind ) }
        push @fail, "$f->{function} $f->{variant}: $why" if defined $why;
    }
    is( \@fail, [],
        "Given $kind fixture rows, when replayed, then values and error classes match" );
    return scalar @{$rows};
}

sub compare {
    my ( $f, $got, $kind ) = @_;
    my $why;
    return check_value( $f, $got, $EPS ) if $kind eq 'main';
    return abs( $got - num( $f->{o} ) ) <= $f->{k} * $f->{scale} ? undef : 'statistical bound'
        if $kind eq 'mc';
    {
        my @scale = map { num($_) } split /,/x, $f->{scale};
        for my $col (qw(o xref)) {
            my @want = map { num($_) } split /,/x,
                $f->{ $col eq 'xref' && !exists $f->{xref} ? 'x' : $col };
            for my $i ( 0 .. $#want ) {
                $why = "output $i: $got->[$i] versus $want[$i]"
                    if !( abs( $got->[$i] - $want[$i] ) <= $f->{k} * $EPS * $scale[$i] );
            }
        }
    }
    return $why;
}
my $total = 0;
for my $bits ( 64, 32 ) {
    local $Math::RiceMath::Gum::Combine::PRECISION = $bits;
    $EPS   = $bits == 64 ? 2**-52 : 2**-23;
    %CACHE = ();
    my $sfx    = $bits == 64 ? q{} : '_f32';
    my %wanted = map { $_ => 1 }
        qw(monte_carlo_fixed monte_carlo_adaptive effective_degrees_of_freedom type_b_degrees_of_freedom uncertainty_budget);
    my $rows = read_rows("$Bin/../../tests/fixtures/values$sfx.tsv");
    $total += replay( [ grep { $wanted{ $_->{function} } } @{$rows} ], \&main_row, 'main' );
    for my $file (qw(contributions type_b)) {
        $total += replay( read_rows("$Bin/../../tests/data/$file$sfx.tsv"), \&extra_row, 'extra' );
    }
    $total
        += replay( read_rows("$Bin/../../tests/data/mc_correlated$sfx.tsv"), \&correlated, 'mc' );
}
is( $total, 604, "all fixture rows replayed" );
diag("rows replayed: $total");
my $BAD = 'Math::RiceMath::Gum::Error::InvalidInput';
for my $name (
    qw(type_b_degrees_of_freedom type_b_rectangular type_b_triangular type_b_arcsine type_b_trapezoidal type_b_curvilinear_trapezoidal)
    )
{
    my $fn = Math::RiceMath::Gum->can($name);
    isa_ok( dies { $fn->( -1, 0 ) }, [$BAD], "$name: negative width or ratio" );
}
isa_ok(
    dies { effective_degrees_of_freedom( [0], [1], [1] ) },
    ['Math::RiceMath::Gum::Error::NoValue'],
    'Welch zero contributions'
);
isa_ok( dies { monte_carlo_fixed( model('first'), [], rng(1), 0.95, [], [] ) },
    [$BAD], 'fixed empty inputs' );
isa_ok( dies { monte_carlo_adaptive( model('first'), [ {} ], rng(1), 0.95, 0, [0], [] ) },
    [$BAD], 'adaptive invalid digits' );
isa_ok(
    dies {
        monte_carlo_fixed_correlated( model('first'), [0], [-1], rng(1), 0.95, [ 0, 0, 0 ], [] )
    },
    [$BAD],
    'correlated negative diagonal'
);
isa_ok( dies { uncertainty_budget( model('first'), [1], [-1], [1], undef, 0, [0], [0] ) },
    [$BAD], 'budget validates u before p' );
for my $name (qw(uncertainty_contributions contribution_shares)) {
    my $fn = Math::RiceMath::Gum->can($name);
    isa_ok( dies { $fn->( [], [], [] ) }, [$BAD], "$name: empty" );
}
isa_ok( dies { relative_uncertainty_power_model( [1], [0], [1] ) }, [$BAD], 'power zero input' );
done_testing;
1;
