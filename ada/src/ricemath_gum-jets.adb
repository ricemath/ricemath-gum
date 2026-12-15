with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Gum.Jets is
   package H is new Ada.Numerics.Generic_Elementary_Functions (Real);
   type Powers is array (Jet_Coefficients'Range) of Natural;
   S_Pow : constant Powers := [0, 1, 0, 2, 1, 0, 3, 2, 1, 0];
   T_Pow : constant Powers := [0, 0, 1, 0, 1, 2, 0, 1, 2, 3];
   function Finite (V : Real) return Boolean
   is (abs V <= Real'Last);
   function Constant_Jet (V : Real) return Jet is
      R : Jet := (Coefficients => [others => 0.0]);
   begin
      R.Coefficients (0) := V;
      return R;
   end Constant_Jet;
   function "+" (A, B : Jet) return Jet is
      R : Jet;
   begin
      for K in R.Coefficients'Range loop
         R.Coefficients (K) := A.Coefficients (K) + B.Coefficients (K);
      end loop;
      return R;
   end "+";
   function "-" (A, B : Jet) return Jet is
      R : Jet;
   begin
      for K in R.Coefficients'Range loop
         R.Coefficients (K) := A.Coefficients (K) - B.Coefficients (K);
      end loop;
      return R;
   end "-";
   function "-" (A : Jet) return Jet is
      R : Jet;
   begin
      for K in R.Coefficients'Range loop
         R.Coefficients (K) := -A.Coefficients (K);
      end loop;
      return R;
   end "-";
   function "*" (A, B : Jet) return Jet is
      R : Jet := Constant_Jet (0.0);
   begin
      for P in R.Coefficients'Range loop
         for Q in R.Coefficients'Range loop
            for Dest in R.Coefficients'Range loop
               if S_Pow (Dest) = S_Pow (P) + S_Pow (Q)
                 and then T_Pow (Dest) = T_Pow (P) + T_Pow (Q)
               then
                  R.Coefficients (Dest) :=
                    R.Coefficients (Dest)
                    + A.Coefficients (P) * B.Coefficients (Q);
               end if;
            end loop;
         end loop;
      end loop;
      return R;
   end "*";
   --  Arguments: g(a), g'(a), g''(a)/2, g'''(a)/6.
   function Compose (A : Jet; V, F1, F2, F3 : Real) return Jet;
   function Compose (A : Jet; V, F1, F2, F3 : Real) return Jet is
      D      : Jet := A;
      Square : Jet;
      Cube   : Jet;
      R      : Jet := Constant_Jet (V);
   begin
      D.Coefficients (0) := 0.0;
      Square := D * D;
      Cube := Square * D;
      for K in 1 .. 9 loop
         R.Coefficients (K) :=
           F1
           * D.Coefficients (K)
           + F2 * Square.Coefficients (K)
           + F3 * Cube.Coefficients (K);
      end loop;
      return R;
   end Compose;
   function Reciprocal (A : Jet) return Jet;
   function Reciprocal (A : Jet) return Jet is
      R : constant Real := 1.0 / Value (A);
   begin
      return Compose (A, R, -R * R, R * R * R, -R * R * R * R);
   end Reciprocal;
   function "/" (A, B : Jet) return Jet
   is (A * Reciprocal (B));
   function Sqrt_Of (V : Real) return Real
   is (if V >= 0.0 then H.Sqrt (V) else NaN);
   function Exp_Of (V : Real) return Real;
   function Exp_Of (V : Real) return Real is
   begin
      return H.Exp (V);
   exception
      when Constraint_Error =>
         return Infinity;
   end Exp_Of;
   function Ln_Of (V : Real) return Real
   is (if V > 0.0 then H.Log (V) elsif V = 0.0 then -Infinity else NaN);
   function Sin_Of (V : Real) return Real
   is (if Finite (V) then H.Sin (V) else NaN);
   function Cos_Of (V : Real) return Real
   is (if Finite (V) then H.Cos (V) else NaN);
   function Sqrt (A : Jet) return Jet is
      V  : constant Real := Value (A);
      S  : constant Real := Sqrt_Of (V);
      F1 : constant Real := Half / S;
      F2 : constant Real := -F1 / (4.0 * V);
   begin
      return Compose (A, S, F1, F2, -F2 / (Two * V));
   end Sqrt;
   function Exp (A : Jet) return Jet is
      V : constant Real := Exp_Of (Value (A));
   begin
      return Compose (A, V, V, V * Half, V / 6.0);
   end Exp;
   function Ln (A : Jet) return Jet is
      V : constant Real := Value (A);
      R : constant Real := 1.0 / V;
   begin
      return Compose (A, Ln_Of (V), R, -R * R * Half, R * R * R / 3.0);
   end Ln;
   function Sin (A : Jet) return Jet is
      V : constant Real := Value (A);
   begin
      return
        Compose
          (A,
           Sin_Of (V),
           Cos_Of (V),
           -Sin_Of (V) * Half,
           -Cos_Of (V) / 6.0);
   end Sin;
   function Cos (A : Jet) return Jet is
      V : constant Real := Value (A);
   begin
      return
        Compose
          (A,
           Cos_Of (V),
           -Sin_Of (V),
           -Cos_Of (V) * Half,
           Sin_Of (V) / 6.0);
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
   function Powi (A : Jet; K : Integer) return Jet is
      V  : constant Real := Value (A);
      KR : constant Real := Real (Long_Float (K));
      function Derivative (Order : Natural) return Real;
      function Derivative (Order : Natural) return Real is
         Factor : Real := 1.0;
      begin
         if K >= 0 and then K < Order then
            return 0.0;
         end if;
         for L in 0 .. Order - 1 loop
            Factor := Factor * (KR - Real (L));
         end loop;
         return
           Factor * Power (V, Real (Long_Float (K) - Long_Float (Order)));
      end Derivative;
   begin
      if K = 0 then
         return Constant_Jet (1.0);
      end if;
      return
        Compose
          (A,
           Power (V, KR),
           Derivative (1),
           Derivative (2) * Half,
           Derivative (3) / 6.0);
   end Powi;
   function Mixed_Derivatives
     (Model : not null access function (X : Jet_Array) return Jet;
      X     : Real_Array;
      I, J  : Natural;
      Work  : in out Jet_Array) return Derivatives_Result
   is
      function Fail (Name, Reason : String) return Derivatives_Result
      is (Invalid_Input,
          Name'Length,
          Reason'Length,
          Invalid (Name, Reason));
      Reason  : constant String := "a derivative field is not finite";
      Factors : constant Real_Array (0 .. 9) :=
        [1.0, 1.0, 1.0, 2.0, 1.0, 2.0, 6.0, 2.0, 2.0, 6.0];
      F       : Real_Array (0 .. 9);
   begin
      if X'Length = 0 then
         return Fail ("x", "must hold at least one value");
      elsif not (for all V of X => Finite (V)) then
         return Fail ("x", "each value must be finite");
      elsif I >= X'Length then
         return Fail ("i", "must be less than the input length");
      elsif J >= X'Length then
         return Fail ("j", "must be less than the input length");
      elsif Work'Length /= X'Length then
         return Fail ("work", "has the wrong length");
      end if;
      for K in 0 .. X'Length - 1 loop
         Work (Work'First + K) := Constant_Jet (X (X'First + K));
         if K = I then
            Work (Work'First + K).Coefficients (1) := 1.0;
         end if;
         if K = J then
            Work (Work'First + K).Coefficients (2) := 1.0;
         end if;
      end loop;
      F := Model (Work).Coefficients;
      for K in F'Range loop
         F (K) := F (K) * Factors (K);
         if not Finite (F (K)) then
            return (No_Value, 0, Reason'Length, No_Value_Error (Reason));
         end if;
      end loop;
      return
        (Success,
         0,
         0,
         (F (0),
          F (1),
          F (2),
          F (3),
          F (4),
          F (5),
          F (6),
          F (7),
          F (8),
          F (9)));
   end Mixed_Derivatives;
end Ricemath_Gum.Jets;
