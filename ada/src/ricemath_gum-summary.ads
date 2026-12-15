--  Float arithmetic and special values are outside SPARK proof.

generic
   with package N is new Ricemath_Gum.Numerics (<>);
package Ricemath_Gum.Summary with SPARK_Mode => Off is
   --  An unsigned 32-bit count, as the Rust u32 of the counts.
   subtype Count is Long_Long_Integer range 0 .. 2**32 - 1;

   --  Mean m = sum x / n; s = sqrt (sum (x - m)^2 / (n - 1));
   --  u = s / sqrt n; nu = n - 1. Sums are compensated. Units of x.
   --  Errors: Invalid_Input "values" (fewer than two values, nonfinite);
   --  No_Value for a nonfinite result.
   procedure Type_A_Evaluation
     (Values  : N.Real_Array;
      Result  : out N.Type_A;
      Failure : out Ricemath_Gum.Error);

   --  cov (mx, my) = sum (x - mx)(y - my) / (n (n - 1)), in units of x
   --  times units of y. Errors: Invalid_Input "x" (fewer than two values,
   --  nonfinite), "y" (wrong length, nonfinite); No_Value if not finite.
   function Type_A_Covariance_Of_Means
     (X, Y : N.Real_Array) return N.Real_Result;

   --  r = cov (mx, my) / (u (mx) u (my)), clamped to [-1, 1]; no unit.
   --  Errors: as above; No_Value if a mean has zero uncertainty.
   function Type_A_Correlation (X, Y : N.Real_Array) return N.Real_Result;

   --  U32_Floor: floor of V as a count; Found is False when V is not
   --  finite, is negative or is above the count range.
   procedure U32_Floor
     (V : Long_Float; Result : out Count; Found : out Boolean);

   --  q = floor (p m + 0.5), r = ceil ((m - q) / 2) with r >= 1 and
   --  r + q <= m. Errors: Invalid_Input "values" (too few values for p).
   procedure Coverage_Counts
     (M       : Count;
      P       : Long_Float;
      Q, R    : out Count;
      Failure : out Ricemath_Gum.Error);

   --  Sorts Values. Mean, u = sqrt (sum (y - mean)^2 / (m - 1)), the
   --  symmetric interval (sorted y_r, y_(r+q)) and the shortest interval
   --  of q values with coverage p. Units of the values; p has no unit.
   --  Errors: Invalid_Input "values" (nonfinite, too few values for p),
   --  "p" (not finite or outside (0, 1)); No_Value for a bad result.
   procedure Mc_Summary
     (Values  : in out N.Real_Array;
      P       : N.Real;
      Result  : out N.Mc_Summary;
      Failure : out Ricemath_Gum.Error);

   --  Delta = 0.5 * 10^(e - digits + 1), e the decimal exponent of u_mc
   --  rounded to the digits. d_low = |y - U - low|, d_high = |y + U - high|;
   --  passed if both are at most delta. Units of y.
   --  Errors: Invalid_Input "y", "u_expanded", "low", "high", "u_mc",
   --  "significant_digits" (outside 1 .. 6), in this order.
   procedure Gum_Validation
     (Y, U_Expanded, Low, High, U_Mc : N.Real;
      Significant_Digits             : Natural;
      Result                         : out N.Gum_Validation;
      Failure                        : out Ricemath_Gum.Error);

   --  Values holds trials of M outputs, row-major. Estimate_i is the mean
   --  of column i; Covariance_ij is the sample covariance, in output
   --  units. Errors: Invalid_Input "values", "m", "estimate",
   --  "covariance"; No_Value for a nonfinite entry.
   procedure Mc_Multivariate_Summary
     (Values     : N.Real_Array;
      M          : Natural;
      Estimate   : in out N.Real_Array;
      Covariance : in out N.Real_Array;
      Failure    : out Ricemath_Gum.Error);

   --  The factor k_q such that a fraction p of the trials has Mahalanobis
   --  distance at most k_q, from a Cholesky factor of Covariance. Work
   --  holds M*M + trials values. No unit. Errors: Invalid_Input "values",
   --  "m", "estimate", "covariance", "p", "work"; No_Value if the
   --  covariance is not positive definite.
   function Mc_Coverage_Region_Factor
     (Values     : N.Real_Array;
      M          : Natural;
      Estimate   : N.Real_Array;
      Covariance : N.Real_Array;
      P          : N.Real;
      Work       : in out N.Real_Array) return N.Real_Result;
end Ricemath_Gum.Summary;
