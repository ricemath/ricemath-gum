with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Gum.Normal;
with Ricemath_Gum.Results;
with Ricemath_Gum.Student_T;

package body Ricemath_Gum.Coverage is
   use N;
   package R is new Ricemath_Gum.Results (N);
   package Nm is new Ricemath_Gum.Normal (N);
   package S is new Ricemath_Gum.Student_T (N);
   package H is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Bad_P (P : Real) return Boolean
   is (not R.Finite (P) or else P <= Zero or else P >= One);

   function P_Error return Real_Result
   is (R.Fail ("p", "must be finite and strictly between 0 and 1"));

   function K_Error return Real_Result
   is (R.Fail ("k", "must be nonnegative and not NaN"));

   function Bad_Beta (Beta : Real) return Boolean
   is (not R.Finite (Beta) or else Beta < Zero or else Beta > One);

   function Beta_Error return Real_Result
   is (R.Fail ("beta", "must be finite and between 0 and 1 inclusive"));

   function Bad_Nu (Nu : Real) return Boolean
   is (Nu /= Nu or else Nu <= Zero);

   function Nu_Error return Real_Result
   is (R.Fail ("nu", "must be positive; positive infinity is allowed"));

   function Coverage_Factor_Trapezoidal (P, Beta : Real) return Real_Result
   is
      B2, U, Central, X, Tail : Real;
   begin
      if Bad_P (P) then
         return P_Error;
      elsif Bad_Beta (Beta) then
         return Beta_Error;
      end if;
      B2 := Beta * Beta;
      U := H.Sqrt ((One + B2) / 6.0);
      Central := P * ((One + Beta) * Half);
      if Central <= Beta then
         X := Central;
      else
         Tail := H.Sqrt ((One - P) * (One - Beta) * (One + Beta));
         --  Rationalized 1 - tail keeps tiny p at beta = 0 accurate.
         X := (P + (One - P) * B2) / (One + Tail);
      end if;
      return R.Success_Of (X / U);
   end Coverage_Factor_Trapezoidal;

   function Coverage_Probability_Trapezoidal
     (K, Beta : Real) return Real_Result
   is
      X : Real;
   begin
      if K /= K or else K < Zero then
         return K_Error;
      elsif Bad_Beta (Beta) then
         return Beta_Error;
      end if;
      X := K * H.Sqrt ((One + Beta * Beta) / 6.0);
      if X >= One then
         return R.Success_Of (One);
      elsif X <= Beta then
         return R.Success_Of (Two * X / (One + Beta));
      end if;
      return
        R.Success_Of
          (((X - Beta) + X * (One - X) + Beta * (One - Beta))
           / ((One - Beta) * (One + Beta)));
   end Coverage_Probability_Trapezoidal;

   function Coverage_Factor_Arcsine (P : Real) return Real_Result is
   begin
      if Bad_P (P) then
         return P_Error;
      end if;
      return R.Success_Of (H.Sqrt (Two) * H.Sin (P * (Pi * Half)));
   end Coverage_Factor_Arcsine;

   function Coverage_Factor (P, Nu : Real) return Real_Result is
      Q        : Real;
      Quantile : Real_Result;
   begin
      if Bad_P (P) then
         return P_Error;
      elsif Bad_Nu (Nu) then
         return Nu_Error;
      end if;
      Q := (One - P) * Half;
      Quantile :=
        (if R.Finite (Nu)
         then S.Student_T_Quantile (Q, Nu)
         else Nm.Normal_Quantile (Q));
      if Quantile.Kind /= Success then
         return Quantile;
      end if;
      return R.Value_Of (-Quantile.Value);
   end Coverage_Factor;

   function Expanded_Uncertainty (U_C, P, Nu : Real) return Real_Result is
      Factor : Real_Result;
   begin
      if not R.Finite (U_C) or else U_C < Zero then
         return R.Fail ("u_c", "must be finite and nonnegative");
      end if;
      Factor := Coverage_Factor (P, Nu);
      if Factor.Kind /= Success then
         return Factor;
      end if;
      return R.Value_Of (Factor.Value * U_C);
   end Expanded_Uncertainty;

   function Coverage_Probability (K, Nu : Real) return Real_Result is
      Tail : Real_Result;
   begin
      if K /= K or else K < Zero then
         return K_Error;
      elsif Bad_Nu (Nu) then
         return Nu_Error;
      end if;
      Tail :=
        (if R.Finite (Nu)
         then S.Student_T_Cdf (-K, Nu)
         else Nm.Normal_Cdf (-K));
      if Tail.Kind = Invalid_Input
        and then (Tail.Failure.Name = "t" or else Tail.Failure.Name = "z")
      then
         return R.Fail ("k", Tail.Failure.Reason);
      elsif Tail.Kind /= Success then
         return Tail;
      end if;
      return R.Value_Of (One - Two * Tail.Value);
   end Coverage_Probability;

   --  Tail of chi2 with m degrees: finite sum of Poisson terms, plus an
   --  erfc term for odd m. Summed from the smallest term, in Long_Float.
   function Region_Tail (H : Long_Float; M : Natural) return Long_Float;
   function Region_Tail (H : Long_Float; M : Natural) return Long_Float is
      package L is new
        Ada.Numerics.Generic_Elementary_Functions (Long_Float);
      Ln_H : constant Long_Float := L.Log (H);
      Sum  : Long_Float := 0.0;
      Jf   : Long_Float;
   begin
      if M mod 2 = 0 then
         for J in reverse 0 .. M / 2 - 1 loop
            Jf := Long_Float (J);
            Sum := Sum + L.Exp (-H + Jf * Ln_H - S.Ln_Gamma (Jf + 1.0));
         end loop;
      else
         for J in reverse 1 .. (M - 1) / 2 loop
            Jf := Long_Float (J) - 0.5;
            Sum := Sum + L.Exp (-H + Jf * Ln_H - S.Ln_Gamma (Jf + 1.0));
         end loop;
         Sum := Sum + Nm.Erfc (L.Sqrt (H));
      end if;
      return Sum;
   end Region_Tail;

   function Coverage_Region_Probability
     (K : Real; M : Natural) return Real_Result is
   begin
      if K /= K or else K < Zero then
         return K_Error;
      elsif M < 1 or else M > 100 then
         return R.Fail ("m", "must be in 1..=100");
      elsif K = Zero then
         return R.Success_Of (Zero);
      elsif not R.Finite (K) then
         return R.Success_Of (One);
      end if;
      return
        R.Value_Of
          (One - Real (Region_Tail (Long_Float (K * K * Half), M)));
   end Coverage_Region_Probability;
end Ricemath_Gum.Coverage;
