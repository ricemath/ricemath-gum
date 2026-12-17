--  Float arithmetic and special values are outside SPARK proof.

generic
   with package N is new Ricemath_Gum.Numerics (<>);
package Ricemath_Gum.Welch with SPARK_Mode => Off is
   --  nu_eff = (sum (c_i u_i)^2)^2 / sum ((c_i u_i)^4 / nu_i), terms
   --  scaled by the largest |c_i u_i|. C has output/input units, U input
   --  units, Nu no unit. Errors in order: Invalid_Input "c" (empty,
   --  nonfinite), "u" (wrong length, nonfinite, negative), "nu" (wrong
   --  length, not positive); No_Value for a zero or overflowing result.
   function Effective_Degrees_Of_Freedom
     (C, U, Nu : N.Real_Array) return N.Real_Result;

   --  nu = 1 / (2 r^2), r = relative uncertainty (no unit); r = 0 gives
   --  infinity. Errors: Invalid_Input "relative_uncertainty" (not finite,
   --  negative); No_Value on overflow.
   function Type_B_Degrees_Of_Freedom
     (Relative_Uncertainty : N.Real) return N.Real_Result;

   --  u = a / sqrt 3, a the half-width in the unit of the quantity.
   --  Errors: Invalid_Input "half_width" (not finite, negative).
   function Type_B_Rectangular (Half_Width : N.Real) return N.Real_Result;

   --  u = a / sqrt 6. Errors: as Type_B_Rectangular.
   function Type_B_Triangular (Half_Width : N.Real) return N.Real_Result;

   --  u = a / sqrt 2. Errors: as Type_B_Rectangular.
   function Type_B_Arcsine (Half_Width : N.Real) return N.Real_Result;

   --  u = a sqrt ((1 + beta^2) / 6); beta has no unit. Errors:
   --  Invalid_Input "half_width", then "beta" (not finite, outside 0 .. 1).
   function Type_B_Trapezoidal
     (Half_Width, Beta : N.Real) return N.Real_Result;

   --  u = a sqrt (1/3 + (d/a)^2 / 9); d has the unit of a. Errors:
   --  Invalid_Input "half_width", then "d" (not finite, outside 0 .. a).
   function Type_B_Curvilinear_Trapezoidal
     (Half_Width, D : N.Real) return N.Real_Result;
end Ricemath_Gum.Welch;
