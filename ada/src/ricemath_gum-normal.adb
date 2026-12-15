with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Gum.Results;

package body Ricemath_Gum.Normal is
   use N;
   package R is new Ricemath_Gum.Results (N);
   package H is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package L is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   Root_Pi : constant Long_Float := L.Sqrt (3.141592653589793);

   function Exp_Neg_Square (X : Long_Float) return Long_Float;
   function Erfc (X : Long_Float) return Long_Float;

   --  exp(-x^2) with x split so that the square of the high part is exact.
   function Exp_Neg_Square (X : Long_Float) return Long_Float is
      High : constant Long_Float :=
        Long_Float'Rounding (X * 1048576.0) / 1048576.0;
   begin
      return L.Exp (-(High * High)) * L.Exp (-((X - High) * (X + High)));
   end Exp_Neg_Square;

   --  erfc(x) in Long_Float: series for 0 <= x < 1, continued fraction
   --  (Laplace) for x >= 1, and erfc(-x) = 2 - erfc(x).
   function Erfc (X : Long_Float) return Long_Float is
      Term, Sum, F, C, D, A, Ratio : Long_Float;
   begin
      if not (abs X <= Long_Float'Last) then
         return (if X > 0.0 then 0.0 else 2.0);
      elsif X < 0.0 then
         return 2.0 - Erfc (-X);
      elsif X < 1.0 then
         Term := X;
         Sum := X;
         for K in 1 .. 100 loop
            Term := Term * 2.0 * X * X / Long_Float (2 * K + 1);
            Sum := Sum + Term;
            exit when Term <= 1.0E-20 * Sum;
         end loop;
         return 1.0 - 2.0 / Root_Pi * Exp_Neg_Square (X) * Sum;
      elsif X > 27.0 then
         return 0.0;
      end if;
      F := X;
      C := X;
      D := 0.0;
      for K in 1 .. 20_000 loop
         A := Long_Float (K) / 2.0;
         D := 1.0 / (X + A * D);
         C := X + A / C;
         Ratio := C * D;
         F := F * Ratio;
         exit when abs (Ratio - 1.0) <= 1.0E-17;
      end loop;
      return Exp_Neg_Square (X) / (Root_Pi * F);
   end Erfc;

   function Normal_Cdf (Z : Real) return Real_Result is
   begin
      if Z /= Z then
         return R.Fail ("z", "must not be NaN");
      end if;
      return
        R.Value_Of
          (Half
           * Real (Erfc (Long_Float (-Z * Real (0.7071067811865476)))));
   end Normal_Cdf;

   function Normal_Quantile (P : Real) return Real_Result is
      Upper                                 : Boolean;
      Q, Log_Q, Lo, Hi, X                   : Real;
      Cdf                                   : Real_Result;
      Residual, Density, Step, Newton, Next : Real;
      Inverse_Sqrt_Two_Pi                   : constant Real :=
        One / H.Sqrt (Two * Pi);
      Tolerance                             : constant Real :=
        4.0 * Epsilon;
      Limit                                 : constant String :=
        "normal quantile did not converge in 100 steps";
      function Out_Of (V : Real) return Real
      is (if Upper then -V else V);
   begin
      if not R.Finite (P) or else P <= Zero or else P >= One then
         return
           R.Fail ("p", "must be finite and strictly between 0 and 1");
      end if;
      if Long_Float (P) = 0.5 then
         return R.Value_Of (Zero);
      end if;
      Upper := P > Half;
      Q := (if Upper then One - P else P);
      Log_Q := H.Log (Q);
      --  Phi(-a) < exp(-a^2/2) for a > 0, so this brackets the root.
      Lo := -H.Sqrt (-Two * Log_Q);
      Hi := Zero;
      X := Lo * Half;
      for Round in 1 .. 100 loop
         Cdf := Normal_Cdf (X);
         if Cdf.Kind /= Success then
            return Cdf;
         end if;
         Residual := H.Log (Cdf.Value) - Log_Q;
         if Residual < Zero then
            Lo := X;
         else
            Hi := X;
         end if;
         Density := H.Exp (-Half * X * X) * Inverse_Sqrt_Two_Pi;
         Step := Residual * (Cdf.Value / Density);
         if R.Finite (Step) and then abs Step <= Tolerance * abs X then
            return R.Value_Of (Out_Of (X));
         end if;
         Newton := X - Step;
         Next :=
           (if R.Finite (Newton) and then Newton > Lo and then Newton < Hi
            then Newton
            else Lo + (Hi - Lo) * Half);
         if abs (Next - X) <= Tolerance * abs X then
            return R.Value_Of (Out_Of (Next));
         end if;
         X := Next;
      end loop;
      return
        (No_Convergence, 0, Limit'Length, No_Convergence_Error (Limit));
   end Normal_Quantile;
end Ricemath_Gum.Normal;
