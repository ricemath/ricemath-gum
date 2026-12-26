--  Float arithmetic and special values are outside SPARK proof.

generic
   with package N is new Ricemath_Gum.Numerics (<>);
package Ricemath_Gum.Normal with SPARK_Mode => Off is
   --  erfc(x) in Long_Float, for the region probability; no checks.
   --  The recursion is part of the method: one step, erfc(-x) = 2 - erfc(x).
   pragma
     Annotate
       (gnatcheck,
        Exempt_On,
        "Recursive_Subprograms",
        "one bounded reflection step for negative x");
   function Erfc (X : Long_Float) return Long_Float;
   pragma Annotate (gnatcheck, Exempt_Off, "Recursive_Subprograms");

   --  Phi(z) = erfc(-z/sqrt(2))/2, dimensionless; -inf gives 0, +inf 1.
   --  Errors: Invalid_Input "z" if z is NaN; No_Value if not finite.
   function Normal_Cdf (Z : N.Real) return N.Real_Result;

   --  The x with Phi(x) = p, dimensionless, by Newton steps in the
   --  smaller tail with a bisection bracket; p = 1/2 gives 0.
   --  Errors: Invalid_Input "p" unless finite and in (0,1);
   --  No_Convergence after 100 steps.
   function Normal_Quantile (P : N.Real) return N.Real_Result;
end Ricemath_Gum.Normal;
