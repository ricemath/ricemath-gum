--  Float arithmetic and special values are outside SPARK proof.

generic
   with package N is new Ricemath_Gum.Numerics (<>);
package Ricemath_Gum.Student_T with SPARK_Mode => Off is
   --  ln Gamma(x) for x > 0, dimensionless: shift to x >= 12, then the
   --  Stirling series. The Rust code calls a libm function here.
   function Ln_Gamma (X : Long_Float) return Long_Float;

   --  ln (1 + x), dimensionless, accurate for small x.
   function Ln_1p (X : Long_Float) return Long_Float;

   --  P(T <= t) for Student's t with nu degrees of freedom, in 0 .. 1.
   --  The tail comes from the incomplete beta fraction in compensated
   --  arithmetic; the work is done in Long_Float for both types.
   --  Errors in order: Invalid_Input "t" (NaN), "nu" (not finite or not
   --  positive); No_Convergence "incomplete beta fraction" after 1000
   --  terms; No_Value if the result is not finite.
   function Student_T_Cdf (T, Nu : N.Real) return N.Real_Result;

   --  The t with P(T <= t) = p, same units as t. Newton steps on the
   --  logarithm of the tail inside a bisection bracket.
   --  Errors in order: Invalid_Input "p" (not finite or not in (0,1)),
   --  "nu"; No_Value "quantile overflows"; No_Convergence "quantile
   --  iteration" after 200 steps or "incomplete beta fraction".
   function Student_T_Quantile (P, Nu : N.Real) return N.Real_Result;
end Ricemath_Gum.Student_T;
