package body Ricemath_Gum.Float_Helpers is
   function Sqrt (X : Real) return Real is
   begin
      return (if X < 0.0 then N.NaN else Math.Sqrt (X));
   end Sqrt;
   function Exp (X : Real) return Real is
   begin
      return Math.Exp (X);
   exception
      when Constraint_Error =>
         return N.Infinity;
   end Exp;
   function Ln (X : Real) return Real is
   begin
      if X < 0.0 then
         return N.NaN;
      elsif X = 0.0 then
         return -N.Infinity;
      else
         return Math.Log (X);
      end if;
   end Ln;
   function Sin (X : Real) return Real is
   begin
      return (if Is_Finite (X) then Math.Sin (X) else N.NaN);
   end Sin;
   function Cos (X : Real) return Real is
   begin
      return (if Is_Finite (X) then Math.Cos (X) else N.NaN);
   end Cos;
   function Exp_M1 (X : Real) return Real is
      Term, Sum : Real := X;
   begin
      if X = 0.0 then
         return X;
      elsif abs X > 0.5 then
         return Exp (X) - 1.0;
      end if;
      for I in 2 .. 100 loop
         Term := Term * X / Real (I);
         Sum := Sum + Term;
         exit when abs Term <= abs Sum * N.Epsilon / 2.0;
      end loop;
      return Sum;
   end Exp_M1;
   function Ln_1p (X : Real) return Real is
      Y : constant Real := 1.0 + X;
   begin
      if Y = 1.0 then
         return X;
      elsif abs X <= 0.5 then
         return Ln (Y) * (X / (Y - 1.0));
      else
         return Ln (Y);
      end if;
   end Ln_1p;
   function Powf (X, Power : Real) return Real is
      Magnitude : Real;
   begin
      if Power = 0.0 or else X = 1.0 then
         return 1.0;
      elsif X = 0.0 then
         if Is_NaN (Power) then
            return Power;
         end if;
         return
           Real'Copy_Sign
             ((if Power < 0.0 then N.Infinity else 0.0),
              (if abs Real'Remainder (Power, 2.0) = 1.0 then X else 1.0));
      elsif X < 0.0 and then Floor (Power) /= Power then
         return N.NaN;
      end if;
      if abs Power <= 2.0**30 and then Floor (Power) = Power then
         return Powi (X, Integer (Power));
      end if;
      Magnitude := Math."**" (abs X, Power);
      if X < 0.0 and then abs Real'Remainder (Power, 2.0) = 1.0 then
         return -Magnitude;
      end if;
      return Magnitude;
   end Powf;
   function Powi (X : Real; Power : Integer) return Real is
      --  Widen the exponent before negation, including Integer'First.
      P      : Long_Long_Integer := Long_Long_Integer (Power);
      Base   : Real := X;
      Result : Real := 1.0;
   begin
      if X = 0.0 and then P < 0 then
         return
           (if P mod 2 = 1
            then Real'Copy_Sign (N.Infinity, X)
            else N.Infinity);
      elsif P < 0 then
         Base := 1.0 / Base;
         P := -P;
      end if;
      while P > 0 loop
         if P mod 2 = 1 then
            Result := Result * Base;
         end if;
         P := P / 2;
         if P > 0 then
            Base := Base * Base;
         end if;
      end loop;
      return Result;
   end Powi;
   function Ln_Gamma (X : Real) return Real is
      Y                         : Real := abs X;
      Correction                : Real := 0.0;
      Inv, Square, Tail, Result : Real;
   begin
      if Is_NaN (X) then
         return X;
      elsif not Is_Finite (X)
        or else X = 0.0
        or else (X < 0.0 and then Floor (X) = X)
      then
         return N.Infinity;
      elsif X = 1.0 or else X = 2.0 then
         return 0.0;
      end if;
      --  Shift to the asymptotic range; integrate the Stirling series.
      while Y < 16.0 loop
         Correction := Correction - Ln (Y);
         Y := Y + 1.0;
      end loop;
      Inv := 1.0 / Y;
      Square := Inv * Inv;
      Tail :=
        Inv
        * (1.0
           / 12.0
           + Square
             * (-1.0 / 360.0
                + Square
                  * (1.0
                     / 1260.0
                     + Square
                       * (-1.0 / 1680.0
                          + Square
                            * (1.0
                               / 1188.0
                               - Square * 691.0 / 360360.0)))));
      Result :=
        (Y - 0.5) * Ln (Y) - Y + 0.5 * Ln (2.0 * N.Pi) + Tail + Correction;
      if X < 0.0 then
         Result := Ln (N.Pi) - Ln (abs Sin (N.Pi * X)) - Ln (-X) - Result;
      end if;
      return Result;
   end Ln_Gamma;
   function Gamma_Half (X : Real; Complement : Boolean) return Real;
   function Gamma_Half (X : Real; Complement : Boolean) return Real is
      Z              : constant Real := X * X;
      Factor         : constant Real := Exp (-Z) / Sqrt (N.Pi);
      Term           : Real := 2.0;
      Sum            : Real := Term;
      B              : Real := Z + 0.5;
      C              : Real := 1.0 / N.Min_Positive;
      D              : Real := 1.0 / B;
      H              : Real := D;
      A, Delta_Value : Real;
   begin
      --  The lower gamma series and upper gamma continued fraction at 1/2.
      if Z < 1.5 then
         for I in 1 .. 200 loop
            Term := Term * Z / (Real (I) + 0.5);
            Sum := Sum + Term;
            exit when abs Term <= abs Sum * N.Epsilon / 2.0;
         end loop;
         Sum := Sum * X * Factor;
         return (if Complement then 1.0 - Sum else Sum);
      end if;
      for I in 1 .. 500 loop
         A := -Real (I) * (Real (I) - 0.5);
         B := B + 2.0;
         D := A * D + B;
         C := B + A / C;
         D := 1.0 / D;
         Delta_Value := D * C;
         H := H * Delta_Value;
         exit when abs (Delta_Value - 1.0) <= N.Epsilon;
      end loop;
      Sum := X * Factor * H;
      return (if Complement then Sum else 1.0 - Sum);
   end Gamma_Half;
   function Erf (X : Real) return Real is
   begin
      if Is_NaN (X) then
         return X;
      elsif abs X > 28.0 then
         return (if X < 0.0 then -1.0 else 1.0);
      end if;
      return Real'Copy_Sign (Gamma_Half (abs X, False), X);
   end Erf;
   function Erfc (X : Real) return Real is
   begin
      if Is_NaN (X) then
         return X;
      elsif abs X > 28.0 then
         return (if X < 0.0 then 2.0 else 0.0);
      elsif X < 0.0 then
         return 2.0 - Gamma_Half (-X, True);
      end if;
      return Gamma_Half (X, True);
   end Erfc;
end Ricemath_Gum.Float_Helpers;
