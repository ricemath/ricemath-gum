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
