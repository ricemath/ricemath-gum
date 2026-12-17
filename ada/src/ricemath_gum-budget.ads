with Ricemath_Gum.Dual_Numbers;

--  Float arithmetic and special values are outside SPARK proof.

generic
   with package N is new Ricemath_Gum.Numerics (<>);
   with package D is new Ricemath_Gum.Dual_Numbers (N);
package Ricemath_Gum.Budget with SPARK_Mode => Off is
   --  y = f (x); c_i = dy/dx_i; u_c from c and u (R, when Has_R, is the
   --  row-major correlation matrix and Nu must be all infinite);
   --  nu_eff by Welch-Satterthwaite; k = coverage factor (P, nu_eff);
   --  U = k u_c. Units: y, u_c and U of the model output, X and U_In of
   --  the inputs, Nu and P without unit. Errors in order: the errors of
   --  Sensitivity_Coefficients, then Invalid_Input "u", "nu", "p" (not
   --  finite or outside (0, 1)), "nu" (correlated inputs with finite nu),
   --  then the errors of the combine, welch and coverage functions;
   --  No_Value for a nonfinite U.
   procedure Uncertainty_Budget
     (Model       :
        not null access function (X : D.Dual_Array) return N.Dual;
      X, U_In, Nu : N.Real_Array;
      R           : N.Real_Array;
      Has_R       : Boolean;
      P           : N.Real;
      Work        : in out D.Dual_Array;
      C           : in out N.Real_Array;
      Result      : out N.Budget;
      Failure     : out Ricemath_Gum.Error);

   --  out_i = |c_i| u_i, in output units; returns u_c. Errors: Invalid_Input
   --  "c" (empty, nonfinite), "u" (wrong length, nonfinite, negative),
   --  "out" (wrong length); the errors of Combined_Standard_Uncertainty.
   function Uncertainty_Contributions
     (C, U : N.Real_Array; Output : in out N.Real_Array)
      return N.Real_Result;

   --  out_i = (c_i u_i)^2 / sum (c_j u_j)^2, no unit; returns u_c.
   --  Errors: as Uncertainty_Contributions; No_Value for u_c = 0.
   function Contribution_Shares
     (C, U : N.Real_Array; Output : in out N.Real_Array)
      return N.Real_Result;

   --  u_rel = sqrt (sum (p_i u_i / x_i)^2), no unit, for a product of
   --  powers x_i^p_i. Errors: Invalid_Input "p", "x" (wrong length,
   --  nonfinite, zero), "u"; No_Value for a nonfinite term.
   function Relative_Uncertainty_Power_Model
     (P, X, U : N.Real_Array) return N.Real_Result;
end Ricemath_Gum.Budget;
