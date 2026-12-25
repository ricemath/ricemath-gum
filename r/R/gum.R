# Copyright (c) 2026 Kevin J. Rice
# R functions over the C library. Every function takes single = FALSE; TRUE uses the f32 entry.

gum_run <- function(name, args, single = FALSE, model = NULL, seed = NULL) {
  numbers <- lapply(args, function(a) if (is.character(a) || is.matrix(a) && name %in% c("sample", "monte_carlo_fixed", "monte_carlo_adaptive")) a else as.double(a))
  out <- .Call(C_gum_call, name, numbers, model, seed, single)
  if (out[[1]] != 0L) gum_stop(out[[1]], out[[2]], out[[3]], name)
  out[[4]]
}

gum_stop <- function(code, argument, reason, name) {
  kind <- .Call(C_gum_error_kind_name, code)
  text <- paste0(name, ": ", kind, if (nzchar(argument)) paste0(" (", argument, ")"), if (nzchar(reason)) paste0(": ", reason))
  stop(structure(class = c("gum_error", "error", "condition"), list(
    message = text, call = NULL, code = code, kind = kind, argument = argument, reason = reason
  )))
}

version <- function() .Call(C_gum_version)
error_kind <- function(code) .Call(C_gum_error_kind, code)
error_kind_name <- function(code) .Call(C_gum_error_kind_name, code)

normal_cdf <- function(z, single = FALSE) gum_run("normal_cdf", list(z), single)
normal_quantile <- function(p, single = FALSE) gum_run("normal_quantile", list(p), single)
student_t_cdf <- function(t, nu, single = FALSE) gum_run("student_t_cdf", list(t, nu), single)
student_t_quantile <- function(p, nu, single = FALSE) gum_run("student_t_quantile", list(p, nu), single)
coverage_factor <- function(p, nu, single = FALSE) gum_run("coverage_factor", list(p, nu), single)
expanded_uncertainty <- function(u_c, p, nu, single = FALSE) gum_run("expanded_uncertainty", list(u_c, p, nu), single)
coverage_probability <- function(k, nu, single = FALSE) gum_run("coverage_probability", list(k, nu), single)
type_b_degrees_of_freedom <- function(relative_uncertainty, single = FALSE) gum_run("type_b_degrees_of_freedom", list(relative_uncertainty), single)
coverage_factor_trapezoidal <- function(p, beta, single = FALSE) gum_run("coverage_factor_trapezoidal", list(p, beta), single)
coverage_probability_trapezoidal <- function(k, beta, single = FALSE) gum_run("coverage_probability_trapezoidal", list(k, beta), single)
coverage_factor_arcsine <- function(p, single = FALSE) gum_run("coverage_factor_arcsine", list(p), single)
type_b_rectangular <- function(half_width, single = FALSE) gum_run("type_b_rectangular", list(half_width), single)
type_b_triangular <- function(half_width, single = FALSE) gum_run("type_b_triangular", list(half_width), single)
type_b_arcsine <- function(half_width, single = FALSE) gum_run("type_b_arcsine", list(half_width), single)
type_b_trapezoidal <- function(half_width, beta, single = FALSE) gum_run("type_b_trapezoidal", list(half_width, beta), single)
type_b_curvilinear_trapezoidal <- function(half_width, d, single = FALSE) gum_run("type_b_curvilinear_trapezoidal", list(half_width, d), single)
combined_standard_uncertainty <- function(c, u, single = FALSE) gum_run("combined_standard_uncertainty", list(c, u), single)
# A matrix is given row by row; these matrices are symmetric, so an R matrix works as it is.
combined_standard_uncertainty_correlated <- function(c, u, r, single = FALSE) gum_run("combined_standard_uncertainty_correlated", list(c, u, r), single)
combined_standard_uncertainty_covariance <- function(c, v, single = FALSE) gum_run("combined_standard_uncertainty_covariance", list(c, v), single)
effective_degrees_of_freedom <- function(c, u, nu, single = FALSE) gum_run("effective_degrees_of_freedom", list(c, u, nu), single)
relative_uncertainty_power_model <- function(p, x, u, single = FALSE) gum_run("relative_uncertainty_power_model", list(p, x, u), single)
type_a_covariance_of_means <- function(x, y, single = FALSE) gum_run("type_a_covariance_of_means", list(x, y), single)
type_a_correlation <- function(x, y, single = FALSE) gum_run("type_a_correlation", list(x, y), single)
coverage_region_probability <- function(k, m, single = FALSE) gum_run("coverage_region_probability", list(k, m), single)
coverage_region_factor <- function(p, m, single = FALSE) gum_run("coverage_region_factor", list(p, m), single)
uniform_open <- function(bits, single = FALSE) gum_run("uniform_open", list(bits), single)

summary_names <- c("mean", "standard_uncertainty", "symmetric_low", "symmetric_high", "shortest_low", "shortest_high")
named <- function(x, names) stats::setNames(as.list(x), names)

mc_summary <- function(values, p = 0.95, single = FALSE) named(gum_run("mc_summary", list(values, p), single), summary_names)

# Distributions: kind 0 normal, 1 rectangular, 2 triangular, 3 arcsine, 4 student t.
distribution <- function(kind, a, b, c = 0) structure(list(kind = kind, a = a, b = b, c = c), class = "gum_distribution")
normal <- function(mean, standard_deviation) distribution(0, mean, standard_deviation)
rectangular <- function(lower, upper) distribution(1, lower, upper)
triangular <- function(lower, mode, upper) distribution(2, lower, mode, upper)
arcsine <- function(lower, upper) distribution(3, lower, upper)
student_t <- function(mean, scale, degrees_of_freedom) distribution(4, mean, scale, degrees_of_freedom)

table_of <- function(inputs) {
  if (inherits(inputs, "gum_distribution")) inputs <- list(inputs)
  m <- matrix(0, length(inputs), 4)
  for (i in seq_along(inputs)) m[i, ] <- as.double(unlist(inputs[[i]][c("kind", "a", "b", "c")]))
  m
}
plain_model <- function(model) {
  force(model)
  function(x) as.double(model(x))
}

gum_sample <- function(distribution, n = 1, seed = NULL, single = FALSE) {
  gum_run("sample", list(table_of(distribution), n), single, seed = seed)
}
monte_carlo_fixed <- function(model, inputs, p = 0.95, trials = 100000, seed = NULL, single = FALSE) {
  out <- gum_run("monte_carlo_fixed", list(table_of(inputs), p, trials), single, plain_model(model), seed)
  named(out, summary_names)
}
monte_carlo_adaptive <- function(model, inputs, p = 0.95, significant_digits = 2, max_trials = 1000000, seed = NULL, single = FALSE) {
  out <- gum_run("monte_carlo_adaptive", list(table_of(inputs), p, significant_digits, max_trials), single, plain_model(model), seed)
  named(out, c(summary_names, "trials", "batches", "numerical_tolerance"))
}
monte_carlo_fixed_correlated <- function(model, mean, v, p = 0.95, trials = 100000, seed = NULL, single = FALSE) {
  out <- gum_run("monte_carlo_fixed_correlated", list(mean, v, p, trials), single, plain_model(model), seed)
  named(out, summary_names)
}

# Turn the flat seeded inputs of the library into R jets and back.
taylor_model <- function(model, width) {
  force(model)
  force(width)
  function(flat) {
    x <- lapply(seq_len(length(flat) / width), function(k) jet(flat[(k - 1) * width + seq_len(width)]))
    y <- model(x)
    if (inherits(y, "gum_jet")) unclass(y) else c(as.double(y), numeric(width - 1))
  }
}

sensitivity_coefficients <- function(model, x, single = FALSE) {
  out <- gum_run("sensitivity_coefficients", list(x), single, taylor_model(model, 2))
  list(value = out[1], coefficients = out[-1])
}
mixed_derivatives <- function(model, x, i, j, single = FALSE) {
  # i and j count from 1, as R does.
  index <- function(k) if (k >= 1) k - 1 else length(x)
  out <- gum_run("mixed_derivatives", list(x, index(i), index(j)), single, taylor_model(model, 10))
  named(out, c("value", "d_i", "d_j", "d_ii", "d_ij", "d_jj", "d_iii", "d_iij", "d_ijj", "d_jjj"))
}
second_order_standard_uncertainty <- function(model, x, u, single = FALSE) {
  gum_run("second_order_standard_uncertainty", list(x, u), single, taylor_model(model, 10))
}
uncertainty_budget <- function(model, x, u, nu = rep(Inf, length(x)), r = NULL, p = 0.95, single = FALSE) {
  if (is.null(r)) r <- numeric(0)
  out <- gum_run("uncertainty_budget", list(x, u, nu, r, p), single, taylor_model(model, 2))
  head <- named(out[1:5], c("y", "combined_standard_uncertainty", "effective_degrees_of_freedom", "coverage_factor", "expanded_uncertainty"))
  c(head, list(coefficients = out[-(1:5)]))
}
uncertainty_contributions <- function(c, u, single = FALSE) {
  out <- gum_run("uncertainty_contributions", list(c, u), single)
  list(combined_standard_uncertainty = out[1], contributions = out[-1])
}
contribution_shares <- function(c, u, single = FALSE) {
  out <- gum_run("contribution_shares", list(c, u), single)
  list(combined_standard_uncertainty = out[1], shares = out[-1])
}
by_row <- function(x) if (is.matrix(x)) as.vector(t(x)) else x
output_covariance <- function(c, v, m = nrow(c), single = FALSE) {
  out <- gum_run("output_covariance", list(by_row(c), m, by_row(v)), single)
  matrix(out, m, m, byrow = TRUE)
}
output_correlation <- function(u_y, m = nrow(u_y), single = FALSE) {
  out <- gum_run("output_correlation", list(by_row(u_y), m), single)
  matrix(out, m, m, byrow = TRUE)
}
type_a_evaluation <- function(values, single = FALSE) {
  named(gum_run("type_a_evaluation", list(values), single), c("mean", "standard_deviation", "standard_uncertainty", "degrees_of_freedom"))
}
gum_validation <- function(y, u_expanded, low, high, u_mc, significant_digits = 2, single = FALSE) {
  out <- gum_run("gum_validation", list(y, u_expanded, low, high, u_mc, significant_digits), single)
  list(d_low = out[1], d_high = out[2], delta = out[3], passed = out[4] == 1)
}
# values: one row for each trial, one column for each output.
mc_multivariate_summary <- function(values, m = ncol(values), single = FALSE) {
  out <- gum_run("mc_multivariate_summary", list(by_row(values), m), single)
  list(estimate = out[seq_len(m)], covariance = matrix(out[-seq_len(m)], m, m, byrow = TRUE))
}
mc_coverage_region_factor <- function(values, estimate, covariance, p = 0.95, m = ncol(values), single = FALSE) {
  gum_run("mc_coverage_region_factor", list(by_row(values), m, estimate, by_row(covariance), p), single)
}

# Conformity decisions and laboratory comparison scores. A limit that is NA or NULL is absent.
gum_limit <- function(x) if (is.null(x)) NA_real_ else x
gum_code <- function(x, choices, what) {
  i <- match(x, choices)
  if (is.na(i)) stop(sprintf("%s must be one of: %s", what, paste(choices, collapse = ", ")), call. = FALSE)
  i - 1L
}
gum_names <- function(x, names) { names(x) <- names; x }
conformity_probability <- function(y, u, nu, lower = NA, upper = NA, single = FALSE) gum_run("conformity_probability", list(y, u, nu, gum_limit(lower), gum_limit(upper)), single)
nonconformance_probability <- function(y, u, nu, lower = NA, upper = NA, single = FALSE) gum_run("nonconformance_probability", list(y, u, nu, gum_limit(lower), gum_limit(upper)), single)
acceptance_limits <- function(lower, upper, u, min_probability, single = FALSE) gum_names(gum_run("acceptance_limits", list(lower, upper, u, min_probability), single), c("lower", "upper"))
guard_band_simple <- function(expanded_uncertainty, multiplier, single = FALSE) gum_run("guard_band_simple", list(expanded_uncertainty, multiplier), single)
acceptance_limits_guarded <- function(lower, upper, w, single = FALSE) gum_names(gum_run("acceptance_limits_guarded", list(lower, upper, w), single), c("lower", "upper"))
conformity_decision <- function(y, u, lower = NA, upper = NA, rule = "simple", parameter = 0, single = FALSE) {
  r <- gum_run("conformity_decision", list(y, u, gum_limit(lower), gum_limit(upper), gum_code(rule, c("simple", "guard_band", "min_probability"), "rule"), parameter), single)
  list(decision = c("accept", "reject")[r[[1]] + 1L], probability = r[[2]])
}
measurement_capability_index <- function(lower, upper, u, single = FALSE) gum_run("measurement_capability_index", list(lower, upper, u), single)
test_uncertainty_ratio <- function(lower, upper, expanded_uncertainty, single = FALSE) gum_run("test_uncertainty_ratio", list(lower, upper, expanded_uncertainty), single)
consumer_risk <- function(y0, u0, lower = NA, upper = NA, a_lower = NA, a_upper = NA, u_m, single = FALSE) gum_run("consumer_risk", list(y0, u0, gum_limit(lower), gum_limit(upper), gum_limit(a_lower), gum_limit(a_upper), u_m), single)
producer_risk <- function(y0, u0, lower = NA, upper = NA, a_lower = NA, a_upper = NA, u_m, single = FALSE) gum_run("producer_risk", list(y0, u0, gum_limit(lower), gum_limit(upper), gum_limit(a_lower), gum_limit(a_upper), u_m), single)
en_number <- function(x, expanded_u_x, x_ref, expanded_u_ref, single = FALSE) gum_run("en_number", list(x, expanded_u_x, x_ref, expanded_u_ref), single)
zeta_score <- function(x, u_x, x_ref, u_ref, single = FALSE) gum_run("zeta_score", list(x, u_x, x_ref, u_ref), single)
z_score <- function(x, assigned, sigma_pt, single = FALSE) gum_run("z_score", list(x, assigned, sigma_pt), single)
z_prime_score <- function(x, assigned, sigma_pt, u_assigned, single = FALSE) gum_run("z_prime_score", list(x, assigned, sigma_pt, u_assigned), single)
score_class <- function(score, kind, single = FALSE) {
  c("satisfactory", "questionable", "unsatisfactory")[gum_run("score_class", list(score, gum_code(kind, c("En", "Zeta", "Z", "ZPrime"), "kind")), single) + 1L]
}
degree_of_equivalence <- function(x, u_x, x_ref, u_ref, covariance = 0, single = FALSE) gum_names(gum_run("degree_of_equivalence", list(x, u_x, x_ref, u_ref, covariance), single), c("d", "u_d", "expanded"))
pairwise_degree_of_equivalence <- function(x_i, u_i, x_j, u_j, single = FALSE) gum_names(gum_run("pairwise_degree_of_equivalence", list(x_i, u_i, x_j, u_j), single), c("d", "u_d", "expanded"))
degree_of_equivalence_to_weighted_mean <- function(values, uncertainties, i, single = FALSE) gum_names(gum_run("degree_of_equivalence_to_weighted_mean", list(values, uncertainties, i), single), c("d", "u_d", "expanded"))
consistency_chi_square <- function(values, uncertainties, single = FALSE) gum_names(gum_run("consistency_chi_square", list(values, uncertainties), single), c("chi_square", "dof", "p"))
consensus_dersimonian_laird <- function(values, uncertainties, single = FALSE) gum_names(gum_run("consensus_dersimonian_laird", list(values, uncertainties), single), c("mean", "u_mean", "tau2"))
consensus_mandel_paule <- function(values, uncertainties, single = FALSE) gum_names(gum_run("consensus_mandel_paule", list(values, uncertainties), single), c("mean", "u_mean", "tau2"))
