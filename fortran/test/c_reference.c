/* Prints cases and the results of the C library, one per line: name, inputs, status, outputs.
 * The Fortran test reads this output and checks that the Fortran binding gives the same results. */
#include <stdint.h>
#include <stdio.h>

#include "ricemath_gum.h"

static void put(const double *v, size_t n) {
  for (size_t i = 0; i < n; i++) printf("%s%.17g", i ? "," : "", v[i]);
  if (n == 0) printf("-");
}

static void line(const char *name, const double *in, size_t n, int32_t status, const double *out, size_t m) {
  printf("%s\t", name);
  put(in, n);
  printf("\t%d\t", (int)status);
  put(out, m);
  printf("\n");
}

static void s1(const char *name, int32_t (*fn)(double, double *, rm_gum_error_detail *), double a) {
  double in[1] = {a}, o = 0.0;
  int32_t s = fn(a, &o, NULL);
  line(name, in, 1, s, &o, 1);
}

static void s2(const char *name, int32_t (*fn)(double, double, double *, rm_gum_error_detail *), double a,
               double b) {
  double in[2] = {a, b}, o = 0.0;
  int32_t s = fn(a, b, &o, NULL);
  line(name, in, 2, s, &o, 1);
}

static void s2u(const char *name, int32_t (*fn)(double, uint32_t, double *, rm_gum_error_detail *), double a,
                uint32_t m) {
  double in[2] = {a, (double)m}, o = 0.0;
  int32_t s = fn(a, m, &o, NULL);
  line(name, in, 2, s, &o, 1);
}

static void v2(const char *name,
               int32_t (*fn)(const double *, size_t, const double *, size_t, double *, rm_gum_error_detail *),
               const double *x, const double *y, size_t n) {
  double in[16], o = 0.0;
  for (size_t i = 0; i < n; i++) {
    in[i] = x[i];
    in[n + i] = y[i];
  }
  int32_t s = fn(x, n, y, n, &o, NULL);
  line(name, in, 2 * n, s, &o, 1);
}

static uint64_t counter_rng(void *ctx) {
  uint64_t *s = (uint64_t *)ctx;
  *s += 0x9E3779B97F4A7C15ULL;
  uint64_t z = *s;
  z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ULL;
  z = (z ^ (z >> 27)) * 0x94D049BB133111EBULL;
  return z ^ (z >> 31);
}

int main(void) {
  const double xa[] = {1.0, 2.0, 4.0, 3.5}, ya[] = {2.0, 2.5, 3.0, 5.0};
  const double c3[] = {1.0, -2.0, 0.5}, u3[] = {0.1, 0.2, 0.3}, u3n[] = {0.1, -0.2, 0.3};
  const double c2[] = {1.0, -2.0}, u2[] = {0.1, 0.2}, p2[] = {1.0, 2.0}, x2[] = {3.0, 4.0};
  double data[] = {1.0, 3.0, 2.0, 5.0, 4.0, 7.0, 6.0};
  double in8[8] = {1.0, 3.0, 2.0, 5.0, 4.0, 7.0, 6.0, 0.95};
  double in6[6] = {1.0, 2.0, 3.0, 4.0, 0.1, 0.2}, in4[4] = {1.0, -2.0, 0.1, 0.2};
  double o2[2], r = 0.0, o = 0.0, sample = 0.0, un = 0.0, bitsd[1];
  uint64_t seed = 12345, bits = 0x123456789abcdefULL;
  rm_gum_mc_summary_values sv;
  rm_gum_distribution d = {10.0, 0.5, 0.0, RM_GUM_DIST_NORMAL};
  float o32 = 0.0f;
  double in2[2], in1[1];
  int32_t s;

  s1("type_b_rectangular", rm_gum_type_b_rectangular, 0.5);
  s1("type_b_triangular", rm_gum_type_b_triangular, 0.5);
  s1("type_b_arcsine", rm_gum_type_b_arcsine, 0.5);
  s1("type_b_rectangular", rm_gum_type_b_rectangular, -1.0);
  s1("type_b_degrees_of_freedom", rm_gum_type_b_degrees_of_freedom, 0.25);
  s2("type_b_trapezoidal", rm_gum_type_b_trapezoidal, 0.5, 0.3);
  s2("type_b_curvilinear_trapezoidal", rm_gum_type_b_curvilinear_trapezoidal, 0.5, 0.1);
  s2("coverage_factor_trapezoidal", rm_gum_coverage_factor_trapezoidal, 0.95, 0.3);
  s2("coverage_probability_trapezoidal", rm_gum_coverage_probability_trapezoidal, 2.0, 0.3);
  s1("coverage_factor_arcsine", rm_gum_coverage_factor_arcsine, 0.95);
  s1("coverage_factor_arcsine", rm_gum_coverage_factor_arcsine, 1.5);
  s2u("coverage_region_probability", rm_gum_coverage_region_probability, 2.0, 3);
  s2u("coverage_region_factor", rm_gum_coverage_region_factor, 0.95, 3);
  s2("coverage_factor", rm_gum_coverage_factor, 0.95, 10.0);
  s2("student_t_cdf", rm_gum_student_t_cdf, 1.5, 7.0);
  s1("normal_cdf", rm_gum_normal_cdf, 1.25);
  s1("normal_quantile", rm_gum_normal_quantile, 0.975);
  s1("normal_quantile", rm_gum_normal_quantile, 2.0);
  v2("type_a_covariance_of_means", rm_gum_type_a_covariance_of_means, xa, ya, 4);
  v2("type_a_correlation", rm_gum_type_a_correlation, xa, ya, 4);
  v2("combined_standard_uncertainty", rm_gum_combined_standard_uncertainty, c3, u3, 3);
  v2("combined_standard_uncertainty", rm_gum_combined_standard_uncertainty, c3, u3n, 3);

  s = rm_gum_relative_uncertainty_power_model(p2, 2, x2, 2, u2, 2, &r, NULL);
  line("relative_uncertainty_power_model", in6, 6, s, &r, 1);
  s = rm_gum_uncertainty_contributions(c2, 2, u2, 2, o2, 2, &r, NULL);
  {
    double all[3] = {o2[0], o2[1], r};
    line("uncertainty_contributions", in4, 4, s, all, 3);
  }
  s = rm_gum_contribution_shares(c2, 2, u2, 2, o2, 2, &r, NULL);
  {
    double all[3] = {o2[0], o2[1], r};
    line("contribution_shares", in4, 4, s, all, 3);
  }
  s = rm_gum_mc_summary(data, 7, 0.95, &sv, NULL);
  {
    double all[6] = {sv.mean, sv.standard_uncertainty, sv.symmetric_low, sv.symmetric_high, sv.shortest_low,
                     sv.shortest_high};
    line("mc_summary", in8, 8, s, all, 6);
  }
  s = rm_gum_uniform_open(bits, &un, NULL);
  bitsd[0] = (double)(bits >> 11);
  line("uniform_open", bitsd, 1, s, &un, 1);
  s = rm_gum_sample(&d, counter_rng, &seed, &sample, NULL);
  {
    double a[3] = {10.0, 0.5, 12345.0};
    line("sample", a, 3, s, &sample, 1);
  }
  s = rm_gum_coverage_factor_f32(0.95f, 10.0f, &o32, NULL);
  in2[0] = (double)0.95f;
  in2[1] = 10.0;
  o = (double)o32;
  line("coverage_factor_f32", in2, 2, s, &o, 1);
  s = rm_gum_type_b_rectangular_f32(0.5f, &o32, NULL);
  in1[0] = 0.5;
  o = (double)o32;
  line("type_b_rectangular_f32", in1, 1, s, &o, 1);
  return 0;
}
