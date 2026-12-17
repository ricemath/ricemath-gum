# Copyright (c) 2026 Kevin J. Rice
# Truncated Taylor series, so that a model written with R arithmetic gives derivatives.
# A jet of length 2 holds the coefficients of 1, s. A jet of length 10 holds those of
# 1, s, t, s^2, st, t^2, s^3, s^2 t, s t^2, t^3 (the order of the C library).

jet_s <- c(0, 1, 0, 2, 1, 0, 3, 2, 1, 0)
jet_t <- c(0, 0, 1, 0, 1, 2, 0, 1, 2, 3)

jet <- function(coefficients) structure(coefficients, class = "gum_jet")

jet_product <- function(a, b) {
  n <- length(a)
  s <- jet_s[seq_len(n)]
  t <- jet_t[seq_len(n)]
  out <- numeric(n)
  for (i in seq_len(n)) for (k in seq_len(n)) {
    m <- which(s == s[i] + s[k] & t == t[i] + t[k])
    if (length(m)) out[m] <- out[m] + a[i] * b[k]
  }
  out
}
# g(a) from the value and the derivatives of g at the value of a.
jet_compose <- function(a, v, d1, d2, d3) {
  a[1] <- 0
  square <- jet_product(a, a)
  cube <- jet_product(square, a)
  out <- d1 * a
  if (length(a) > 2) out <- out + d2 / 2 * square + d3 / 6 * cube
  out[1] <- v
  jet(out)
}
jet_power <- function(a, p) {
  x <- a[1]
  # A factor that is zero gives a zero term, also where the power of 0 is infinite.
  term <- function(k) {
    factor <- prod(p - seq_len(k) + 1)
    if (factor == 0) 0 else factor * x^(p - k)
  }
  jet_compose(a, x^p, term(1), term(2), term(3))
}
jet_exp <- function(a) {
  e <- exp(a[1])
  jet_compose(a, e, e, e, e)
}
jet_log <- function(a) {
  x <- a[1]
  jet_compose(a, log(x), 1 / x, -1 / x^2, 2 / x^3)
}

Ops.gum_jet <- function(e1, e2) {
  if (missing(e2)) {
    if (.Generic == "-") return(jet(-unclass(e1)))
    if (.Generic == "+") return(e1)
    stop("this operation is not available for a model input")
  }
  n <- if (inherits(e1, "gum_jet")) length(unclass(e1)) else length(unclass(e2))
  lift <- function(x) if (inherits(x, "gum_jet")) unclass(x) else c(as.double(x), numeric(n - 1))
  a <- lift(e1)
  b <- lift(e2)
  switch(.Generic,
    "+" = jet(a + b),
    "-" = jet(a - b),
    "*" = jet(jet_product(a, b)),
    "/" = jet(jet_product(a, unclass(jet_power(b, -1)))),
    "^" = if (inherits(e2, "gum_jet")) jet_exp(jet_product(unclass(jet_log(a)), b)) else jet_power(a, as.double(e2)),
    stop("this operation is not available for a model input")
  )
}
Math.gum_jet <- function(x, ...) {
  a <- unclass(x)
  v <- a[1]
  switch(.Generic,
    exp = jet_exp(a),
    log = {
      if (...length() > 0) stop("log with a base is not available; divide by log(base)")
      jet_log(a)
    },
    sqrt = jet_power(a, 0.5),
    sin = jet_compose(a, sin(v), cos(v), -sin(v), -cos(v)),
    cos = jet_compose(a, cos(v), -sin(v), -cos(v), sin(v)),
    stop("this function is not available for a model input: ", .Generic)
  )
}
