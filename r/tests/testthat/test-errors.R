test_that("rejected input gives a gum_error and R keeps running", {
  e <- expect_error(normal_quantile(2), class = "gum_error")
  expect_identical(c(e$kind, e$argument), c("invalid_input", "p"))
  expect_identical(error_kind(e$code), 1L)
  expect_identical(error_kind_name(e$code), "invalid_input")
  expect_error(combined_standard_uncertainty(numeric(0), numeric(0)), class = "gum_error")
  expect_error(sensitivity_coefficients(function(x) x[[1]], numeric(0)), class = "gum_error")
  expect_error(mixed_derivatives(function(x) x[[1]], 1, 0, 1), class = "gum_error")
  expect_error(sensitivity_coefficients(function(x) stop("boom"), 1), "model function failed")
  expect_error(monte_carlo_fixed(function(x) stop("boom"), normal(0, 1), trials = 100), "model function failed")
  expect_equal(normal_cdf(0), 0.5)
  expect_true(nzchar(version()))
})

# The expected values here are direct formulas on a small case.
test_that("multivariate Monte Carlo summaries agree with direct formulas", {
  values <- cbind(c(1, 2, 3, 4, 5, 6), c(2, 1, 4, 3, 6, 5))
  s <- mc_multivariate_summary(values)
  expect_equal(s$estimate, colMeans(values))
  expect_equal(s$covariance, unname(cov(values)))
  d <- sqrt(mahalanobis(values, s$estimate, s$covariance))
  k <- mc_coverage_region_factor(values, s$estimate, s$covariance, p = 0.5)
  expect_equal(k, sort(d)[3])
})

test_that("random draws without a seed follow set.seed", {
  set.seed(1)
  a <- gum_sample(rectangular(0, 1), 5)
  set.seed(1)
  expect_identical(gum_sample(rectangular(0, 1), 5), a)
})
