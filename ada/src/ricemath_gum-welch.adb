with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Gum.Results;

package body Ricemath_Gum.Welch is
   use N;
   package R is new Ricemath_Gum.Results (N);
   package H is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Ok return Real_Result
   is (Success, 0, 0, 0.0);

   function Check_Width (Half_Width : Real) return Real_Result
   is (if R.Finite (Half_Width) and then Half_Width >= 0.0
       then Ok
       else
         R.Fail
           ("half_width", "each value must be finite and at least 0"));

   function Effective_Degrees_Of_Freedom
     (C, U, Nu : N.Real_Array) return N.Real_Result
   is
      M, S, D, W, Q : Real := 0.0;
      Check         : Real_Result;
   begin
      if C'Length = 0 then
         return R.Fail ("c", "must hold at least one value");
      elsif not (for all X of C => R.Finite (X)) then
         return R.Fail ("c", "each value must be finite");
      elsif U'Length /= C'Length then
         return R.Fail ("u", "has the wrong length");
      elsif not (for all X of U => R.Finite (X) and then X >= 0.0) then
         return R.Fail ("u", "each value must be finite and at least 0");
      elsif Nu'Length /= C'Length then
         return R.Fail ("nu", "has the wrong length");
      elsif not (for all V of Nu => V > 0.0) then
         return
           R.Fail
             ("nu", "each value must be positive or positive infinity");
      end if;
      for I in 0 .. C'Length - 1 loop
         M := Real'Max (M, abs C (C'First + I) * U (U'First + I));
      end loop;
      Check := R.Value_Of (M);
      if Check.Kind /= Success then
         return Check;
      elsif M <= 0.0 then
         return R.No_Value_Failure ("the combined uncertainty is zero");
      end if;
      for I in 0 .. C'Length - 1 loop
         W := (abs C (C'First + I) * U (U'First + I)) / M;
         Q := W * W;
         S := S + Q;
         if R.Finite (Nu (Nu'First + I)) then
            D := D + (Q * Q) / Nu (Nu'First + I);
         end if;
      end loop;
      return
        (if D <= 0.0
         then R.Success_Of (Infinity)
         else R.Value_Of ((S * S) / D));
   end Effective_Degrees_Of_Freedom;

   function Type_B_Degrees_Of_Freedom
     (Relative_Uncertainty : N.Real) return N.Real_Result is
   begin
      if not R.Finite (Relative_Uncertainty)
        or else Relative_Uncertainty < 0.0
      then
         return
           R.Fail
             ("relative_uncertainty",
              "each value must be finite and at least 0");
      elsif Relative_Uncertainty <= 0.0 then
         return R.Success_Of (Infinity);
      end if;
      return
        R.Value_Of
          (1.0 / (2.0 * (Relative_Uncertainty * Relative_Uncertainty)));
   end Type_B_Degrees_Of_Freedom;

   function Type_B_Rectangular (Half_Width : N.Real) return N.Real_Result
   is
      Check : constant Real_Result := Check_Width (Half_Width);
   begin
      return
        (if Check.Kind /= Success
         then Check
         else R.Success_Of (Half_Width / H.Sqrt (3.0)));
   end Type_B_Rectangular;

   function Type_B_Triangular (Half_Width : N.Real) return N.Real_Result is
      Check : constant Real_Result := Check_Width (Half_Width);
   begin
      return
        (if Check.Kind /= Success
         then Check
         else R.Success_Of (Half_Width / H.Sqrt (6.0)));
   end Type_B_Triangular;

   function Type_B_Arcsine (Half_Width : N.Real) return N.Real_Result is
      Check : constant Real_Result := Check_Width (Half_Width);
   begin
      return
        (if Check.Kind /= Success
         then Check
         else R.Success_Of (Half_Width / H.Sqrt (2.0)));
   end Type_B_Arcsine;

   function Type_B_Trapezoidal
     (Half_Width, Beta : N.Real) return N.Real_Result
   is
      Check : constant Real_Result := Check_Width (Half_Width);
   begin
      if Check.Kind /= Success then
         return Check;
      elsif not R.Finite (Beta) or else Beta < 0.0 or else Beta > 1.0 then
         return R.Fail ("beta", "must be finite and in [0, 1]");
      end if;
      return
        R.Success_Of (Half_Width * H.Sqrt ((1.0 + Beta * Beta) / 6.0));
   end Type_B_Trapezoidal;

   function Type_B_Curvilinear_Trapezoidal
     (Half_Width, D : N.Real) return N.Real_Result
   is
      Check : constant Real_Result := Check_Width (Half_Width);
      Ratio : Real;
   begin
      if Check.Kind /= Success then
         return Check;
      elsif not R.Finite (D) or else D < 0.0 or else D > Half_Width then
         return R.Fail ("d", "must be finite and in [0, half_width]");
      elsif Half_Width <= 0.0 then
         return R.Success_Of (0.0);
      end if;
      Ratio := D / Half_Width;
      return
        R.Success_Of
          (Half_Width * H.Sqrt (1.0 / 3.0 + Ratio * Ratio / 9.0));
   end Type_B_Curvilinear_Trapezoidal;
end Ricemath_Gum.Welch;
