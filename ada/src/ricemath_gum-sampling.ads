with Interfaces;

--  Float arithmetic and special values are outside SPARK proof.

generic
   with package N is new Ricemath_Gum.Numerics (<>);
package Ricemath_Gum.Sampling with SPARK_Mode => Off is
   --  The source of random words: each call gives the next 64 bits.
   type Word_Source is
     access function return Interfaces.Unsigned_64;

   --  (high bits + 1/2) / 2^m in (0,1), exact; m = 53 or 24; no errors.
   function Uniform_Open (Bits : Interfaces.Unsigned_64) return N.Real;

   --  One draw of the distribution, in the units of its parameters.
   --  Errors in Rust order: Invalid_Input "mean", "standard_deviation",
   --  "lower", "mode", "upper", "scale", "degrees_of_freedom";
   --  No_Value for a result that is not finite; No_Convergence if the
   --  gamma sampler needs more than 1000 rounds.
   function Sample
     (D    : N.Distribution;
      Next : not null access function return Interfaces.Unsigned_64)
      return N.Real_Result;
end Ricemath_Gum.Sampling;
