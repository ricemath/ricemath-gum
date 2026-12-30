# Replays tests/data/conformity.tsv and tests/data/comparison.tsv and tests invalid input.
root <- Sys.getenv("RICEMATH_GUM_ROOT")
cnum <- function(s) {
  if (s %in% c("", "-")) return(numeric(0))
  as.double(strsplit(gsub(" ", ",", s, fixed = TRUE), ",")[[1]])
}
limit <- function(v) if (is.infinite(v)) NA_real_ else v
call_conformity <- function(name, a) {
  switch(name,
    conformity_probability = conformity_probability(a[1], a[2], a[3], limit(a[4]), limit(a[5])),
    nonconformance_probability = nonconformance_probability(a[1], a[2], a[3], limit(a[4]), limit(a[5])),
    acceptance_limits = unname(acceptance_limits(a[1], a[2], a[3], a[4])),
    acceptance_limits_guarded = unname(acceptance_limits_guarded(a[1], a[2], a[3])),
    guard_band_simple = guard_band_simple(a[1], a[2]),
    decision = {
      r <- conformity_decision(a[1], a[2], limit(a[3]), limit(a[4]), c("simple", "guard_band", "min_probability")[a[5] + 1], a[6])
      c(if (r$decision == "accept") 0 else 1, r$probability)
    },
    measurement_capability_index = measurement_capability_index(a[1], a[2], a[3]),
    test_uncertainty_ratio = test_uncertainty_ratio(a[1], a[2], a[3]),
    consumer_risk = consumer_risk(a[1], a[2], limit(a[3]), limit(a[4]), limit(a[5]), limit(a[6]), a[7]),
    producer_risk = producer_risk(a[1], a[2], limit(a[3]), limit(a[4]), limit(a[5]), limit(a[6]), a[7]),
    stop("unknown function ", name))
}
call_comparison <- function(name, variant, p, q, i) {
  unname(switch(name,
    en_number = en_number(p[1], p[2], p[3], p[4]),
    zeta_score = zeta_score(p[1], p[2], p[3], p[4]),
    z_score = z_score(p[1], p[2], p[3]),
    z_prime_score = z_prime_score(p[1], p[2], p[3], p[4]),
    score_class = match(score_class(p[1], variant), c("satisfactory", "questionable", "unsatisfactory")) - 1,
    degree_of_equivalence = degree_of_equivalence(p[1], p[2], p[3], p[4], p[5]),
    pairwise_degree_of_equivalence = pairwise_degree_of_equivalence(p[1], p[2], p[3], p[4]),
    degree_of_equivalence_to_weighted_mean = degree_of_equivalence_to_weighted_mean(p, q, i),
    consistency_chi_square = consistency_chi_square(p, q),
    consensus_dersimonian_laird = consensus_dersimonian_laird(p, q),
    consensus_mandel_paule = consensus_mandel_paule(p, q),
    stop("unknown function ", name)))
}
within <- function(got, want, bound) all(got == want | abs(got - want) <= bound)

test_that("conformity rows agree with the reference file", {
  skip_if(!nzchar(root) || !dir.exists(file.path(root, "tests")), "the repository files are not available")
  lines <- readLines(file.path(root, "tests/data/conformity.tsv"))
  rows <- strsplit(lines[!startsWith(lines, "#") & nzchar(lines)], "\t")
  values <- 0
  errors <- 0
  for (f in rows) {
    a <- cnum(f[2])
    if (f[3] != "-") {
      errors <- errors + 1
      expect_error(call_conformity(f[1], a), class = "gum_error")
      next
    }
    values <- values + 1
    got <- call_conformity(f[1], a)
    want <- f[4]
    if (f[1] == "decision") {
      parts <- strsplit(want, ",")[[1]]
      expect_equal(got[1], if (parts[1] == "A") 0 else 1)
      got <- got[2]
      want <- parts[2]
    }
    w <- cnum(want)
    tol <- as.double(f[7])
    bound <- if (f[6] == "rel") tol * abs(w) else tol
    expect_true(within(got, w, bound), info = paste(f, collapse = " "))
  }
  expect_gte(values, 60)
  expect_gte(errors, 20)
})

test_that("comparison rows agree with the reference file", {
  skip_if(!nzchar(root) || !dir.exists(file.path(root, "tests")), "the repository files are not available")
  lines <- readLines(file.path(root, "tests/data/comparison.tsv"))
  rows <- strsplit(lines[!startsWith(lines, "#") & !startsWith(lines, "function\t") & nzchar(lines)], "\t")
  values <- 0
  for (f in rows) {
    p <- cnum(f[3])
    q <- cnum(f[4])
    i <- as.integer(f[5])
    if (f[6] != "-") {
      expect_error(call_comparison(f[1], f[2], p, q, i), class = "gum_error")
      next
    }
    values <- values + 1
    got <- call_comparison(f[1], f[2], p, q, i)
    w <- cnum(f[7])
    bound <- ifelse(w == 0, 1e-14, 1e-12 * abs(w))
    if (f[1] == "consistency_chi_square" && got[3] < 1e-30) bound[3] <- 1e-29
    expect_true(within(got, w, bound), info = paste(f, collapse = " "))
  }
  expect_gt(values, 400)
})

test_that("an absent limit is NA or NULL and a bad input raises gum_error", {
  expect_equal(conformity_probability(0, 1, Inf, NULL, 2), conformity_probability(0, 1, Inf, -Inf, 2))
  expect_error(guard_band_simple(-1, 1), class = "gum_error")
  expect_error(conformity_decision(0, 0.5, -2, 2, "nope"), "rule")
  expect_equal(en_number(1, 2, 0, 2, single = TRUE), 0.3535534, tolerance = 1e-5)
})
