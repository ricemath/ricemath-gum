with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Gum.Results;

package body Ricemath_Gum.Student_T is
   use N;
   package R is new Ricemath_Gum.Results (N);
   package L is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   Eps        : constant Long_Float := 2.0**(-52);
   Neg_Inf    : constant Long_Float := -Long_Float (Infinity);
   Incomplete : constant String := "incomplete beta fraction";

   --  A Long_Float value, or a No_Convergence failure when Ok is False.
   type Part is record
      Ok    : Boolean;
      Value : Long_Float;
   end record;

   function Limit (Reason : String) return Real_Result
   is (No_Convergence, 0, Reason'Length, No_Convergence_Error (Reason));

   function Ln (X : Long_Float) return Long_Float
   is (if X > 0.0 then L.Log (X) else Neg_Inf);

   function Ln_Gamma (X : Long_Float) return Long_Float is
      Z    : Long_Float := X;
      Prod : Long_Float := 1.0;
      W, S : Long_Float;
   begin
      while Z < 12.0 loop
         Prod := Prod * Z;
         Z := Z + 1.0;
      end loop;
      W := 1.0 / (Z * Z);
      S :=
        (1.0
         / 12.0
         + W
           * (-1.0 / 360.0
              + W
                * (1.0
                   / 1260.0
                   + W
                     * (-1.0 / 1680.0
                        + W
                          * (1.0
                             / 1188.0
                             + W * (-691.0 / 360360.0 + W / 156.0))))))
        / Z;
      return
        (Z - 0.5)
        * L.Log (Z)
        - Z
        + 0.5 * L.Log (2.0 * 3.141592653589793)
        + S
        - L.Log (Prod);
   end Ln_Gamma;

   function Ln_1p (X : Long_Float) return Long_Float is
      U : constant Long_Float := 1.0 + X;
   begin
      if U <= 0.0 then
         return Ln (U);
      elsif U = 1.0 then
         return X;
      end if;
      return L.Log (U) * X / (U - 1.0);
   end Ln_1p;

   function Log_Beta (A : Long_Float) return Long_Float;
   function Log_Beta (A : Long_Float) return Long_Float is
      Rr, S, T : Long_Float;
   begin
      if A < 16.0 then
         return Ln_Gamma (A) + Ln_Gamma (0.5) - Ln_Gamma (A + 0.5);
      end if;
      Rr := 1.0 / A;
      S := Rr * Rr;
      T :=
        Rr
        * (-0.125
           + S
             * (1.0
                / 192.0
                + S
                  * (-1.0 / 640.0
                     + S
                       * (17.0
                          / 14_336.0
                          + S
                            * (-31.0 / 18_432.0
                               + S * 691.0 / 180_224.0)))));
      return 0.5 * Ln (3.141592653589793) - (0.5 * Ln (A) + T);
   end Log_Beta;

   --  Compensated pair (Hi, Lo).
   type Wide is record
      Hi, Lo : Long_Float;
   end record;

   function Product_Error (A, B, P : Long_Float) return Long_Float;
   function "+" (A, B : Wide) return Wide;
   function "*" (A, B : Wide) return Wide;
   function "/" (A, B : Wide) return Wide;
   function Fraction (Av, Bv, Xv, Yv : Long_Float) return Part;
   function Log_Tail (T, Nu : Long_Float) return Part;

   --  Exact error of a product: a * b - p, the Rust fma (a, b, -p).
   function Product_Error (A, B, P : Long_Float) return Long_Float is
      Split : constant Long_Float := 134217729.0;
      Ca    : constant Long_Float := Split * A;
      Cb    : constant Long_Float := Split * B;
      Ah    : constant Long_Float := Ca - (Ca - A);
      Bh    : constant Long_Float := Cb - (Cb - B);
      Al    : constant Long_Float := A - Ah;
      Bl    : constant Long_Float := B - Bh;
   begin
      return ((Ah * Bh - P) + Ah * Bl + Al * Bh) + Al * Bl;
   end Product_Error;

   function "+" (A, B : Wide) return Wide is
      S : constant Long_Float := A.Hi + B.Hi;
      V : constant Long_Float := S - A.Hi;
      E : constant Long_Float :=
        (A.Hi - (S - V)) + (B.Hi - V) + A.Lo + B.Lo;
   begin
      return (S + E, E - ((S + E) - S));
   end "+";

   function "-" (A : Wide) return Wide
   is ((-A.Hi, -A.Lo));

   function "-" (A, B : Wide) return Wide
   is (A + (-B));

   function "*" (A, B : Wide) return Wide is
      P : constant Long_Float := A.Hi * B.Hi;
      E : constant Long_Float :=
        Product_Error (A.Hi, B.Hi, P) + A.Hi * B.Lo + A.Lo * B.Hi;
   begin
      return (P + E, E - ((P + E) - P));
   end "*";

   function "/" (A, B : Wide) return Wide is
      Q  : constant Long_Float := A.Hi / B.Hi;
      Rm : constant Wide := A - B * Wide'(Q, 0.0);
   begin
      return Wide'(Q, 0.0) + Wide'((Rm.Hi + Rm.Lo) / B.Hi, 0.0);
   end "/";

   --  Continued fraction of the incomplete beta function.
   function Fraction (Av, Bv, Xv, Yv : Long_Float) return Part is
      One           : constant Wide := (1.0, 0.0);
      A             : constant Wide := (Av, 0.0);
      B             : constant Wide := (Bv, 0.0);
      X             : constant Wide :=
        (if Xv > 0.5 then One - Wide'(Yv, 0.0) else Wide'(Xv, 0.0));
      C             : Wide := One;
      D             : Wide := One / (One - (A + B) * X / (A + One));
      H             : Wide := D;
      M, Twice, Gap : Wide;
      Coefficient   : Wide;
   begin
      for I in 1 .. 1000 loop
         M := (Long_Float (I), 0.0);
         Twice := M + M;
         for K in 1 .. 2 loop
            if K = 1 then
               Coefficient :=
                 M * (B - M) * X / ((A + Twice - One) * (A + Twice));
            else
               Coefficient :=
                 -((A + M) * (A + B + M) * X)
                 / ((A + Twice) * (A + Twice + One));
            end if;
            D := One / (One + Coefficient * D);
            C := One + Coefficient / C;
            H := H * (D * C);
         end loop;
         Gap := D * C - One;
         if abs Gap.Hi <= Eps then
            return (True, H.Hi);
         end if;
      end loop;
      return (False, 0.0);
   end Fraction;

   --  ln of the one-sided tail 1 - F(|t|), or -ln 2 for t <= 0.
   function Log_Tail (T, Nu : Long_Float) return Part is
      A                   : constant Long_Float := Nu * 0.5;
      Lr                  : constant Long_Float := 2.0 * Ln (T) - Ln (Nu);
      Lx, Ly, X, Y, Front : Long_Float;
      Fr                  : Part;
   begin
      if T <= 0.0 then
         return (True, -Ln (2.0));
      end if;
      if Lr > 0.0 then
         Lx := -Lr - Ln_1p (L.Exp (-Lr));
         Ly := -Ln_1p (L.Exp (-Lr));
      else
         Lx := -Ln_1p (L.Exp (Lr));
         Ly := Lr - Ln_1p (L.Exp (Lr));
      end if;
      X := L.Exp (Lx);
      Y := L.Exp (Ly);
      Front := A * Lx + 0.5 * Ly - Log_Beta (A);
      if X < (A + 1.0) / (A + 2.5) then
         Fr := Fraction (A, 0.5, X, Y);
         return (Fr.Ok, Front + Ln (Fr.Value) - Ln (A) - Ln (2.0));
      end if;
      Fr := Fraction (0.5, A, Y, X);
      return
        (Fr.Ok,
         Ln_1p (-L.Exp (Front + Ln (Fr.Value) + Ln (2.0))) - Ln (2.0));
   end Log_Tail;

   function Bad_Nu (Nu : Real) return Boolean
   is (not R.Finite (Nu) or else Nu <= Zero);

   function Student_T_Cdf (T, Nu : Real) return Real_Result is
      Tail : Part;
   begin
      if T /= T then
         return R.Fail ("t", "must not be NaN");
      elsif Bad_Nu (Nu) then
         return R.Fail ("nu", "must be finite and positive");
      elsif not R.Finite (T) then
         return R.Value_Of (if T < Zero then Zero else One);
      end if;
      Tail := Log_Tail (Long_Float (abs T), Long_Float (Nu));
      if not Tail.Ok then
         return Limit (Incomplete);
      end if;
      Tail.Value := L.Exp (Tail.Value);
      return
        R.Value_Of
          (Real (if T > Zero then 1.0 - Tail.Value else Tail.Value));
   end Student_T_Cdf;

   function Student_T_Quantile (P, Nu : Real) return Real_Result is
      Q                                             : Real;
      N64, Target, Lo, Hi, T, Density, Newton, Next : Long_Float;
      Tail                                          : Part;
   begin
      if not R.Finite (P) or else P <= Zero or else P >= One then
         return
           R.Fail
             ("p", "must be finite and strictly between zero and one");
      elsif Bad_Nu (Nu) then
         return R.Fail ("nu", "must be finite and positive");
      elsif Long_Float (P) = 0.5 then
         return R.Value_Of (Zero);
      end if;
      Q := (if P < One - P then P else One - P);
      N64 := Long_Float (Nu);
      Target := Ln (Long_Float (Q));
      Lo := 0.0;
      Hi := 1.0;
      loop
         Tail := Log_Tail (Hi, N64);
         if not Tail.Ok then
            return Limit (Incomplete);
         end if;
         exit when not (Tail.Value > Target);
         Lo := Hi;
         Hi := Hi * 4.0;
         if Hi > Long_Float (Max) then
            Hi := Long_Float (Max);
            Tail := Log_Tail (Hi, N64);
            if not Tail.Ok then
               return Limit (Incomplete);
            elsif Tail.Value > Target then
               return R.No_Value_Failure ("quantile overflows");
            end if;
            exit;
         end if;
      end loop;
      T := Lo * 0.5 + Hi * 0.5;
      for Step in 1 .. 200 loop
         Tail := Log_Tail (T, N64);
         if not Tail.Ok then
            return Limit (Incomplete);
         end if;
         if Tail.Value > Target then
            Lo := T;
         else
            Hi := T;
         end if;
         Density :=
           -Log_Beta (N64 * 0.5)
           - 0.5 * Ln (N64)
           - (N64 * 0.5 + 0.5) * Ln_1p (T * T / N64);
         Newton :=
           T + (Tail.Value - Target) * L.Exp (Tail.Value - Density);
         Next :=
           (if Newton > Lo and then Newton < Hi
            then Newton
            else Lo * 0.5 + Hi * 0.5);
         if abs (Next - T) <= 4.0 * Eps * T then
            return R.Value_Of (Real (if P < Half then -Next else Next));
         end if;
         T := Next;
      end loop;
      return Limit ("quantile iteration");
   end Student_T_Quantile;
end Ricemath_Gum.Student_T;
