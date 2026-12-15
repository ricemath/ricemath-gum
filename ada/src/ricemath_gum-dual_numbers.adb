with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Gum.Dual_Numbers is
   package H is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function "/" (A, B : Dual) return Dual is
      V : constant Real := A.Value / B.Value;
   begin
      return (V, (A.Derivative - V * B.Derivative) / B.Value);
   end "/";
   function Sqrt (A : Dual) return Dual is
      V : Real;
   begin
      V := (if A.Value >= 0.0 then H.Sqrt (A.Value) else NaN);
      return (V, A.Derivative / (2.0 * V));
   end Sqrt;
   function Exp (A : Dual) return Dual is
      V : Real;
   begin
      V := H.Exp (A.Value);
      return (V, V * A.Derivative);
   exception
      when Constraint_Error =>
         return (Infinity, Infinity * A.Derivative);
   end Exp;
   function Ln (A : Dual) return Dual is
      V : constant Real :=
        (if A.Value > 0.0
         then H.Log (A.Value)
         elsif A.Value = 0.0
         then -Infinity
         else NaN);
   begin
      return (V, A.Derivative / A.Value);
   end Ln;
   function Sin (A : Dual) return Dual is
   begin
      if not (abs A.Value <= Real'Last) then
         return (NaN, NaN);
      end if;
      return (H.Sin (A.Value), H.Cos (A.Value) * A.Derivative);
   end Sin;
   function Cos (A : Dual) return Dual is
   begin
      if not (abs A.Value <= Real'Last) then
         return (NaN, NaN);
      end if;
      return (H.Cos (A.Value), -H.Sin (A.Value) * A.Derivative);
   end Cos;
   function Power (A, K : Real) return Real;
   function Power (A, K : Real) return Real is
      Negative : constant Boolean :=
        Real'Copy_Sign (1.0, A) < 0.0
        and then Real'Remainder (K, 2.0) /= 0.0;
      V        : Real;
   begin
      if K = 0.0 or else A = 1.0 then
         return 1.0;
      elsif A = 0.0 then
         V := (if K > 0.0 then 0.0 else Infinity);
         return (if Negative then -V else V);
      end if;
      V := H."**" (abs A, K);
      return (if Negative then -V else V);
   exception
      when Constraint_Error =>
         return (if Negative then -Infinity else Infinity);
   end Power;
   function Powi (A : Dual; K : Integer) return Dual is
      K64 : constant Long_Float := Long_Float (K);
      D   : constant Real :=
        (if K = 0
         then 0.0
         else
           Real (K64) * Power (A.Value, Real (K64 - 1.0)) * A.Derivative);
   begin
      return (Power (A.Value, Real (K64)), D);
   end Powi;
   function Sensitivity_Coefficients
     (Model : not null access function (X : Dual_Array) return Dual;
      X     : Real_Array;
      Work  : in out Dual_Array;
      C     : in out Real_Array) return Real_Result
   is
      function Fail (Name, Reason : String) return Real_Result
      is (Invalid_Input,
          Name'Length,
          Reason'Length,
          Invalid (Name, Reason));
      Reason : constant String :=
        "the result is not a finite value of the type";
      Y      : Real := 0.0;
   begin
      if X'Length = 0 then
         return Fail ("x", "must hold at least one value");
      elsif not (for all V of X => abs V <= Real'Last) then
         return Fail ("x", "each value must be finite");
      elsif Work'Length /= X'Length then
         return Fail ("work", "has the wrong length");
      elsif C'Length /= X'Length then
         return Fail ("c", "has the wrong length");
      end if;
      for I in 0 .. X'Length - 1 loop
         for J in 0 .. X'Length - 1 loop
            Work (Work'First + J) :=
              (X (X'First + J), (if I = J then 1.0 else 0.0));
         end loop;
         declare
            Result : constant Dual := Model (Work);
         begin
            if not (abs Result.Value <= Real'Last)
              or else not (abs Result.Derivative <= Real'Last)
            then
               return
                 (No_Value, 0, Reason'Length, No_Value_Error (Reason));
            end if;
            Y := Result.Value;
            C (C'First + I) := Result.Derivative;
         end;
      end loop;
      return (Success, 0, 0, Y);
   end Sensitivity_Coefficients;
end Ricemath_Gum.Dual_Numbers;
