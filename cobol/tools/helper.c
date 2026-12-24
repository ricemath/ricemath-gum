/* Small helpers for the COBOL test: read numbers from text and compare numbers.
 * COBOL has no exact way to read a binary64 value from text or to compare an infinite value. */
#include <math.h>
#include <stdint.h>
#include <stdlib.h>

void rmcob_parse_list(const char *text, double *out, int32_t max, int32_t *count);
void rmcob_close(const double *got, const double *want, const double *k, const double *scale, int32_t *ok);
void rmcob_nan(double *out);
void rmcob_pick(const char *text, int32_t index, char *out, int32_t size, int32_t *count);
void rmcob_to_float(const double *in, float *out);
void rmcob_to_double(const float *in, double *out);

/* Read a comma separated list into out (at most max values). The text ends with a space or NUL;
 * "-" is an empty list. Writes the count. */
void rmcob_parse_list(const char *text, double *out, int32_t max, int32_t *count) {
  int32_t n = 0;
  *count = 0;
  if (text[0] == '-' && (text[1] == ' ' || text[1] == '\0')) return;
  while (n < max) {
    char *end = NULL;
    out[n] = strtod(text, &end);
    if (end == text) break;
    n++;
    if (*end != ',') break;
    text = end + 1;
  }
  *count = n;
}

/* ok = 1 when got meets want within k * 2^-52 * scale; an infinite want must be met exactly. */
void rmcob_close(const double *got, const double *want, const double *k, const double *scale, int32_t *ok) {
  if (isinf(*want)) {
    *ok = (*got == *want) ? 1 : 0;
  } else {
    *ok = (fabs(*got - *want) <= *k * ldexp(*scale, -52)) ? 1 : 0;
  }
}

/* Write a quiet NaN. */
void rmcob_nan(double *out) { *out = nan(""); }

/* Convert between double and float exactly (a COBOL MOVE goes through decimal text). */
void rmcob_to_float(const double *in, float *out) { *out = (float)*in; }
void rmcob_to_double(const float *in, double *out) { *out = (double)*in; }

/* Copy segment number index (1 based) of a text with segments joined by '|' into out, padded with
 * spaces to size bytes. The text ends at a space or NUL. Writes the number of segments. */
void rmcob_pick(const char *text, int32_t index, char *out, int32_t size, int32_t *count) {
  int32_t seg = 1, n = 0;
  for (int32_t i = 0; i < size; i++) out[i] = ' ';
  for (; *text != ' ' && *text != '\0'; text++) {
    if (*text == '|') {
      seg++;
    } else if (seg == index && n < size) {
      out[n++] = *text;
    }
  }
  *count = seg;
}

/* ---- Models for the callback functions. A model of a derivative function gets each input as a pair
 * (value, derivative) and returns the value and writes the derivative of the result. ---- */
#include <string.h>

typedef struct { double v, d; } rmcob_dual;
typedef double (*rmcob_taylor_fn)(const double *x, size_t n, void *ctx, double *out);

static rmcob_dual dl(const double *x, size_t k) { rmcob_dual r = {x[2 * k], x[2 * k + 1]}; return r; }
static rmcob_dual dk(double c) { rmcob_dual r = {c, 0.0}; return r; }
static rmcob_dual dadd(rmcob_dual a, rmcob_dual b) { rmcob_dual r = {a.v + b.v, a.d + b.d}; return r; }
static rmcob_dual dsub(rmcob_dual a, rmcob_dual b) { rmcob_dual r = {a.v - b.v, a.d - b.d}; return r; }
static rmcob_dual dmul(rmcob_dual a, rmcob_dual b) { rmcob_dual r = {a.v * b.v, a.v * b.d + a.d * b.v}; return r; }
static rmcob_dual ddiv(rmcob_dual a, rmcob_dual b) {
  rmcob_dual r = {a.v / b.v, (a.d * b.v - a.v * b.d) / (b.v * b.v)};
  return r;
}
static rmcob_dual dfun(rmcob_dual a, double f, double df) { rmcob_dual r = {f, df * a.d}; return r; }
static double fin(rmcob_dual r, double *out) { *out = r.d; return r.v; }

static double m_linear(const double *x, size_t n, void *ctx, double *out) {
  (void)n; (void)ctx;
  return fin(dsub(dadd(dl(x, 0), dmul(dk(2.0), dl(x, 1))), dmul(dk(3.0), dl(x, 2))), out);
}
static double m_product(const double *x, size_t n, void *ctx, double *out) {
  (void)n; (void)ctx;
  return fin(ddiv(dmul(dl(x, 0), dl(x, 1)), dl(x, 2)), out);
}
static double m_power(const double *x, size_t n, void *ctx, double *out) {
  (void)n; (void)ctx;
  rmcob_dual b = dl(x, 1), c = dl(x, 2);
  rmcob_dual sb = dfun(b, sqrt(b.v), 0.5 / sqrt(b.v));
  return fin(ddiv(dmul(dmul(dl(x, 0), dl(x, 0)), sb), dmul(dmul(c, c), c)), out);
}
static double m_decay(const double *x, size_t n, void *ctx, double *out) {
  (void)n; (void)ctx;
  rmcob_dual e = dmul(dl(x, 1), dl(x, 2));
  rmcob_dual neg = dsub(dk(0.0), e);
  return fin(dmul(dl(x, 0), dfun(neg, exp(neg.v), exp(neg.v))), out);
}
static double m_trig(const double *x, size_t n, void *ctx, double *out) {
  (void)n; (void)ctx;
  rmcob_dual a = dl(x, 0), b = dl(x, 1), p = dmul(a, b);
  rmcob_dual t = dmul(a, dfun(b, sin(b.v), cos(b.v)));
  return fin(dadd(t, dfun(p, cos(p.v), -sin(p.v))), out);
}
static double m_log_ratio(const double *x, size_t n, void *ctx, double *out) {
  (void)n; (void)ctx;
  rmcob_dual q = ddiv(dl(x, 0), dl(x, 1));
  return fin(dmul(dl(x, 2), dfun(q, log(q.v), 1.0 / q.v)), out);
}
static double m_gauge(const double *x, size_t n, void *ctx, double *out) {
  (void)n; (void)ctx;
  rmcob_dual one = dk(1.0), c = dl(x, 2);
  rmcob_dual top = dadd(dmul(dl(x, 0), dadd(one, dmul(dl(x, 1), c))), dl(x, 3));
  return fin(ddiv(top, dadd(one, dmul(dl(x, 4), c))), out);
}
static double m_product2(const double *x, size_t n, void *ctx, double *out) {
  (void)n; (void)ctx;
  return fin(dmul(dl(x, 0), dl(x, 1)), out);
}
static double m_first(const double *x, size_t n, void *ctx, double *out) {
  (void)n; (void)ctx;
  return fin(dl(x, 0), out);
}
static double m_square(const double *x, size_t n, void *ctx, double *out) {
  (void)n; (void)ctx;
  return fin(dmul(dl(x, 0), dl(x, 0)), out);
}

/* Write the address of the derivative model with the given name (the text before the first '/'; it
 * ends at '/' or a space) into *out; NULL for an unknown name. */
void rmcob_taylor_model(const char *name, void **out);
void rmcob_taylor_model(const char *name, void **out) {
  static const struct { const char *n; rmcob_taylor_fn f; } table[] = {
      {"linear", m_linear}, {"product", m_product}, {"power", m_power}, {"decay", m_decay},
      {"trig", m_trig}, {"log_ratio", m_log_ratio}, {"gauge", m_gauge}, {"product2", m_product2},
      {"first", m_first}, {"square", m_square}};
  size_t len = 0;
  *out = NULL;
  while (name[len] != '/' && name[len] != ' ' && name[len] != '\0') len++;
  for (size_t i = 0; i < sizeof table / sizeof table[0]; i++) {
    if (strlen(table[i].n) == len && strncmp(table[i].n, name, len) == 0) {
      memcpy(out, &table[i].f, sizeof table[i].f);
      return;
    }
  }
}
