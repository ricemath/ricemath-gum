package Math::RiceMath::Gum;

use strict;
use warnings;

our $VERSION = '0.1.0';

use Math::RiceMath::Gum::Error;
use Math::RiceMath::Gum::Scalar;
use Math::RiceMath::Gum::Combine;
use Math::RiceMath::Gum::Dual;
use Math::RiceMath::Gum::Jet;
use Math::RiceMath::Gum::Normal;
use Math::RiceMath::Gum::Sampling;
use Math::RiceMath::Gum::SecondOrder;
use Math::RiceMath::Gum::StudentT;
use Math::RiceMath::Gum::Coverage;
use Math::RiceMath::Gum::Summary;
use Math::RiceMath::Gum::Welch;
use Math::RiceMath::Gum::Budget;
use Math::RiceMath::Gum::MonteCarlo;
use Exporter 'import';
our @EXPORT_OK = qw(
    effective_degrees_of_freedom type_b_degrees_of_freedom type_b_rectangular type_b_triangular type_b_arcsine type_b_trapezoidal type_b_curvilinear_trapezoidal
    uncertainty_budget uncertainty_contributions contribution_shares relative_uncertainty_power_model
    monte_carlo_fixed monte_carlo_fixed_correlated monte_carlo_adaptive
    combined_standard_uncertainty combined_standard_uncertainty_correlated
    combined_standard_uncertainty_covariance output_covariance output_correlation
    normal_cdf normal_quantile uniform_open sample second_order_standard_uncertainty
    sensitivity_coefficients mixed_derivatives
    student_t_cdf student_t_quantile
    coverage_factor_trapezoidal coverage_probability_trapezoidal coverage_factor_arcsine
    coverage_factor expanded_uncertainty coverage_probability
    coverage_region_probability coverage_region_factor
    type_a_evaluation type_a_covariance_of_means type_a_correlation mc_summary
    gum_validation mc_multivariate_summary mc_coverage_region_factor
);

{
    my @summary_names = qw(
        type_a_evaluation type_a_covariance_of_means type_a_correlation mc_summary
        gum_validation mc_multivariate_summary mc_coverage_region_factor
    );
    my @coverage_names = qw(
        coverage_factor_trapezoidal coverage_probability_trapezoidal coverage_factor_arcsine
        coverage_factor expanded_uncertainty coverage_probability
        coverage_region_probability coverage_region_factor
    );
    my %home = (
        (   map { $_ => 'Welch' }
                qw(effective_degrees_of_freedom type_b_degrees_of_freedom type_b_rectangular type_b_triangular type_b_arcsine type_b_trapezoidal type_b_curvilinear_trapezoidal)
        ),
        (   map { $_ => 'Budget' }
                qw(uncertainty_budget uncertainty_contributions contribution_shares relative_uncertainty_power_model)
        ),
        (   map { $_ => 'MonteCarlo' }
                qw(monte_carlo_fixed monte_carlo_fixed_correlated monte_carlo_adaptive)
        ),

        sensitivity_coefficients          => 'Dual',
        mixed_derivatives                 => 'Jet',
        normal_cdf                        => 'Normal',
        normal_quantile                   => 'Normal',
        uniform_open                      => 'Sampling',
        sample                            => 'Sampling',
        second_order_standard_uncertainty => 'SecondOrder',
        student_t_cdf                     => 'StudentT',
        student_t_quantile                => 'StudentT',
        ( map { $_ => 'Summary' } @summary_names ),
        ( map { $_ => 'Coverage' } @coverage_names ),
    );
    for my $name (@EXPORT_OK) {
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- re-export
        *{$name} = \&{ 'Math::RiceMath::Gum::' . ( $home{$name} || 'Combine' ) . "::$name" };
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Gum - propagation of uncertainty (GUM), pure Perl

=head1 SYNOPSIS

    use Math::RiceMath::Gum;

=head1 DESCRIPTION

A pure-Perl port of the public functions of the Rust crate. It needs no
module outside the Perl core. C<Scalar> and C<Model> provide numeric model evaluation;
C<Math::RiceMath::Gum::Error> provides typed exceptions.

=head1 FUNCTIONS

=head2 combined_standard_uncertainty( $c, $u )

Returns the combined standard uncertainty of independent inputs.

=head2 combined_standard_uncertainty_correlated( $c, $u, $r )

Returns the combined standard uncertainty with a correlation matrix.

=head2 combined_standard_uncertainty_covariance( $c, $v )

Returns the combined standard uncertainty with a covariance matrix.

=head2 output_covariance( $c, $m, $v, $out )

Writes the covariance matrix for C<$m> outputs into C<$out>.

=head2 output_correlation( $u_y, $m, $out )

Writes the correlation matrix for C<$m> outputs into C<$out>.

=head2 sensitivity_coefficients( $model, $x, $work, $c )

Returns the model value and writes the exact first derivatives into C<$c>.
See L<Math::RiceMath::Gum::Dual>.

=head2 mixed_derivatives( $model, $x, $i, $j, $work )

Returns the partial derivatives of a model up to order three in inputs C<$i>
and C<$j>. See L<Math::RiceMath::Gum::Jet>.

=head2 normal_cdf($z), normal_quantile($p)

Lower-tail probability (NaN rejected) and quantile for finite C<0 E<lt> p E<lt> 1>.

=head2 uniform_open($bits), sample($distribution, $rng)

Exact open-unit uniforms and Rust distribution draws. Pass large words as integer strings.
C<Distribution-E<gt>new> takes C<kind> (normal, rectangular, triangular, arcsine, student_t)
and Rust parameter field names. C<RandomSource-E<gt>new> takes a C<next_u64> callback.
Both classes live under C<Math::RiceMath::Gum>; precision follows C<Combine::PRECISION>.

=head2 second_order_standard_uncertainty($model, $x, $u, $work)

Independent normal uncertainty. See L<Math::RiceMath::Gum::SecondOrder>.

=head2 type_a_evaluation($values), mc_summary($values, $p), gum_validation(@args)

Three of the seven summary functions. See L<Math::RiceMath::Gum::Summary>.

=head2 type_a_covariance_of_means($x, $y), type_a_correlation($x, $y)

Paired Type A statistics. See L<Math::RiceMath::Gum::Summary>.

=head2 mc_multivariate_summary(@args), mc_coverage_region_factor(@args)

Multivariate Monte Carlo summary. See L<Math::RiceMath::Gum::Summary>.

=head2 effective_degrees_of_freedom($c, $u, $nu)

See L<Math::RiceMath::Gum::Welch>; arguments and results follow the Rust function.

=head2 type_b_degrees_of_freedom($relative_uncertainty)

See L<Math::RiceMath::Gum::Welch>; arguments and results follow the Rust function.

=head2 type_b_rectangular($half_width)

See L<Math::RiceMath::Gum::Welch>; arguments and results follow the Rust function.

=head2 type_b_triangular($half_width)

See L<Math::RiceMath::Gum::Welch>; arguments and results follow the Rust function.

=head2 type_b_arcsine($half_width)

See L<Math::RiceMath::Gum::Welch>; arguments and results follow the Rust function.

=head2 type_b_trapezoidal($half_width, $beta)

See L<Math::RiceMath::Gum::Welch>; arguments and results follow the Rust function.

=head2 type_b_curvilinear_trapezoidal($half_width, $d)

See L<Math::RiceMath::Gum::Welch>; arguments and results follow the Rust function.

=head2 uncertainty_budget($model, $x, $u, $nu, $r, $p, $work, $c)

See L<Math::RiceMath::Gum::Budget>; arguments and results follow the Rust function.

=head2 uncertainty_contributions($c, $u, $out)

See L<Math::RiceMath::Gum::Budget>; arguments and results follow the Rust function.

=head2 contribution_shares($c, $u, $out)

See L<Math::RiceMath::Gum::Budget>; arguments and results follow the Rust function.

=head2 relative_uncertainty_power_model($p, $x, $u)

See L<Math::RiceMath::Gum::Budget>; arguments and results follow the Rust function.

=head2 monte_carlo_fixed($model, $inputs, $rng, $p, $x, $values)

See L<Math::RiceMath::Gum::MonteCarlo>; arguments and results follow the Rust function.

=head2 monte_carlo_fixed_correlated($model, $mean, $v, $rng, $p, $work, $values)

See L<Math::RiceMath::Gum::MonteCarlo>; arguments and results follow the Rust function.

=head2 monte_carlo_adaptive($model, $inputs, $rng, $p, $significant_digits, $x, $values)

See L<Math::RiceMath::Gum::MonteCarlo>; arguments and results follow the Rust function.

All exported functions are available through C<@EXPORT_OK>. Matrices use row-major
array references. See L<Math::RiceMath::Gum::Combine> for argument details.

=head1 LICENSE

MIT OR Apache-2.0

=cut
