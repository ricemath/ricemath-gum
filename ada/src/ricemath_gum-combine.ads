--  Float arithmetic and special values are outside SPARK proof.

generic
   with package N is new Ricemath_Gum.Numerics (<>);
package Ricemath_Gum.Combine with SPARK_Mode => Off is
   --  First-order propagation of uncertainty. A matrix is row-major:
   --  the entry of row I and column J is M (M'First + I * Dim + J).

   --  u_c = sqrt (sum_i (c_i u_i)^2), for uncorrelated inputs.
   --  C is in output unit per input unit. U is in the input unit.
   --  Errors: Invalid_Input "c" (empty or not finite), "u" (length, or
   --  not finite and at least 0). No_Value when a term or the result
   --  is above the largest finite value.
   function Combined_Standard_Uncertainty
     (C, U : N.Real_Array) return N.Real_Result;

   --  Result unit: output unit; C and U have the units stated above.
   --  u_c^2 = sum_i sum_j c_i c_j u_i u_j r_ij, R is the n x n
   --  correlation matrix. Errors: as above, and Invalid_Input "r"
   --  (length, not finite, outside [-1, 1], diagonal not 1, not
   --  symmetric). No_Value when R gives a negative variance.
   function Combined_Standard_Uncertainty_Correlated
     (C, U, R : N.Real_Array) return N.Real_Result;

   --  Result unit: output unit; C is in output unit per input unit.
   --  u_c^2 = sum_i sum_j c_i c_j v_ij, V is the n x n covariance
   --  matrix in unit(i) times unit(j). Errors: Invalid_Input "c",
   --  "v" (length, not finite, negative diagonal, not symmetric).
   --  No_Value when V gives a negative variance or the result is
   --  not finite.
   function Combined_Standard_Uncertainty_Covariance
     (C, V : N.Real_Array) return N.Real_Result;

   --  Output_ij = sum_p sum_q C_ip V_pq C_jq, in output(i)
   --  times output(j) units. V is in input(p) times input(q) units.
   --  Covariance matrix of M outputs: C holds M rows of n sensitivity
   --  coefficients, V is the n x n input covariance. Result in Output
   --  (M x M). Failure is Success, or: Invalid_Input "m", "c", "v",
   --  "out"; No_Value when a variance is negative or an entry is not
   --  finite.
   procedure Output_Covariance
     (C       : N.Real_Array;
      M       : Natural;
      V       : N.Real_Array;
      Output  : in out N.Real_Array;
      Failure : out Ricemath_Gum.Error);

   --  Output_ij = U_Y_ij / sqrt (U_Y_ii U_Y_jj), diagonal 1.
   --  Correlation of M outputs from their covariance U_Y (M x M).
   --  Unit: dimensionless. Failure is Success, or: Invalid_Input "m",
   --  "u_y", "out"; No_Value for a variance that is not positive or
   --  an entry that is not finite.
   procedure Output_Correlation
     (U_Y     : N.Real_Array;
      M       : Natural;
      Output  : in out N.Real_Array;
      Failure : out Ricemath_Gum.Error);
end Ricemath_Gum.Combine;
