with Interfaces;

--  Float arithmetic and special values are outside SPARK proof.

generic
   with package N is new Ricemath_Gum.Numerics (<>);
package Ricemath_Gum.Monte_Carlo with SPARK_Mode => Off is
   type Distribution_Array is array (Natural range <>) of N.Distribution;

   --  One trial draws each input, then y = model (x). Values receives one
   --  y for each trial; the summary is Mc_Summary (Values, P), in the unit
   --  of y. P has no unit. Errors in order: Invalid_Input "inputs" (empty),
   --  "x" (length differs from Inputs), "p" (not finite or outside (0, 1));
   --  the errors of Sample; No_Value for a nonfinite y; the errors of
   --  Mc_Summary.
   procedure Monte_Carlo_Fixed
     (Model   : not null access function (X : N.Real_Array) return N.Real;
      Inputs  : Distribution_Array;
      Next    : not null access function return Interfaces.Unsigned_64;
      P       : N.Real;
      X       : in out N.Real_Array;
      Values  : in out N.Real_Array;
      Result  : out N.Mc_Summary;
      Failure : out Ricemath_Gum.Error);

   --  Inputs are normal with mean Mean and covariance V (row-major,
   --  Mean units squared); x = mean + L z, L the Cholesky factor of V.
   --  Work holds n*n + 2 n values. Errors in order: Invalid_Input "mean"
   --  (empty, nonfinite), "v" (wrong length, nonfinite, asymmetric,
   --  negative diagonal), "p", "work"; No_Value if V is not positive
   --  semidefinite or y is nonfinite; the errors of Mc_Summary.
   procedure Monte_Carlo_Fixed_Correlated
     (Model   : not null access function (X : N.Real_Array) return N.Real;
      Mean, V : N.Real_Array;
      Next    : not null access function return Interfaces.Unsigned_64;
      P       : N.Real;
      Work    : in out N.Real_Array;
      Values  : in out N.Real_Array;
      Result  : out N.Mc_Summary;
      Failure : out Ricemath_Gum.Error);

   --  Batches of M = 10000 (more when 100 trials cannot lie outside the
   --  interval) trials until twice the standard deviation of the mean,
   --  the standard uncertainty and the symmetric limits, from the batch
   --  values, is at most the tolerance 0.5 * 10^(e - digits + 1), with e
   --  the decimal exponent of u. Digits has no unit. Errors in order:
   --  as Monte_Carlo_Fixed, Invalid_Input "significant_digits" (outside
   --  1 .. 15); No_Convergence when Values cannot hold another batch.
   procedure Monte_Carlo_Adaptive
     (Model              :
        not null access function (X : N.Real_Array) return N.Real;
      Inputs             : Distribution_Array;
      Next               :
        not null access function return Interfaces.Unsigned_64;
      P                  : N.Real;
      Significant_Digits : Natural;
      X                  : in out N.Real_Array;
      Values             : in out N.Real_Array;
      Result             : out N.Mc_Result;
      Failure            : out Ricemath_Gum.Error);
end Ricemath_Gum.Monte_Carlo;
