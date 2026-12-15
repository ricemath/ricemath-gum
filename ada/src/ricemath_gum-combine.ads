--  Float arithmetic and special values are outside SPARK proof.

generic
   with package N is new Ricemath_Gum.Numerics (<>);
package Ricemath_Gum.Combine with SPARK_Mode => Off is
   --  Matrices are row-major. C has output/input units; U has input units.
   --  u_c = sqrt (sum_i (c_i u_i)^2), in output units.
   --  Errors: Invalid_Input "c" (empty, nonfinite), "u" (wrong length,
   --  nonfinite or negative); No_Value for nonfinite terms or result.
   function Combined_Standard_Uncertainty
     (C, U : N.Real_Array) return N.Real_Result;

   --  u_c^2 = sum_ij c_i c_j u_i u_j r_ij, in output units squared.
   --  R is dimensionless. Errors: as above, plus Invalid_Input "r"
   --  (wrong shape, nonfinite, outside [-1,1], diagonal not 1, asymmetric);
   --  No_Value for negative variance beyond rounding tolerance.
   function Combined_Standard_Uncertainty_Correlated
     (C, U, R : N.Real_Array) return N.Real_Result;

   --  u_c^2 = sum_ij c_i c_j v_ij, in output units squared.
   --  V has input(i)*input(j) units. Errors: Invalid_Input "c", "v"
   --  (wrong shape, nonfinite, negative diagonal, asymmetric);
   --  No_Value for negative variance or a nonfinite result.
   function Combined_Standard_Uncertainty_Covariance
     (C, V : N.Real_Array) return N.Real_Result;

   --  Output_ij = sum_pq C_ip V_pq C_jq, in output(i)*output(j) units.
   --  C is M by n; V is n by n in input(p)*input(q) units.
   --  Failure: Success, Invalid_Input "m", "c", "v", "out", or
   --  No_Value for negative variance or a nonfinite entry.
   procedure Output_Covariance
     (C       : N.Real_Array;
      M       : Natural;
      V       : N.Real_Array;
      Output  : in out N.Real_Array;
      Failure : out Ricemath_Gum.Error);

   --  Output_ij = U_Y_ij / sqrt (U_Y_ii U_Y_jj); diagonal 1; no unit.
   --  U_Y and Output are M by M. Failure: Success, Invalid_Input "m",
   --  "u_y", "out", or No_Value for nonpositive variance/nonfinite entry.
   procedure Output_Correlation
     (U_Y     : N.Real_Array;
      M       : Natural;
      Output  : in out N.Real_Array;
      Failure : out Ricemath_Gum.Error);
end Ricemath_Gum.Combine;
