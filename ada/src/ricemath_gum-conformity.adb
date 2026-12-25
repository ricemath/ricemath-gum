with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Gum.Normal;
with Ricemath_Gum.Results;
with Ricemath_Gum.Student_T;

package body Ricemath_Gum.Conformity is
   use N;
   package R is new Ricemath_Gum.Results (N);
   package H is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Nm is new Ricemath_Gum.Normal (N);
   package St is new Ricemath_Gum.Student_T (N);

   function Ok return Real_Result
   is (Success, 0, 0, 0.0);

   function Cdf (X, Nu : Real) return Real_Result
   is (if R.Finite (Nu)
       then St.Student_T_Cdf (X, Nu)
       else Nm.Normal_Cdf (X));

   function Phi (X : Real) return Real;

   function Phi (X : Real) return Real is
      Got : constant Real_Result := Nm.Normal_Cdf (X);
   begin
      return (if Got.Kind = Success then Got.Value else 0.0);
   end Phi;

   function Positive (Name : String; V : Real) return Real_Result
   is (if R.Finite (V) and then V > 0.0
       then Ok
       else R.Fail (Name, "must be finite and greater than 0"));

   function Check_Limits (Lower, Upper : Real) return Real_Result
   is (if Lower /= Lower or else Upper /= Upper or else Lower >= Upper
       then
         R.Fail
           ("lower",
            "limits must not be NaN and lower must be below upper")
       else Ok);

   function Check_Probability (Name : String; P : Real) return Real_Result
   is (if not R.Finite (P) or else P <= 0.0 or else P >= 1.0
       then R.Fail (Name, "must be finite and strictly between 0 and 1")
       else Ok);

   function Check_Finite_Limits (Lower, Upper : Real) return Real_Result
   is (if not R.Finite (Lower)
         or else not R.Finite (Upper)
         or else Lower >= Upper
       then R.Fail ("lower", "limits must be finite and lower below upper")
       else Ok);

   function Check_Inputs
     (Y, U, Nu, Lower, Upper : Real) return Real_Result;

   function Check_Inputs (Y, U, Nu, Lower, Upper : Real) return Real_Result
   is
      Got : Real_Result;
   begin
      if not R.Finite (Y) then
         return R.Fail ("y", "must be finite");
      end if;
      Got := Positive ("u", U);
      if Got.Kind /= Success then
         return Got;
      elsif Nu /= Nu or else Nu <= 0.0 then
         return
           R.Fail
             ("nu", "must be greater than 0 (infinity gives the normal)");
      end if;
      return Check_Limits (Lower, Upper);
   end Check_Inputs;

   --  The probability between the standardised limits A < B, in the
   --  nearer tail.
   function Between (A, B, Nu : Real) return Real_Result;

   function Between (A, B, Nu : Real) return Real_Result is
      X, Y : Real_Result;
   begin
      if A >= 0.0 then
         X := Cdf (-A, Nu);
         Y := Cdf (-B, Nu);
      else
         X := Cdf (B, Nu);
         Y := Cdf (A, Nu);
      end if;
      if X.Kind /= Success then
         return X;
      elsif Y.Kind /= Success then
         return Y;
      end if;
      return R.Success_Of (Real'Max (X.Value - Y.Value, 0.0));
   end Between;

   function Conformity_Probability
     (Y, U, Nu, Lower, Upper : Real) return Real_Result
   is
      Got : constant Real_Result := Check_Inputs (Y, U, Nu, Lower, Upper);
      P   : Real_Result;
   begin
      if Got.Kind /= Success then
         return Got;
      end if;
      P := Between ((Lower - Y) / U, (Upper - Y) / U, Nu);
      return (if P.Kind = Success then R.Value_Of (P.Value) else P);
   end Conformity_Probability;

   function Nonconformance_Probability
     (Y, U, Nu, Lower, Upper : Real) return Real_Result
   is
      Got  : constant Real_Result := Check_Inputs (Y, U, Nu, Lower, Upper);
      A, B : Real_Result;
   begin
      if Got.Kind /= Success then
         return Got;
      end if;
      A := Cdf ((Lower - Y) / U, Nu);
      B := Cdf (-(Upper - Y) / U, Nu);
      if A.Kind /= Success then
         return A;
      elsif B.Kind /= Success then
         return B;
      end if;
      return R.Value_Of (A.Value + B.Value);
   end Nonconformance_Probability;

   --  The largest Y above the midpoint with normal probability P, by
   --  bisection.
   function Upper_Root (Lower, Upper, U, P : Real) return Real;

   function Upper_Root (Lower, Upper, U, P : Real) return Real is
      Lo  : Real := (Lower + Upper) * 0.5;
      Hi  : Real := Upper + 50.0 * U;
      Mid : Real;
      C   : Real_Result;
   begin
      for Step in 1 .. 400 loop
         Mid := (Lo + Hi) * 0.5;
         exit when Mid <= Lo or else Mid >= Hi;
         C := Conformity_Probability (Mid, U, Infinity, Lower, Upper);
         if C.Kind = Success and then C.Value >= P then
            Lo := Mid;
         else
            Hi := Mid;
         end if;
      end loop;
      return Lo;
   end Upper_Root;

   function Acceptance_Limits
     (Lower, Upper, U, Min_Probability : Real) return Limit_Results.Result
   is
      Got     : Real_Result := Check_Limits (Lower, Upper);
      Z, C    : Real_Result;
      A_Upper : Real;
   begin
      if Got.Kind = Success then
         Got := Positive ("u", U);
      end if;
      if Got.Kind = Success then
         Got := Check_Probability ("min_probability", Min_Probability);
      end if;
      if Got.Kind /= Success then
         return Limit_Results.Failed (Got);
      end if;
      Z := Nm.Normal_Quantile (Min_Probability);
      if Z.Kind /= Success then
         return Limit_Results.Failed (Z);
      end if;
      if not R.Finite (Lower) and then not R.Finite (Upper) then
         return Limit_Results.Ok ((-Infinity, Infinity));
      elsif not R.Finite (Lower) then
         Got := R.Value_Of (Upper - Z.Value * U);
         return
           (if Got.Kind = Success
            then Limit_Results.Ok ((-Infinity, Got.Value))
            else Limit_Results.Failed (Got));
      elsif not R.Finite (Upper) then
         Got := R.Value_Of (Lower + Z.Value * U);
         return
           (if Got.Kind = Success
            then Limit_Results.Ok ((Got.Value, Infinity))
            else Limit_Results.Failed (Got));
      end if;
      C :=
        Conformity_Probability
          ((Lower + Upper) * 0.5, U, Infinity, Lower, Upper);
      if C.Kind /= Success then
         return Limit_Results.Failed (C);
      elsif C.Value < Min_Probability then
         return
           Limit_Results.Failed
             (R.No_Value_Failure
                ("no measured value reaches the minimum probability"));
      end if;
      A_Upper := Upper_Root (Lower, Upper, U, Min_Probability);
      return Limit_Results.Ok ((Lower + Upper - A_Upper, A_Upper));
   end Acceptance_Limits;

   function Guard_Band_Simple
     (Expanded_Uncertainty, Multiplier : Real) return Real_Result is
   begin
      if not R.Finite (Expanded_Uncertainty)
        or else Expanded_Uncertainty < 0.0
      then
         return
           R.Fail
             ("expanded_uncertainty", "must be finite and at least 0");
      elsif not R.Finite (Multiplier) then
         return R.Fail ("multiplier", "must be finite");
      end if;
      return R.Value_Of (Multiplier * Expanded_Uncertainty);
   end Guard_Band_Simple;

   function Acceptance_Limits_Guarded
     (Lower, Upper, W : Real) return Limit_Results.Result
   is
      Got : constant Real_Result := Check_Limits (Lower, Upper);
   begin
      if Got.Kind /= Success then
         return Limit_Results.Failed (Got);
      elsif not R.Finite (W) then
         return Limit_Results.Failed (R.Fail ("w", "must be finite"));
      elsif Lower + W > Upper - W then
         return
           Limit_Results.Failed
             (R.Fail
                ("w", "the guard band leaves no acceptance interval"));
      end if;
      return Limit_Results.Ok ((Lower + W, Upper - W));
   end Acceptance_Limits_Guarded;

   function Decision
     (Y, U, Lower, Upper : Real; Rule : Decision_Rule)
      return Decision_Results.Result
   is
      P         : constant Real_Result :=
        Conformity_Probability (Y, U, Infinity, Lower, Upper);
      Accept_It : Boolean := False;
      Got       : Real_Result;
   begin
      if P.Kind /= Success then
         return Decision_Results.Failed (P);
      end if;
      case Rule.Kind is
         when Simple_Acceptance =>
            Accept_It := Lower <= Y and then Y <= Upper;

         when Guard_Band        =>
            if not R.Finite (Rule.Value) then
               return
                 Decision_Results.Failed (R.Fail ("w", "must be finite"));
            end if;
            Accept_It :=
              Lower + Rule.Value <= Y and then Y <= Upper - Rule.Value;

         when Min_Probability   =>
            Got := Check_Probability ("p", Rule.Value);
            if Got.Kind /= Success then
               return Decision_Results.Failed (Got);
            end if;
            Accept_It := P.Value >= Rule.Value;
      end case;
      return
        Decision_Results.Ok
          ((Decision    =>
              (if Accept_It then Accept_Item else Reject_Item),
            Probability => P.Value));
   end Decision;

   function Measurement_Capability_Index
     (Lower, Upper, U : Real) return Real_Result
   is
      Got : Real_Result := Check_Finite_Limits (Lower, Upper);
   begin
      if Got.Kind = Success then
         Got := Positive ("u", U);
      end if;
      return
        (if Got.Kind = Success
         then R.Value_Of ((Upper - Lower) / (4.0 * U))
         else Got);
   end Measurement_Capability_Index;

   function Test_Uncertainty_Ratio
     (Lower, Upper, Expanded_Uncertainty : Real) return Real_Result
   is
      Got : Real_Result := Check_Finite_Limits (Lower, Upper);
   begin
      if Got.Kind = Success then
         Got := Positive ("expanded_uncertainty", Expanded_Uncertainty);
      end if;
      return
        (if Got.Kind = Success
         then R.Value_Of ((Upper - Lower) / (2.0 * Expanded_Uncertainty))
         else Got);
   end Test_Uncertainty_Ratio;

   Max_Panels : constant := 2_000_000.0;

   --  The 16-point Gauss-Legendre rule on [-1, 1]: the positive nodes and
   --  the weights of their pairs.
   Nodes   : constant array (1 .. 8) of Long_Float :=
     [0.095_012_509_837_637_44,
      0.281_603_550_779_258_9,
      0.458_016_777_657_227_37,
      0.617_876_244_402_643_8,
      0.755_404_408_355_003,
      0.865_631_202_387_831_8,
      0.944_575_023_073_232_6,
      0.989_400_934_991_649_9];
   Weights : constant array (1 .. 8) of Long_Float :=
     [0.189_450_610_455_068_5,
      0.182_603_415_044_923_58,
      0.169_156_519_395_002_54,
      0.149_595_988_816_576_74,
      0.124_628_971_255_533_88,
      0.095_158_511_682_492_79,
      0.062_253_523_938_647_894,
      0.027_152_459_411_754_096];

   type Risk_Setup is record
      Y0, U0, A_Lower, A_Upper, U_M : Real;
   end record;

   function Density (S : Risk_Setup; Eta : Real) return Real;

   function Density (S : Risk_Setup; Eta : Real) return Real is
      Z : constant Real := (Eta - S.Y0) / S.U0;
   begin
      return H.Exp (-(Z * Z) * 0.5) / (S.U0 * H.Sqrt (2.0 * Pi));
   end Density;

   function Rejected (S : Risk_Setup; Eta : Real) return Real
   is (Phi ((S.A_Lower - Eta) / S.U_M) + Phi (-(S.A_Upper - Eta) / S.U_M));

   function Accepted (S : Risk_Setup; Eta : Real) return Real;

   function Accepted (S : Risk_Setup; Eta : Real) return Real is
      P : constant Real_Result :=
        Between
          ((S.A_Lower - Eta) / S.U_M, (S.A_Upper - Eta) / S.U_M, Infinity);
   begin
      return (if P.Kind = Success then P.Value else 0.0);
   end Accepted;

   --  The integral of g0 times the probability of rejection (Inside) or
   --  of acceptance from From to To in panels of width at most H_Max.
   function Panels
     (S : Risk_Setup; From, To, H_Max : Real; Inside : Boolean)
      return Real_Result;

   function Panels
     (S : Risk_Setup; From, To, H_Max : Real; Inside : Boolean)
      return Real_Result
   is
      Count                                 : Real;
      N_Panels                              : Real;
      Width, Centre, Half, Sum, Total, D, K : Real;
      P, M                                  : Real;
   begin
      if To <= From then
         return R.Success_Of (0.0);
      end if;
      Count := Real'Ceiling ((To - From) / H_Max);
      if Count > Max_Panels then
         return
           R.No_Value_Failure
             ("the risk integral needs too many panels (u_m is too small "
              & "for u0)");
      end if;
      N_Panels := Real'Max (Count, 1.0);
      Width := (To - From) / N_Panels;
      Half := Width * 0.5;
      Total := 0.0;
      K := 0.0;
      while K < N_Panels loop
         Centre := From + (K + 0.5) * Width;
         Sum := 0.0;
         for I in Nodes'Range loop
            D := Half * Real (Nodes (I));
            P := Centre + D;
            M := Centre - D;
            if Inside then
               Sum :=
                 Sum
                 + Real (Weights (I))
                   * (Density (S, P)
                      * Rejected (S, P)
                      + Density (S, M) * Rejected (S, M));
            else
               Sum :=
                 Sum
                 + Real (Weights (I))
                   * (Density (S, P)
                      * Accepted (S, P)
                      + Density (S, M) * Accepted (S, M));
            end if;
         end loop;
         Total := Total + Sum * Half;
         K := K + 1.0;
      end loop;
      return R.Success_Of (Total);
   end Panels;

   function Risk
     (Y0, U0, Lower, Upper, A_Lower, A_Upper, U_M : Real; Inside : Boolean)
      return Real_Result;

   function Risk
     (Y0, U0, Lower, Upper, A_Lower, A_Upper, U_M : Real; Inside : Boolean)
      return Real_Result
   is
      Got        : Real_Result;
      S          : constant Risk_Setup := (Y0, U0, A_Lower, A_Upper, U_M);
      H_Max      : constant Real := Real'Min (U0, U_M);
      R_Lo, R_Hi : Real;
      A, B       : Real_Result;
   begin
      if not R.Finite (Y0) then
         return R.Fail ("y0", "must be finite");
      end if;
      Got := Positive ("u0", U0);
      if Got.Kind = Success then
         Got := Check_Limits (Lower, Upper);
      end if;
      if Got.Kind = Success
        and then (A_Lower /= A_Lower
                  or else A_Upper /= A_Upper
                  or else A_Lower > A_Upper)
      then
         Got :=
           R.Fail
             ("a_lower",
              "limits must not be NaN and a_lower must not exceed a_upper");
      end if;
      if Got.Kind = Success then
         Got := Positive ("u_m", U_M);
      end if;
      if Got.Kind /= Success then
         return Got;
      end if;
      R_Lo := Y0 - 10.0 * U0;
      R_Hi := Y0 + 10.0 * U0;
      if Inside then
         A :=
           Panels
             (S,
              Real'Max (Lower, R_Lo),
              Real'Min (Upper, R_Hi),
              H_Max,
              True);
         return (if A.Kind = Success then R.Value_Of (A.Value) else A);
      end if;
      A := Panels (S, R_Lo, Real'Min (Lower, R_Hi), H_Max, False);
      if A.Kind /= Success then
         return A;
      end if;
      B := Panels (S, Real'Max (Upper, R_Lo), R_Hi, H_Max, False);
      return
        (if B.Kind = Success then R.Value_Of (A.Value + B.Value) else B);
   end Risk;

   function Consumer_Risk
     (Y0, U0, Lower, Upper, A_Lower, A_Upper, U_M : Real)
      return Real_Result
   is (Risk (Y0, U0, Lower, Upper, A_Lower, A_Upper, U_M, False));

   function Producer_Risk
     (Y0, U0, Lower, Upper, A_Lower, A_Upper, U_M : Real)
      return Real_Result
   is (Risk (Y0, U0, Lower, Upper, A_Lower, A_Upper, U_M, True));
end Ricemath_Gum.Conformity;
