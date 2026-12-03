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

BEGIN {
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
module outside the Perl core. Later parts add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
