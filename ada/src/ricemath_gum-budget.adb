with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Gum.Combine;
with Ricemath_Gum.Coverage;
with Ricemath_Gum.Results;
with Ricemath_Gum.Welch;

package body Ricemath_Gum.Budget is
   use N;
   package R_Of is new Ricemath_Gum.Results (N);
   package H is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Cb is new Ricemath_Gum.Combine (N);
   package Cv is new Ricemath_Gum.Coverage (N);
   package W is new Ricemath_Gum.Welch (N);

   function Check_Inputs (C, U, Output : Real_Array) return Real_Result;
   function Check_Inputs (C, U, Output : Real_Array) return Real_Result is
   begin
      if C'Length = 0 then
         return R_Of.Fail ("c", "must hold at least one value");
      elsif not (for all X of C => R_Of.Finite (X)) then
         return R_Of.Fail ("c", "each value must be finite");
      elsif U'Length /= C'Length then
         return R_Of.Fail ("u", "has the wrong length");
      elsif not (for all X of U => R_Of.Finite (X) and then X >= 0.0) then
         return
           R_Of.Fail ("u", "each value must be finite and at least 0");
      elsif Output'Length /= C'Length then
         return R_Of.Fail ("out", "has the wrong length");
      end if;
      return R_Of.Success_Of (0.0);
   end Check_Inputs;

   function Check_Rest
     (U_In, Nu : Real_Array; N_In : Natural; P : Real) return Real_Result;
   function Check_Rest
     (U_In, Nu : Real_Array; N_In : Natural; P : Real) return Real_Result
   is
   begin
      if U_In'Length /= N_In then
         return R_Of.Fail ("u", "has the wrong length");
      elsif not (for all V of U_In => R_Of.Finite (V) and then V >= 0.0)
      then
         return
           R_Of.Fail ("u", "each value must be finite and at least 0");
      elsif Nu'Length /= N_In then
         return R_Of.Fail ("nu", "has the wrong length");
      elsif not (for all V of Nu => V > 0.0) then
         return
           R_Of.Fail
             ("nu", "each value must be positive or positive infinity");
      elsif not R_Of.Finite (P) or else P <= 0.0 or else P >= 1.0 then
         return
           R_Of.Fail ("p", "must be finite and strictly between 0 and 1");
      end if;
      return R_Of.Success_Of (0.0);
   end Check_Rest;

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
      Failure     : out Ricemath_Gum.Error)
   is
      Y, Uc, Nu_Eff, K, Expanded : Real_Result;
      Infinite                   : Boolean;
      procedure Stop (Check : Real_Result);
      procedure Stop (Check : Real_Result) is
      begin
         Failure := Check.Failure;
      end Stop;
   begin
      Result := (others => 0.0);
      Failure := (Success, 0, 0, "");
      Y := D.Sensitivity_Coefficients (Model, X, Work, C);
      if Y.Kind /= Success then
         Stop (Y);
         return;
      end if;
      Uc := Check_Rest (U_In, Nu, X'Length, P);
      if Uc.Kind /= Success then
         Stop (Uc);
         return;
      end if;
      Infinite := (for all V of Nu => not R_Of.Finite (V));
      if Has_R and then not Infinite then
         Stop
           (R_Of.Fail
              ("nu",
               "correlated inputs require infinite degrees of freedom"));
         return;
      end if;
      Uc :=
        (if Has_R
         then Cb.Combined_Standard_Uncertainty_Correlated (C, U_In, R)
         else Cb.Combined_Standard_Uncertainty (C, U_In));
      if Uc.Kind /= Success then
         Stop (Uc);
         return;
      end if;
      Nu_Eff :=
        (if Infinite
         then R_Of.Success_Of (Infinity)
         else W.Effective_Degrees_Of_Freedom (C, U_In, Nu));
      if Nu_Eff.Kind /= Success then
         Stop (Nu_Eff);
         return;
      end if;
      K := Cv.Coverage_Factor (P, Nu_Eff.Value);
      if K.Kind /= Success then
         Stop (K);
         return;
      end if;
      Expanded := R_Of.Value_Of (K.Value * Uc.Value);
      if Expanded.Kind /= Success then
         Stop (Expanded);
         return;
      end if;
      Result :=
        (Y                             => Y.Value,
         Combined_Standard_Uncertainty => Uc.Value,
         Effective_Degrees_Of_Freedom  => Nu_Eff.Value,
         Coverage_Factor               => K.Value,
         Expanded_Uncertainty          => Expanded.Value);
   end Uncertainty_Budget;

   function Uncertainty_Contributions
     (C, U : N.Real_Array; Output : in out N.Real_Array)
      return N.Real_Result
   is
      Check : constant Real_Result := Check_Inputs (C, U, Output);
      Uc    : Real_Result;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      Uc := Cb.Combined_Standard_Uncertainty (C, U);
      if Uc.Kind /= Success then
         return Uc;
      end if;
      for I in 0 .. C'Length - 1 loop
         Output (Output'First + I) :=
           abs C (C'First + I) * U (U'First + I);
      end loop;
      return Uc;
   end Uncertainty_Contributions;

   function Contribution_Shares
     (C, U : N.Real_Array; Output : in out N.Real_Array)
      return N.Real_Result
   is
      Check     : constant Real_Result := Check_Inputs (C, U, Output);
      Uc        : Real_Result;
      M, Sum, T : Real := 0.0;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      Uc := Cb.Combined_Standard_Uncertainty (C, U);
      if Uc.Kind /= Success then
         return Uc;
      elsif Uc.Value <= 0.0 then
         return
           R_Of.No_Value_Failure
             ("zero uncertainty has no variance shares");
      end if;
      for I in 0 .. C'Length - 1 loop
         M := Real'Max (M, abs C (C'First + I) * U (U'First + I));
      end loop;
      for I in 0 .. C'Length - 1 loop
         T := abs C (C'First + I) * U (U'First + I) / M;
         Output (Output'First + I) := T * T;
         Sum := Sum + Output (Output'First + I);
      end loop;
      for I in Output'Range loop
         Output (I) := Output (I) / Sum;
      end loop;
      return Uc;
   end Contribution_Shares;

   function Power_Model_Inputs
     (P, X, U : N.Real_Array) return N.Real_Result;

   function Power_Model_Inputs
     (P, X, U : N.Real_Array) return N.Real_Result is
   begin
      if P'Length = 0 then
         return R_Of.Fail ("p", "must hold at least one value");
      elsif not (for all V of P => R_Of.Finite (V)) then
         return R_Of.Fail ("p", "each value must be finite");
      elsif X'Length /= P'Length then
         return R_Of.Fail ("x", "has the wrong length");
      elsif not (for all V of X => R_Of.Finite (V)) then
         return R_Of.Fail ("x", "each value must be finite");
      elsif (for some V of X => abs V <= 0.0) then
         return R_Of.Fail ("x", "each value must be nonzero");
      elsif U'Length /= P'Length then
         return R_Of.Fail ("u", "has the wrong length");
      elsif not (for all V of U => R_Of.Finite (V) and then V >= 0.0) then
         return
           R_Of.Fail ("u", "each value must be finite and at least 0");
      end if;
      return R_Of.Success_Of (0.0);
   end Power_Model_Inputs;

   function Relative_Uncertainty_Power_Model
     (P, X, U : N.Real_Array) return N.Real_Result
   is
      function Term (I : Natural) return Real
      is (abs (P (P'First + I) * U (U'First + I) / X (X'First + I)));
      M, Sum, T : Real := 0.0;
      Check     : Real_Result;
   begin
      Check := Power_Model_Inputs (P, X, U);
      if Check.Kind /= Success then
         return Check;
      end if;
      for I in 0 .. P'Length - 1 loop
         Check := R_Of.Value_Of (Term (I));
         if Check.Kind /= Success then
            return Check;
         end if;
         M := Real'Max (M, Check.Value);
      end loop;
      if M <= 0.0 then
         return R_Of.Success_Of (0.0);
      end if;
      for I in 0 .. P'Length - 1 loop
         Check := R_Of.Value_Of (Term (I));
         if Check.Kind /= Success then
            return Check;
         end if;
         T := Check.Value / M;
         Sum := Sum + T * T;
      end loop;
      return R_Of.Value_Of (M * H.Sqrt (Sum));
   end Relative_Uncertainty_Power_Model;
end Ricemath_Gum.Budget;
