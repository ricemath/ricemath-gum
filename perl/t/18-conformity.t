package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin qw($Bin);
use lib "$FindBin::Bin/../lib", "$FindBin::Bin/lib";
use Fixture             qw(read_rows num check_error);
use Math::RiceMath::Gum ();

my $repo = "$Bin/../..";
plan( skip_all => 'repository checkout required' ) if !-f "$repo/tests/data/conformity.tsv";

# Given the C header, when the exports are read, then each C function is exported.
sub check_exports {
    open my $fh, '<', "$repo/capi/include/ricemath_gum.h" or croak "header: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "header: $!";
    my %have = map { $_ => 1 } @Math::RiceMath::Gum::EXPORT_OK;

# Exceptions, each with a reason: error_kind and error_kind_name are C error codes; version is C version text;
# the three monte_carlo functions need a rng and model callback that docs/perl.md names as not offered.
    my %skip = map { $_ => 1 }
        qw(error_kind error_kind_name version monte_carlo_fixed monte_carlo_fixed_correlated monte_carlo_adaptive);
    my @missing;
    for my $name ( $text =~ /int32_t\s+rm_gum_([a-z0-9_]+)\(/gx ) {
        # The number forms of this language come with their own task.
        next if $name =~ /^(.*)_(?:ratio|i64)$/x && $have{$1};
        # The number forms of this language come with their own task.
        next if $name =~ /^(.*)_(?:ratio|i64)$/x && $have{$1};
        next if $name =~ /_f32$/x || $skip{$name};
        push @missing, $name if !$have{$name};
    }
    is( \@missing, [], 'every C function is in the Perl exports' )
        or diag("missing in perl/: @missing");
    return;
}

sub callfn {
    my ( $name, @args ) = @_;
    return Math::RiceMath::Gum->can($name)->(@args);
}

sub close_to {
    my ( $got, $want, $tol ) = @_;
    return 1 if $want != $want && $got != $got;
    return abs( $got - $want ) <= $tol * ( abs($want) > 1 ? abs($want) : 1 ) || $got == $want;
    return;
}

# conformity.tsv: fn, args, error, O, X, mode, tol f64, tol f32
sub check_conformity {
    my $rows
        = read_rows( "$repo/tests/data/conformity.tsv", [qw(fn args error o x mode tol tol32)] );
    my $bad = 0;
    for my $row ( @{$rows} ) {
        my $name = $row->{fn} eq 'decision' ? 'conformity_decision' : $row->{fn};
        my @args = map { num($_) } split q{ }, $row->{args};
        my @got  = eval { callfn( $name, @args ) };
        my $err  = $@;
        if ( $row->{error} ne q{-} ) {
            my $msg = check_error( $row->{error}, $err );
            ok( !defined $msg, "$name error $row->{error}" ) or diag($msg);
            next;
        }
        my @want = split /,/x, $row->{o};
        if ( $name eq 'conformity_decision' ) {
            my $code = shift @want;
            $bad++ if $got[0] ne ( $code eq 'A' ? 'accept' : 'reject' );
            shift @got;
        }
        $bad++ if @got != @want;
        for my $k ( 0 .. $#want ) {
            $bad++ if !close_to( $got[$k], num( $want[$k] ), $row->{tol} );
        }
    }
    is( $bad, 0, 'conformity rows agree with the reference' );
    return;
}

# comparison.tsv: function, variant, p, q, i, error, o
sub check_comparison {
    my $rows = read_rows("$repo/tests/data/comparison.tsv");
    my @kind = qw(En Zeta Z ZPrime);
    my $bad  = 0;
    for my $row ( @{$rows} ) {
        my $name = $row->{function};
        my @p    = map                          { num($_) } split /,/x, $row->{p};
        my @q    = $row->{q} eq q{-} ? () : map { num($_) } split /,/x, $row->{q};
        my @args
            = $name eq 'score_class'
            ? ( num( $row->{p} ), ( grep { $kind[$_] eq $row->{variant} } 0 .. 3 )[0] )
            : $name =~ /^(?:consistency|consensus)/x            ? ( \@p, \@q )
            : $name eq 'degree_of_equivalence_to_weighted_mean' ? ( \@p, \@q, $row->{i} )
            :                                                     @p;
        @args = ( num( $row->{p} ), ( grep { $kind[$_] eq $row->{variant} } 0 .. 3 )[0] )
            if $name eq 'score_class';
        my @got = eval { callfn( $name, @args ) };
        my $err = $@;
        if ( $row->{error} ne q{-} ) {
            my $msg = check_error( $row->{error}, $err );
            ok( !defined $msg, "$name $row->{variant} error" ) or diag($msg);
            next;
        }
        my @want = map { num($_) } split /,/x, $row->{o};
        $bad++ if @got != @want;
        for my $k ( 0 .. $#want ) {
            $bad++ if !close_to( $got[$k], $want[$k], 1e-12 );
        }
    }
    is( $bad, 0, 'comparison rows agree with the reference' );
    return;
}

isa_ok(
    dies { callfn( 'z_score', 1, 0, 0 ) },
    ['Math::RiceMath::Gum::Error::InvalidInput'],
    'z_score: sigma_pt 0'
);
isa_ok(
    dies { callfn( 'score_class', 1, 9 ) },
    ['Math::RiceMath::Gum::Error::NoValue'],
    'score_class: withdrawn, also for a wrong input'
);
check_exports();
check_conformity();
check_comparison();
done_testing;
1;
