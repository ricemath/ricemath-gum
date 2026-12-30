\name{ricemathgum-functions}
\alias{ricemathgum-functions}
\alias{version}
\alias{conformity_probability}
\alias{nonconformance_probability}
\alias{acceptance_limits}
\alias{guard_band_simple}
\alias{acceptance_limits_guarded}
\alias{conformity_decision}
\alias{measurement_capability_index}
\alias{test_uncertainty_ratio}
\alias{consumer_risk}
\alias{producer_risk}
\alias{en_number}
\alias{zeta_score}
\alias{z_score}
\alias{z_prime_score}
\alias{score_class}
\alias{degree_of_equivalence}
\alias{pairwise_degree_of_equivalence}
\alias{degree_of_equivalence_to_weighted_mean}
\alias{consistency_chi_square}
\alias{consensus_dersimonian_laird}
\alias{consensus_mandel_paule}
\alias{error_kind}
\alias{error_kind_name}
\alias{normal_cdf}
\alias{normal_quantile}
\alias{student_t_cdf}
\alias{student_t_quantile}
\alias{coverage_factor}
\alias{expanded_uncertainty}
\alias{coverage_probability}
\alias{type_b_degrees_of_freedom}
\alias{coverage_factor_trapezoidal}
\alias{coverage_probability_trapezoidal}
\alias{coverage_factor_arcsine}
\alias{type_b_rectangular}
\alias{type_b_triangular}
\alias{type_b_arcsine}
\alias{type_b_trapezoidal}
\alias{type_b_curvilinear_trapezoidal}
\alias{combined_standard_uncertainty}
\alias{combined_standard_uncertainty_correlated}
\alias{combined_standard_uncertainty_covariance}
\alias{effective_degrees_of_freedom}
\alias{relative_uncertainty_power_model}
\alias{type_a_covariance_of_means}
\alias{type_a_correlation}
\alias{coverage_region_probability}
\alias{coverage_region_factor}
\alias{uniform_open}
\alias{mc_summary}
\alias{gum_sample}
\alias{monte_carlo_fixed}
\alias{monte_carlo_adaptive}
\alias{monte_carlo_fixed_correlated}
\alias{sensitivity_coefficients}
\alias{mixed_derivatives}
\alias{second_order_standard_uncertainty}
\alias{uncertainty_budget}
\alias{uncertainty_contributions}
\alias{contribution_shares}
\alias{output_covariance}
\alias{output_correlation}
\alias{type_a_evaluation}
\alias{gum_validation}
\alias{mc_multivariate_summary}
\alias{mc_coverage_region_factor}
\alias{normal}
\alias{rectangular}
\alias{triangular}
\alias{arcsine}
\alias{student_t}
\alias{distribution}
\title{Measurement uncertainty functions}
\description{Functions over the ricemath-gum C library. The README of the package gives the inputs, units and result of each one.}
\usage{
version()
conformity_probability(y, u, nu, lower = NA, upper = NA, single = FALSE)
nonconformance_probability(y, u, nu, lower = NA, upper = NA, single = FALSE)
acceptance_limits(lower, upper, u, min_probability, single = FALSE)
guard_band_simple(expanded_uncertainty, multiplier, single = FALSE)
acceptance_limits_guarded(lower, upper, w, single = FALSE)
conformity_decision(y, u, lower = NA, upper = NA, rule = "simple", parameter = 0,
    single = FALSE)
measurement_capability_index(lower, upper, u, single = FALSE)
test_uncertainty_ratio(lower, upper, expanded_uncertainty, single = FALSE)
consumer_risk(y0, u0, lower = NA, upper = NA, a_lower = NA, a_upper = NA, u_m,
    single = FALSE)
producer_risk(y0, u0, lower = NA, upper = NA, a_lower = NA, a_upper = NA, u_m,
    single = FALSE)
en_number(x, expanded_u_x, x_ref, expanded_u_ref, single = FALSE)
zeta_score(x, u_x, x_ref, u_ref, single = FALSE)
z_score(x, assigned, sigma_pt, single = FALSE)
z_prime_score(x, assigned, sigma_pt, u_assigned, single = FALSE)
score_class(score, kind, single = FALSE)
degree_of_equivalence(x, u_x, x_ref, u_ref, covariance = 0, single = FALSE)
pairwise_degree_of_equivalence(x_i, u_i, x_j, u_j, single = FALSE)
degree_of_equivalence_to_weighted_mean(values, uncertainties, i, single = FALSE)
consistency_chi_square(values, uncertainties, single = FALSE)
consensus_dersimonian_laird(values, uncertainties, single = FALSE)
consensus_mandel_paule(values, uncertainties, single = FALSE)
error_kind(code)
error_kind_name(code)
normal_cdf(z, single = FALSE)
normal_quantile(p, single = FALSE)
student_t_cdf(t, nu, single = FALSE)
student_t_quantile(p, nu, single = FALSE)
coverage_factor(p, nu, single = FALSE)
expanded_uncertainty(u_c, p, nu, single = FALSE)
coverage_probability(k, nu, single = FALSE)
type_b_degrees_of_freedom(relative_uncertainty, single = FALSE)
coverage_factor_trapezoidal(p, beta, single = FALSE)
coverage_probability_trapezoidal(k, beta, single = FALSE)
coverage_factor_arcsine(p, single = FALSE)
type_b_rectangular(half_width, single = FALSE)
type_b_triangular(half_width, single = FALSE)
type_b_arcsine(half_width, single = FALSE)
type_b_trapezoidal(half_width, beta, single = FALSE)
type_b_curvilinear_trapezoidal(half_width, d, single = FALSE)
combined_standard_uncertainty(c, u, single = FALSE)
combined_standard_uncertainty_correlated(c, u, r, single = FALSE)
combined_standard_uncertainty_covariance(c, v, single = FALSE)
effective_degrees_of_freedom(c, u, nu, single = FALSE)
relative_uncertainty_power_model(p, x, u, single = FALSE)
type_a_covariance_of_means(x, y, single = FALSE)
type_a_correlation(x, y, single = FALSE)
coverage_region_probability(k, m, single = FALSE)
coverage_region_factor(p, m, single = FALSE)
uniform_open(bits, single = FALSE)
mc_summary(values, p = 0.95, single = FALSE)
gum_sample(distribution, n = 1, seed = NULL, single = FALSE)
monte_carlo_fixed(model, inputs, p = 0.95, trials = 100000, seed = NULL, single = FALSE)
monte_carlo_adaptive(model, inputs, p = 0.95, significant_digits = 2,
    max_trials = 1000000, seed = NULL, single = FALSE)
monte_carlo_fixed_correlated(model, mean, v, p = 0.95, trials = 100000, seed = NULL,
    single = FALSE)
sensitivity_coefficients(model, x, single = FALSE)
mixed_derivatives(model, x, i, j, single = FALSE)
second_order_standard_uncertainty(model, x, u, single = FALSE)
uncertainty_budget(model, x, u, nu = rep(Inf, length(x)), r = NULL, p = 0.95,
    single = FALSE)
uncertainty_contributions(c, u, single = FALSE)
contribution_shares(c, u, single = FALSE)
output_covariance(c, v, m = nrow(c), single = FALSE)
output_correlation(u_y, m = nrow(u_y), single = FALSE)
type_a_evaluation(values, single = FALSE)
gum_validation(y, u_expanded, low, high, u_mc, significant_digits = 2, single = FALSE)
mc_multivariate_summary(values, m = ncol(values), single = FALSE)
mc_coverage_region_factor(values, estimate, covariance, p = 0.95, m = ncol(values),
    single = FALSE)
normal(mean, standard_deviation)
rectangular(lower, upper)
triangular(lower, mode, upper)
arcsine(lower, upper)
student_t(mean, scale, degrees_of_freedom)
distribution(kind, a, b, c = 0)
}
\arguments{
\item{a}{See the README of the package.}
\item{a_lower}{See the README of the package.}
\item{a_upper}{See the README of the package.}
\item{assigned}{See the README of the package.}
\item{b}{See the README of the package.}
\item{beta}{See the README of the package.}
\item{bits}{See the README of the package.}
\item{c}{See the README of the package.}
\item{code}{See the README of the package.}
\item{covariance}{See the README of the package.}
\item{d}{See the README of the package.}
\item{degrees_of_freedom}{See the README of the package.}
\item{distribution}{See the README of the package.}
\item{estimate}{See the README of the package.}
\item{expanded_u_ref}{See the README of the package.}
\item{expanded_u_x}{See the README of the package.}
\item{expanded_uncertainty}{See the README of the package.}
\item{half_width}{See the README of the package.}
\item{high}{See the README of the package.}
\item{i}{See the README of the package.}
\item{inputs}{See the README of the package.}
\item{j}{See the README of the package.}
\item{k}{See the README of the package.}
\item{kind}{See the README of the package.}
\item{low}{See the README of the package.}
\item{lower}{See the README of the package.}
\item{m}{See the README of the package.}
\item{max_trials}{See the README of the package.}
\item{mean}{See the README of the package.}
\item{min_probability}{See the README of the package.}
\item{mode}{See the README of the package.}
\item{model}{See the README of the package.}
\item{multiplier}{See the README of the package.}
\item{n}{See the README of the package.}
\item{nu}{See the README of the package.}
\item{p}{See the README of the package.}
\item{parameter}{See the README of the package.}
\item{r}{See the README of the package.}
\item{relative_uncertainty}{See the README of the package.}
\item{rule}{See the README of the package.}
\item{scale}{See the README of the package.}
\item{score}{See the README of the package.}
\item{seed}{See the README of the package.}
\item{sigma_pt}{See the README of the package.}
\item{significant_digits}{See the README of the package.}
\item{single}{See the README of the package.}
\item{standard_deviation}{See the README of the package.}
\item{t}{See the README of the package.}
\item{trials}{See the README of the package.}
\item{u}{See the README of the package.}
\item{u0}{See the README of the package.}
\item{u_assigned}{See the README of the package.}
\item{u_c}{See the README of the package.}
\item{u_expanded}{See the README of the package.}
\item{u_i}{See the README of the package.}
\item{u_j}{See the README of the package.}
\item{u_m}{See the README of the package.}
\item{u_mc}{See the README of the package.}
\item{u_ref}{See the README of the package.}
\item{u_x}{See the README of the package.}
\item{u_y}{See the README of the package.}
\item{uncertainties}{See the README of the package.}
\item{upper}{See the README of the package.}
\item{v}{See the README of the package.}
\item{values}{See the README of the package.}
\item{w}{See the README of the package.}
\item{x}{See the README of the package.}
\item{x_i}{See the README of the package.}
\item{x_j}{See the README of the package.}
\item{x_ref}{See the README of the package.}
\item{y}{See the README of the package.}
\item{y0}{See the README of the package.}
\item{z}{See the README of the package.}
}
\value{A number, a vector, a matrix or a list. A rejected input raises an error of class gum_error.}
\examples{
version()
normal_cdf(1.96)
coverage_factor(0.95, 10)
expanded_uncertainty(0.02, 0.95, 10)
}
