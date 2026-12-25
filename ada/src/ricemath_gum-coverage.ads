--  Float arithmetic and special values are outside SPARK proof.

generic
   with package N is new Ricemath_Gum.Numerics (<>);
package Ricemath_Gum.Coverage with SPARK_Mode => Off is
   --  k = -t_q(nu) with q = (1 - p)/2, dimensionless; nu = +inf uses the
   --  normal quantile. Errors in order: Invalid_Input "p" (not finite or
   --  not in (0,1)), "nu" (NaN or not positive); then the errors of the
   --  quantile; No_Value if the result is not finite.
   function Coverage_Factor (P, Nu : N.Real) return N.Real_Result;

   --  U = k u_c, in the units of u_c. Errors in order: Invalid_Input
   --  "u_c" (not finite or negative); the errors of Coverage_Factor;
   --  No_Value if the result is not finite.
   function Expanded_Uncertainty
     (U_C, P, Nu : N.Real) return N.Real_Result;

   --  p = 1 - 2 F(-k), dimensionless; nu = +inf uses the normal cdf.
   --  Errors in order: Invalid_Input "k" (NaN or negative), "nu" (NaN or
   --  not positive); the errors of the cdf, where "t" or "z" is named
   --  "k"; No_Value if the result is not finite.
   function Coverage_Probability (K, Nu : N.Real) return N.Real_Result;

   --  P(chi2_m <= k^2): a normal m-output vector lies in the region of
   --  factor k, dimensionless; k = +inf gives 1, k = 0 gives 0.
   --  Errors in order: Invalid_Input "k" (NaN or negative), "m" (not in
   --  1 .. 100); No_Value if the result is not finite.
   function Coverage_Region_Probability
     (K : N.Real; M : Natural) return N.Real_Result;

   --  k for the trapezoidal distribution with ratio beta in 0 .. 1,
   --  dimensionless, in units of the standard deviation.
   --  Errors in order: Invalid_Input "p", "beta".
   function Coverage_Factor_Trapezoidal
     (P, Beta : N.Real) return N.Real_Result;

   --  p for k and beta. Errors in order: Invalid_Input "k" (NaN or
   --  negative), "beta" (not finite or outside 0 .. 1).
   function Coverage_Probability_Trapezoidal
     (K, Beta : N.Real) return N.Real_Result;

   --  k = sqrt 2 sin (p pi/2) for the arcsine distribution.
   --  Errors: Invalid_Input "p" (not finite or not in (0,1)).
   function Coverage_Factor_Arcsine (P : N.Real) return N.Real_Result;
end Ricemath_Gum.Coverage;
