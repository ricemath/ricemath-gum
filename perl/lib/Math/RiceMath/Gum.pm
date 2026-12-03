package Math::RiceMath::Gum;

use strict;
use warnings;

our $VERSION = '0.1.0';

use Math::RiceMath::Gum::Error;
use Math::RiceMath::Gum::Scalar;
use Math::RiceMath::Gum::Combine;
use Exporter 'import';
our @EXPORT_OK = qw(
    combined_standard_uncertainty combined_standard_uncertainty_correlated
    combined_standard_uncertainty_covariance output_covariance output_correlation
);

{
    for my $name (@EXPORT_OK) {
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- re-export
        *{$name} = \&{"Math::RiceMath::Gum::Combine::$name"};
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

All five functions are available through C<@EXPORT_OK>. Matrices use row-major
array references. See L<Math::RiceMath::Gum::Combine> for argument details.

=head1 LICENSE

MIT OR Apache-2.0

=cut
