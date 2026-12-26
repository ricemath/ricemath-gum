with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Gum.Results;

package body Ricemath_Gum.Sampling is
   use N;
   use type Interfaces.Unsigned_64;
   package R is new Ricemath_Gum.Results (N);
   package H is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Normal_Draw
     (Next : not null access function return Interfaces.Unsigned_64)
      return Real;
   --  Recursion is part of the method: one boost step for Alpha < 1.
   pragma
     Annotate
       (gnatcheck,
        Exempt_On,
        "Recursive_Subprograms",
        "one bounded boost step for alpha below 1");
   function Gamma
     (Alpha : Real;
      Next  : not null access function return Interfaces.Unsigned_64)
      return Real_Result;
   pragma Annotate (gnatcheck, Exempt_Off, "Recursive_Subprograms");
   function Bounds (Lower, Upper : Real) return Real_Result;

   function Uniform_Open (Bits : Interfaces.Unsigned_64) return Real is
      Shifted : constant Interfaces.Unsigned_64 :=
        Interfaces.Shift_Right (Bits, 65 - Mantissa_Digits);
      Low     : constant Real := Real (Shifted and 16#FFFF_FFFF#);
      High    : constant Real :=
        Real (Interfaces.Shift_Right (Shifted, 32));
      Factor  : constant Real :=
        (if Mantissa_Digits = 53
         then Real (1.0 / 4_503_599_627_370_496.0)
         else Real (1.0 / 8_388_608.0));
   begin
      return (High * Real (4_294_967_296.0) + Low + Half) * Factor;
   end Uniform_Open;

   function Draw
     (Next : not null access function return Interfaces.Unsigned_64)
      return Real
   is (Uniform_Open (Next.all));

   --  Box-Muller: sqrt(-2 ln u1) cos(2 pi u2), dimensionless.
   function Normal_Draw
     (Next : not null access function return Interfaces.Unsigned_64)
      return Real
   is
      U1 : constant Real := Draw (Next);
      U2 : constant Real := Draw (Next);
   begin
      return H.Sqrt (-(Two * H.Log (U1))) * H.Cos ((Two * Pi) * U2);
   end Normal_Draw;

   --  Marsaglia-Tsang gamma with shape alpha and scale 1.
   function Gamma
     (Alpha : Real;
      Next  : not null access function return Interfaces.Unsigned_64)
      return Real_Result
   is
      D, C, Z, V, U : Real;
      Boost         : Real_Result;
   begin
      if Alpha < One then
         Boost := Gamma (Alpha + One, Next);
         if Boost.Kind /= Success then
            return Boost;
         end if;
         return
           R.Success_Of (Boost.Value * H."**" (Draw (Next), One / Alpha));
      end if;
      D := Alpha - One / 3.0;
      C := One / H.Sqrt (9.0 * D);
      for Round in 1 .. 1000 loop
         Z := Normal_Draw (Next);
         V := One + C * Z;
         if V > Zero then
            V := (V * V) * V;
            U := Draw (Next);
            if H.Log (U) < (((Half * Z) * Z + D) - D * V) + D * H.Log (V)
            then
               return R.Success_Of (D * V);
            end if;
         end if;
      end loop;
      declare
         Text : constant String := "gamma sampler exceeded 1000 rounds";
      begin
         return
           (No_Convergence, 0, Text'Length, No_Convergence_Error (Text));
      end;
   end Gamma;

   function Bounds (Lower, Upper : Real) return Real_Result is
   begin
      if not R.Finite (Upper) then
         return R.Fail ("upper", "each value must be finite");
      elsif Upper <= Lower then
         return R.Fail ("upper", "must be greater than lower");
      end if;
      return R.Success_Of (Zero);
   end Bounds;

   function Finite_Check (Name : String; V : Real) return Real_Result
   is (if R.Finite (V)
       then R.Success_Of (Zero)
       else R.Fail (Name, "each value must be finite"));

   function Non_Negative (Name : String; V : Real) return Real_Result
   is (if R.Finite (V) and then V >= Zero
       then R.Success_Of (Zero)
       else R.Fail (Name, "each value must be finite and at least 0"));

   function Check_Normal (D : Distribution) return Real_Result;

   function Check_Normal (D : Distribution) return Real_Result is
      Check : Real_Result := Finite_Check ("mean", D.Mean);
   begin
      if Check.Kind = Success then
         Check :=
           Non_Negative ("standard_deviation", D.Standard_Deviation);
      end if;
      return Check;
   end Check_Normal;

   function Check_Bounded (D : Distribution) return Real_Result;

   function Check_Bounded (D : Distribution) return Real_Result is
      Check : Real_Result := Finite_Check ("lower", D.Lower);
   begin
      if Check.Kind = Success then
         Check := Bounds (D.Lower, D.Upper);
      end if;
      return Check;
   end Check_Bounded;

   function Check_Triangular (D : Distribution) return Real_Result;

   function Check_Triangular (D : Distribution) return Real_Result is
      Check : Real_Result := Finite_Check ("lower", D.Lower);
   begin
      if Check.Kind = Success then
         Check := Finite_Check ("mode", D.Mode);
      end if;
      if Check.Kind = Success
        and then (D.Mode < D.Lower or else D.Mode > D.Upper)
      then
         Check := R.Fail ("mode", "must lie between lower and upper");
      end if;
      if Check.Kind = Success then
         Check := Bounds (D.Lower, D.Upper);
      end if;
      return Check;
   end Check_Triangular;

   function Check_Student (D : Distribution) return Real_Result;

   function Check_Student (D : Distribution) return Real_Result is
      Check : Real_Result := Finite_Check ("mean", D.Mean);
   begin
      if Check.Kind = Success then
         Check := Non_Negative ("scale", D.Scale);
      end if;
      if Check.Kind = Success then
         Check :=
           Finite_Check ("degrees_of_freedom", D.Degrees_Of_Freedom);
      end if;
      if Check.Kind = Success and then D.Degrees_Of_Freedom <= Zero then
         Check := R.Fail ("degrees_of_freedom", "must be positive");
      end if;
      return Check;
   end Check_Student;

   function Sample
     (D    : Distribution;
      Next : not null access function return Interfaces.Unsigned_64)
      return Real_Result
   is
      Check : Real_Result := R.Success_Of (Zero);
      U     : Real;
      G     : Real_Result;
   begin
      case D.Kind is
         when Normal                =>
            Check := Check_Normal (D);
            if Check.Kind /= Success then
               return Check;
            end if;
            return
              R.Value_Of
                (D.Mean + D.Standard_Deviation * Normal_Draw (Next));

         when Rectangular | Arcsine =>
            Check := Check_Bounded (D);
            if Check.Kind /= Success then
               return Check;
            end if;
            U := Draw (Next);
            if D.Kind = Rectangular then
               return R.Value_Of (D.Lower + (D.Upper - D.Lower) * U);
            end if;
            return
              R.Value_Of
                (Half
                 * (D.Lower + D.Upper)
                 + Half * (D.Upper - D.Lower) * H.Sin (Pi * (U - Half)));

         when Triangular            =>
            Check := Check_Triangular (D);
            if Check.Kind /= Success then
               return Check;
            end if;
            U := Draw (Next);
            if U < (D.Mode - D.Lower) / (D.Upper - D.Lower) then
               return
                 R.Value_Of
                   (D.Lower
                    + H.Sqrt
                        ((U * (D.Upper - D.Lower)) * (D.Mode - D.Lower)));
            end if;
            return
              R.Value_Of
                (D.Upper
                 - H.Sqrt
                     (((One - U) * (D.Upper - D.Lower))
                      * (D.Upper - D.Mode)));

         when Student_T             =>
            Check := Check_Student (D);
            if Check.Kind /= Success then
               return Check;
            end if;
            U := Normal_Draw (Next);
            G := Gamma (Half * D.Degrees_Of_Freedom, Next);
            if G.Kind /= Success then
               return G;
            end if;
            return
              R.Value_Of
                (D.Mean
                 + D.Scale
                   * (U
                      / H.Sqrt ((Two * G.Value) / D.Degrees_Of_Freedom)));
      end case;
   end Sample;
end Ricemath_Gum.Sampling;
