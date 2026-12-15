with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Gum.Results;

package body Ricemath_Gum.Second_Order is
   use N;
   package R is new Ricemath_Gum.Results (N);
   package H is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Check
     (X, U : Real_Array; Work : J.Jet_Array) return Real_Result;
   function Failure_Of (Got : J.Derivatives_Result) return Real_Result;

   function Check
     (X, U : Real_Array; Work : J.Jet_Array) return Real_Result is
   begin
      if X'Length = 0 then
         return R.Fail ("x", "must hold at least one value");
      elsif not (for all V of X => R.Finite (V)) then
         return R.Fail ("x", "each value must be finite");
      elsif U'Length /= X'Length then
         return R.Fail ("u", "has the wrong length");
      elsif not (for all V of U => R.Finite (V) and then V >= Zero) then
         return R.Fail ("u", "each value must be finite and at least 0");
      elsif Work'Length /= X'Length then
         return R.Fail ("work", "has the wrong length");
      end if;
      return R.Success_Of (Zero);
   end Check;

   function Failure_Of (Got : J.Derivatives_Result) return Real_Result
   is (if Got.Kind = Invalid_Input
       then
         (Invalid_Input, Got.Name_Length, Got.Reason_Length, Got.Failure)
       elsif Got.Kind = No_Value
       then (No_Value, 0, Got.Reason_Length, Got.Failure)
       else (No_Convergence, 0, Got.Reason_Length, Got.Failure));

   function Second_Order_Standard_Uncertainty
     (Model : not null access function (X : J.Jet_Array) return Jet;
      X, U  : Real_Array;
      Work  : in out J.Jet_Array) return Real_Result
   is
      Checked       : constant Real_Result := Check (X, U, Work);
      First, Second : Real := Zero;
      C_I, Ui2, Uj2 : Real;
      Got           : J.Derivatives_Result;
   begin
      if Checked.Kind /= Success then
         return Checked;
      end if;
      for I in 0 .. U'Length - 1 loop
         Ui2 := U (U'First + I) * U (U'First + I);
         C_I := Zero;
         for K in 0 .. U'Length - 1 loop
            Got := J.Mixed_Derivatives (Model, X, I, K, Work);
            if Got.Kind /= Success then
               return Failure_Of (Got);
            end if;
            if I = K then
               C_I := Got.Data.D_I;
            end if;
            Uj2 := U (U'First + K) * U (U'First + K);
            Second :=
              Second
              + (Got.Data.D_IJ
                 * Got.Data.D_IJ
                 / Two
                 + Got.Data.D_I * Got.Data.D_IJJ)
                * Ui2
                * Uj2;
         end loop;
         First := First + C_I * C_I * Ui2;
      end loop;
      if First + Second < Zero then
         return
           R.No_Value_Failure ("the second-order variance is negative");
      end if;
      return R.Value_Of (H.Sqrt (First + Second));
   end Second_Order_Standard_Uncertainty;
end Ricemath_Gum.Second_Order;
