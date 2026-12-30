# Replays the reference tables of the repository (tests/fixtures and tests/data).
root <- Sys.getenv("RICEMATH_GUM_ROOT")
num <- function(s) {
  if (s %in% c("", "-")) numeric(0) else as.double(strsplit(s, ",")[[1]])
}
read_rows <- function(path) {
  lines <- readLines(file.path(root, path))
  lines <- lines[!startsWith(lines, "#") & !startsWith(lines, "function\t") & nzchar(lines)]
  strsplit(lines, "\t")
}

models <- list(
  linear = function(x) x[[1]] + 2 * x[[2]] - 3 * x[[3]],
  product = function(x) x[[1]] * x[[2]] / x[[3]],
  power = function(x) x[[1]]^2 * sqrt(x[[2]]) / x[[3]]^3,
  decay = function(x) x[[1]] * exp(-(x[[2]] * x[[3]])),
  trig = function(x) x[[1]] * sin(x[[2]]) + cos(x[[1]] * x[[2]]),
  log_ratio = function(x) x[[3]] * log(x[[1]] / x[[2]]),
  gauge = function(x) (x[[1]] * (1 + x[[2]] * x[[3]]) + x[[4]]) / (1 + x[[5]] * x[[3]]),
  product2 = function(x) x[[1]] * x[[2]],
  first = function(x) x[[1]],
  square = function(x) x[[1]] * x[[1]]
)
model_of <- function(variant, arity = NULL) {
  f <- models[[strsplit(variant, "/")[[1]][1]]]
  function(x) if (is.null(arity) || length(x) == arity) f(x) else NaN
}
inputs_of <- function(kinds, a) {
  offset <- 0
  lapply(strsplit(kinds, ".", fixed = TRUE)[[1]], function(kind) {
    size <- if (kind %in% c("triangular", "student_t")) 3 else 2
    args <- as.list(a[offset + seq_len(size)])
    offset <<- offset + size
    do.call(kind, args)
  })
}
summary_index <- c(mean = 1, u = 2, sym_low = 3, sym_high = 4, short_low = 5, short_high = 6)

# One row of values.tsv as a call of the package.
call_row <- function(name, variant, n, a, single) {
  v <- strsplit(variant, "/")[[1]]
  first <- a[seq_len(n)]
  rest <- a[seq_along(a) > n]
  field <- v[length(v)]
  f <- get(if (name == "sample") "gum_sample" else name, asNamespace("ricemathgum"))
  switch(name,
    combined_standard_uncertainty = ,
    combined_standard_uncertainty_covariance = f(first, rest, single = single),
    combined_standard_uncertainty_correlated = ,
    effective_degrees_of_freedom = f(first, a[n + seq_len(n)], a[seq_along(a) > 2 * n], single = single),
    uniform_open = f(substring(variant, 2), single = single),
    mc_summary = {
      values <- a[seq_len(n)]
      p <- a[n + 1]
      # A variant g<m> names generated values: a + b * w^3, w the fraction of k times 0.618...
      if (startsWith(v[1], "g")) {
        x <- seq_len(as.integer(substring(v[1], 2))) * 0.6180339887498949
        w <- x - floor(x)
        values <- a[2] + a[3] * ((w * w) * w)
        p <- a[4]
      }
      f(values, p, single = single)[[summary_index[[field]]]]
    },
    sample = {
      index <- as.integer(substring(v[4], 2))
      f(inputs_of(v[1], a)[[1]], index + 1, seed = substring(v[3], 2), single = single)[index + 1]
    },
    monte_carlo_fixed = ,
    monte_carlo_adaptive = {
      count <- as.double(substring(v[4], 2))
      inputs <- inputs_of(v[2], a)
      model <- model_of(variant, n)
      seed <- substring(v[3], 2)
      p <- a[length(a)]
      out <- if (name == "monte_carlo_fixed") {
        f(model, inputs, p, count, seed, single)
      } else {
        f(model, inputs, p, count, 400000, seed, single)
      }
      out[[summary_index[[v[5]]]]]
    },
    sensitivity_coefficients = {
      out <- f(model_of(variant), a, single = single)
      if (field == "y") out$value else out$coefficients[as.integer(substring(field, 2)) + 1]
    },
    mixed_derivatives = f(model_of(variant), a, as.integer(substring(v[2], 2)) + 1,
      as.integer(substring(v[3], 2)) + 1, single = single)[[field]],
    second_order_standard_uncertainty = f(model_of(variant), first, rest, single = single),
    uncertainty_budget = {
      r <- if (v[2] == "corr") a[3 * n + seq_len(n * n)] else NULL
      out <- f(model_of(variant), first, a[n + seq_len(n)], a[2 * n + seq_len(n)], r, a[length(a)], single)
      out[[c(y = 1, uc = 2, nu_eff = 3, k = 4, U = 5)[[field]]]]
    },
    do.call(f, c(as.list(a), list(single = single)))
  )
}

# TRUE when a result (or gum_error) agrees with the expected values.
agrees <- function(y, error, o, bound, x = NULL) {
  if (error != "-") {
    if (!inherits(y, "gum_error")) return(FALSE)
    if (error == "NoValue") return(y$kind == "no_value")
    if (error == "NoConvergence") return(y$kind == "no_convergence")
    return(y$kind == "invalid_input" && y$argument == sub("InvalidInput:", "", error))
  }
  if (inherits(y, "error")) return(FALSE)
  y <- as.double(y)
  if (length(y) != length(o)) return(FALSE)
  bound <- rep_len(bound, length(o))
  if (length(x) == length(o) && !isTRUE(all(y == o | abs(y - x) <= bound + abs(x - o)))) return(FALSE)
  isTRUE(all(y == o | abs(y - o) <= bound))
}
try_call <- function(expr) tryCatch(expr, error = function(e) e)
shown <- function(y) if (inherits(y, "error")) conditionMessage(y) else paste(format(y, digits = 17), collapse = " ")

for (single in c(FALSE, TRUE)) {
  eps <- if (single) 2^-23 else 2^-52
  suffix <- if (single) "_f32" else ""

  test_that(paste0("values", suffix, " rows agree"), {
    skip_if(!nzchar(root) || !dir.exists(file.path(root, "tests")), "the repository files are not available")
    failed <- character(0)
    count <- 0
    for (row in read_rows(paste0("tests/fixtures/values", suffix, ".tsv"))) {
      name <- row[1]
      if (name %in% c("splitmix64", "model_value")) next
      count <- count + 1
      n <- if (row[3] == "-") 0 else as.integer(row[3])
      y <- try_call(call_row(name, row[2], n, num(row[4]), single))
      # A row with an error has "-" in the number columns.
      bound <- suppressWarnings(as.double(row[10]) * as.double(row[9])) * (if (row[6] == "eps") eps else 1)
      x <- if (row[11] == "-") NULL else as.double(row[11])
      o <- if (row[5] == "-") as.double(row[7]) else 0
      if (!agrees(y, row[5], o, bound, x)) failed <- c(failed, paste(name, row[2], row[4], shown(y)))
    }
    expect_gt(count, 1000)
    expect_identical(head(failed, 10), character(0))
  })

  test_that(paste0("data", suffix, " rows agree"), {
    skip_if(!nzchar(root) || !dir.exists(file.path(root, "tests")), "the repository files are not available")
    failed <- character(0)
    check <- function(label, y, error, o, scale, k, unit = eps) {
      if (!agrees(y, error, o, k * scale * unit)) failed <<- c(failed, paste(label, shown(y)))
    }
    data <- function(file) read_rows(paste0("tests/data/", file, suffix, ".tsv"))

    for (row in data("coverage_region")) {
      y <- try_call(get(row[1])(num(row[2]), num(row[3]), single = single))
      check(paste(row[1:3], collapse = " "), y, row[4], num(row[5]), num(row[7]), num(row[8]))
    }
    for (row in data("coverage_shapes")) {
      f <- get(row[1])
      y <- try_call(if (row[1] == "coverage_factor_arcsine") {
        f(num(row[2]), single = single)
      } else {
        f(num(row[2]), num(row[3]), single = single)
      })
      check(paste(row[1:3], collapse = " "), y, row[4], num(row[5]), num(row[7]), num(row[8]))
    }
    for (row in data("type_b")) {
      f <- get(row[1])
      y <- try_call(if (length(formals(f)) == 2) {
        f(num(row[2]), single = single)
      } else {
        f(num(row[2]), num(row[3]), single = single)
      })
      check(paste(row[1:3], collapse = " "), y, row[4], num(row[5]), num(row[6]), num(row[7]))
    }
    for (row in data("type_a")) {
      f <- get(row[1])
      y <- try_call(unlist(if (row[1] == "type_a_evaluation") {
        f(num(row[3]), single = single)
      } else {
        f(num(row[3]), num(row[4]), single = single)
      }))
      check(paste(row[1:2], collapse = " "), y, row[5], num(row[6]), num(row[7]), num(row[8]))
    }
    for (row in data("contributions")) {
      weights <- num(row[3])
      # The R functions make their own output buffer, so a wrong buffer length cannot occur.
      if (row[7] != "-" && num(row[6]) != length(weights)) next
      y <- try_call(unlist(if (row[1] == "relative_uncertainty_power_model") {
        relative_uncertainty_power_model(weights, num(row[4]), num(row[5]), single = single)
      } else {
        get(row[1])(weights, num(row[5]), single = single)
      }))
      check(paste(row[1:2], collapse = " "), y, row[7], num(row[8]), num(row[9]), num(row[10]))
    }
    for (row in data("gum_validation")) {
      y <- try_call(as.double(do.call(gum_validation, c(as.list(num(row[3])), list(single = single)))[[row[2]]]))
      check(paste(row[1:3], collapse = " "), y, row[4], num(row[5]), num(row[6]), num(row[7]))
    }
    for (row in data("multivariate")) {
      n <- as.integer(row[2])
      a <- num(row[3])
      entry <- a[1]
      m <- a[2]
      a <- a[-(1:2)]
      y <- try_call({
        out <- if (row[1] == "output_covariance") {
          output_covariance(a[seq_len(n)], a[seq_along(a) > n], m, single = single)
        } else {
          output_correlation(a, m, single = single)
        }
        as.vector(t(out))[entry + 1]
      })
      check(paste(row[1:3], collapse = " "), y, row[4], num(row[5]), num(row[6]), num(row[7]))
    }
    for (row in data("mc_correlated")) {
      n <- as.integer(row[2])
      a <- num(row[3])
      weights <- a[n + n * n + seq_len(n)]
      v <- strsplit(row[8], "/")[[1]]
      # The R function makes its own work buffer, so a wrong buffer length cannot occur.
      if (v[2] == "work") next
      y <- try_call(monte_carlo_fixed_correlated(
        function(x) sum(weights * x), a[seq_len(n)], a[n + seq_len(n * n)], a[length(a)],
        200000, substring(v[1], 2), single
      )[[c(mean = 1, u = 2, low = 3, high = 4)[[v[2]]]]])
      check(paste(row[c(1, 3, 8)], collapse = " "), y, row[4], num(row[5]), num(row[6]), num(row[7]), 1)
    }
    expect_identical(head(failed, 10), character(0))
  })
}
