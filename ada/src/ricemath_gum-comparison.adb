with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Gum.Normal;
with Ricemath_Gum.Results;
with Ricemath_Gum.Student_T;

package body Ricemath_Gum.Comparison is
   use N;
   package R is new Ricemath_Gum.Results (N);
   package H is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Nm is new Ricemath_Gum.Normal (N);
   package St is new Ricemath_Gum.Student_T (N);

   Bracket_Steps   : constant := 2000;
   Bisection_Steps : constant := 4000;

   function Ok return Real_Result
   is (Success, 0, 0, 0.0);

   function Check_Finite (Name : String; V : Real) return Real_Result
   is (if R.Finite (V) then Ok else R.Fail (Name, "must be finite"));

   function Check_Non_Negative (Name : String; V : Real) return Real_Result
   is (if R.Finite (V) and then V >= 0.0
       then Ok
       else R.Fail (Name, "must be finite and at least 0"));

   function Check_Positive (Name : String; V : Real) return Real_Result
   is (if R.Finite (V) and then V > 0.0
       then Ok
       else R.Fail (Name, "must be finite and greater than 0"));

   function Root_Sum_Squares (A, B : Real) return Real;

   function Root_Sum_Squares (A, B : Real) return Real is
      P : constant Real := abs A;
      Q : constant Real := abs B;
      M : constant Real := Real'Max (P, Q);
   begin
      if M = 0.0 then
         return 0.0;
      end if;
      return M * H.Sqrt ((P / M)**2 + (Q / M)**2);
   end Root_Sum_Squares;

   function Ratio (Num, Den : Real) return Real_Result
   is (if Den = 0.0
       then R.No_Value_Failure ("the denominator of the score is 0")
       else R.Value_Of (Num / Den));

   --  The first failure of a list of checks, or a success.
   function First (A, B, C, D : Real_Result) return Real_Result
   is (if A.Kind /= Success
       then A
       elsif B.Kind /= Success
       then B
       elsif C.Kind /= Success
       then C
       else D);

   function Check_Lists
     (Values, Uncertainties : Real_Array) return Real_Result;

   function Check_Lists
     (Values, Uncertainties : Real_Array) return Real_Result is
   begin
      if Values'Length < 2 then
         return R.Fail ("values", "must hold at least two values");
      elsif not (for all V of Values => R.Finite (V)) then
         return R.Fail ("values", "each value must be finite");
      elsif Uncertainties'Length /= Values'Length then
         return R.Fail ("uncertainties", "has the wrong length");
      elsif not (for all U of Uncertainties =>
                   R.Finite (U) and then U > 0.0)
      then
         return
           R.Fail
             ("uncertainties",
              "each value must be finite and greater than 0");
      end if;
      return Ok;
   end Check_Lists;

   --  The weighted mean with weights 1 / (u^2 + Tau2), and the sum of
   --  the weights.
   procedure Weighted
     (Values, Uncertainties : Real_Array;
      Tau2                  : Real;
      Mean, Sum_Weights     : out Real);

   procedure Weighted
     (Values, Uncertainties : Real_Array;
      Tau2                  : Real;
      Mean, Sum_Weights     : out Real)
   is
      W, Swx : Real;
   begin
      Sum_Weights := 0.0;
      Swx := 0.0;
      for I in 0 .. Values'Length - 1 loop
         W := 1.0 / (Uncertainties (Uncertainties'First + I)**2 + Tau2);
         Sum_Weights := Sum_Weights + W;
         Swx := Swx + W * Values (Values'First + I);
      end loop;
      Mean := Swx / Sum_Weights;
   end Weighted;

   function Chi_Sum
     (Values, Uncertainties : Real_Array; Tau2, M : Real) return Real;

   function Chi_Sum
     (Values, Uncertainties : Real_Array; Tau2, M : Real) return Real
   is
      S, D : Real := 0.0;
   begin
      for I in 0 .. Values'Length - 1 loop
         D := Values (Values'First + I) - M;
         S :=
           S + D * D / (Uncertainties (Uncertainties'First + I)**2 + Tau2);
      end loop;
      return S;
   end Chi_Sum;

   function En_Number
     (X, Expanded_U_X, X_Ref, Expanded_U_Ref : Real) return Real_Result
   is
      Got : constant Real_Result :=
        First
          (Check_Finite ("x", X),
           Check_Non_Negative ("expanded_u_x", Expanded_U_X),
           Check_Finite ("x_ref", X_Ref),
           Check_Non_Negative ("expanded_u_ref", Expanded_U_Ref));
   begin
      return
        (if Got.Kind /= Success
         then Got
         else
           Ratio
             (X - X_Ref, Root_Sum_Squares (Expanded_U_X, Expanded_U_Ref)));
   end En_Number;

   function Zeta_Score (X, U_X, X_Ref, U_Ref : Real) return Real_Result is
      Got : constant Real_Result :=
        First
          (Check_Finite ("x", X),
           Check_Non_Negative ("u_x", U_X),
           Check_Finite ("x_ref", X_Ref),
           Check_Non_Negative ("u_ref", U_Ref));
   begin
      return
        (if Got.Kind /= Success
         then Got
         else Ratio (X - X_Ref, Root_Sum_Squares (U_X, U_Ref)));
   end Zeta_Score;

   function Z_Score (X, Assigned, Sigma_Pt : Real) return Real_Result is
      Got : constant Real_Result :=
        First
          (Check_Finite ("x", X),
           Check_Finite ("assigned", Assigned),
           Check_Positive ("sigma_pt", Sigma_Pt),
           Ok);
   begin
      return
        (if Got.Kind /= Success
         then Got
         else Ratio (X - Assigned, Sigma_Pt));
   end Z_Score;

   function Z_Prime_Score
     (X, Assigned, Sigma_Pt, U_Assigned : Real) return Real_Result
   is
      Got : constant Real_Result :=
        First
          (Check_Finite ("x", X),
           Check_Finite ("assigned", Assigned),
           Check_Positive ("sigma_pt", Sigma_Pt),
           Check_Non_Negative ("u_assigned", U_Assigned));
   begin
      return
        (if Got.Kind /= Success
         then Got
         else
           Ratio (X - Assigned, Root_Sum_Squares (Sigma_Pt, U_Assigned)));
   end Z_Prime_Score;

   function Classify_Score
     (Score : Real; Kind : Score_Kind) return Class_Results.Result
   is
      Got          : constant Real_Result := Check_Finite ("score", Score);
      A            : constant Real := abs Score;
      First_Limit  : constant Real :=
        (if Kind = En
         then Real (En_Limit)
         else Real (Score_Warning_Limit));
      Second_Limit : constant Real :=
        (if Kind = En then Real (En_Limit) else Real (Score_Action_Limit));
   begin
      if Got.Kind /= Success then
         return Class_Results.Failed (Got);
      end if;
      return
        Class_Results.Ok
          (if A <= First_Limit
           then Satisfactory
           elsif A <= Second_Limit
           then Questionable
           else Unsatisfactory);
   end Classify_Score;

   function Make_Equivalence
     (D, U : Real) return Equivalence_Results.Result;

   function Make_Equivalence
     (D, U : Real) return Equivalence_Results.Result
   is
      Got : constant Real_Result :=
        First (R.Value_Of (U), R.Value_Of (D), R.Value_Of (2.0 * U), Ok);
   begin
      return
        (if Got.Kind = Success
         then Equivalence_Results.Ok ((D, U, 2.0 * U))
         else Equivalence_Results.Failed (Got));
   end Make_Equivalence;

   function Degree_Of_Equivalence
     (X, U_X, X_Ref, U_Ref, Covariance : Real)
      return Equivalence_Results.Result
   is
      Got : Real_Result :=
        First
          (Check_Finite ("x", X),
           Check_Non_Negative ("u_x", U_X),
           Check_Finite ("x_ref", X_Ref),
           Check_Non_Negative ("u_ref", U_Ref));
      Var : Real;
   begin
      if Got.Kind = Success then
         Got := Check_Finite ("covariance", Covariance);
      end if;
      if Got.Kind /= Success then
         return Equivalence_Results.Failed (Got);
      end if;
      Var := U_X * U_X + U_Ref * U_Ref - 2.0 * Covariance;
      if Var < 0.0 then
         return
           Equivalence_Results.Failed
             (R.No_Value_Failure
                ("the variance of the difference is negative"));
      end if;
      return Make_Equivalence (X - X_Ref, H.Sqrt (Var));
   end Degree_Of_Equivalence;

   function Pairwise_Degree_Of_Equivalence
     (X_I, U_I, X_J, U_J : Real) return Equivalence_Results.Result
   is (Degree_Of_Equivalence (X_I, U_I, X_J, U_J, 0.0));

   function Degree_Of_Equivalence_To_Weighted_Mean
     (Values, Uncertainties : Real_Array; I : Natural)
      return Equivalence_Results.Result
   is
      Got            : constant Real_Result :=
        Check_Lists (Values, Uncertainties);
      X_Ref, Sw, Var : Real;
   begin
      if Got.Kind /= Success then
         return Equivalence_Results.Failed (Got);
      elsif I >= Values'Length then
         return
           Equivalence_Results.Failed
             (R.Fail ("i", "must be less than the number of values"));
      end if;
      Weighted (Values, Uncertainties, 0.0, X_Ref, Sw);
      Var := Uncertainties (Uncertainties'First + I)**2 - 1.0 / Sw;
      if Var /= Var or else Var < 0.0 then
         return
           Equivalence_Results.Failed
             (R.No_Value_Failure
                ("the variance of the difference is not positive"));
      end if;
      return
        Make_Equivalence (Values (Values'First + I) - X_Ref, H.Sqrt (Var));
   end Degree_Of_Equivalence_To_Weighted_Mean;

   --  Q (chi2, dof) for whole degrees of freedom, by finite sums.
   function Chi_Square_Upper (Chi2 : Real; Dof : Natural) return Real;

   function Chi_Square_Upper (Chi2 : Real; Dof : Natural) return Real is
      Sum, Jf, Half_Chi : Real := 0.0;
      Ln_H              : Real;
      Tail              : Real_Result;
   begin
      if Chi2 <= 0.0 then
         return 1.0;
      end if;
      Half_Chi := Chi2 * 0.5;
      Ln_H := H.Log (Half_Chi);
      if Dof mod 2 = 0 then
         for J in 0 .. Dof / 2 - 1 loop
            Jf := Real (J);
            Sum :=
              Sum
              + H.Exp
                  (-Half_Chi
                   + Jf * Ln_H
                   - Real (St.Ln_Gamma (Long_Float (Jf + 1.0))));
         end loop;
      else
         for J in 1 .. (Dof - 1) / 2 loop
            Jf := Real (J) - 0.5;
            Sum :=
              Sum
              + H.Exp
                  (-Half_Chi
                   + Jf * Ln_H
                   - Real (St.Ln_Gamma (Long_Float (Jf + 1.0))));
         end loop;
         --  erfc (sqrt h) = 2 Phi (-sqrt (2 h)) = 2 Phi (-sqrt chi2).
         Tail := Nm.Normal_Cdf (-H.Sqrt (Chi2));
         if Tail.Kind = Success then
            Sum := Sum + 2.0 * Tail.Value;
         end if;
      end if;
      return Real'Min (Sum, 1.0);
   end Chi_Square_Upper;

   function Consistency_Chi_Square
     (Values, Uncertainties : Real_Array) return Chi_Square_Results.Result
   is
      Got   : constant Real_Result := Check_Lists (Values, Uncertainties);
      M, Sw : Real;
      Chi   : Real_Result;
   begin
      if Got.Kind /= Success then
         return Chi_Square_Results.Failed (Got);
      end if;
      Weighted (Values, Uncertainties, 0.0, M, Sw);
      Chi := R.Value_Of (Chi_Sum (Values, Uncertainties, 0.0, M));
      if Chi.Kind /= Success then
         return Chi_Square_Results.Failed (Chi);
      end if;
      return
        Chi_Square_Results.Ok
          ((Chi.Value,
            Values'Length - 1,
            Chi_Square_Upper (Chi.Value, Values'Length - 1)));
   end Consistency_Chi_Square;

   function Consensus_From
     (Values, Uncertainties : Real_Array; Tau2 : Real)
      return Consensus_Results.Result;

   function Consensus_From
     (Values, Uncertainties : Real_Array; Tau2 : Real)
      return Consensus_Results.Result
   is
      M, Sw : Real;
      Got   : Real_Result;
   begin
      Weighted (Values, Uncertainties, Tau2, M, Sw);
      Got :=
        First (R.Value_Of (M), R.Value_Of (H.Sqrt (1.0 / Sw)), Ok, Ok);
      return
        (if Got.Kind = Success
         then Consensus_Results.Ok ((M, H.Sqrt (1.0 / Sw), Tau2))
         else Consensus_Results.Failed (Got));
   end Consensus_From;

   function Consensus_Dersimonian_Laird
     (Values, Uncertainties : Real_Array) return Consensus_Results.Result
   is
      Got          : constant Real_Result :=
        Check_Lists (Values, Uncertainties);
      M, S1, S2, W : Real;
      Tau          : Real_Result;
   begin
      if Got.Kind /= Success then
         return Consensus_Results.Failed (Got);
      end if;
      Weighted (Values, Uncertainties, 0.0, M, S1);
      S2 := 0.0;
      for U of Uncertainties loop
         W := 1.0 / (U * U);
         S2 := S2 + W * W;
      end loop;
      Tau :=
        R.Value_Of
          ((Chi_Sum (Values, Uncertainties, 0.0, M)
            - Real (Values'Length - 1))
           / (S1 - S2 / S1));
      if Tau.Kind /= Success then
         return Consensus_Results.Failed (Tau);
      end if;
      return
        Consensus_From (Values, Uncertainties, Real'Max (Tau.Value, 0.0));
   end Consensus_Dersimonian_Laird;

   function Mandel_Paule_F
     (Values, Uncertainties : Real_Array; Tau2, Dof : Real) return Real;

   function Mandel_Paule_F
     (Values, Uncertainties : Real_Array; Tau2, Dof : Real) return Real
   is
      M, Sw : Real;
   begin
      Weighted (Values, Uncertainties, Tau2, M, Sw);
      return Chi_Sum (Values, Uncertainties, Tau2, M) - Dof;
   end Mandel_Paule_F;

   function Consensus_Mandel_Paule
     (Values, Uncertainties : Real_Array) return Consensus_Results.Result
   is
      Got      : constant Real_Result :=
        Check_Lists (Values, Uncertainties);
      Dof      : constant Real := Real (Values'Length - 1);
      Lo       : Real := 0.0;
      Hi       : Real := 1.0;
      Min, Max : Real := 0.0;

      Mid       : Real;
      Bracketed : Boolean := False;
   begin
      if Got.Kind /= Success then
         return Consensus_Results.Failed (Got);
      elsif Mandel_Paule_F (Values, Uncertainties, 0.0, Dof) <= 0.0 then
         return Consensus_From (Values, Uncertainties, 0.0);
      end if;
      Min := Values (Values'First);
      Max := Min;
      for V of Values loop
         Min := Real'Min (Min, V);
         Max := Real'Max (Max, V);
      end loop;
      if Max - Min > 0.0 then
         Hi := (Max - Min)**2;
      end if;
      for Step in 1 .. Bracket_Steps loop
         if Mandel_Paule_F (Values, Uncertainties, Hi, Dof) <= 0.0 then
            Bracketed := True;
            exit;
         end if;
         Lo := Hi;
         Hi := Hi * 2.0;
         exit when not R.Finite (Hi);
      end loop;
      if not Bracketed then
         return
           Consensus_Results.Failed
             (Real_Result'
                (No_Convergence,
                 0,
                 30,
                 No_Convergence_Error
                   ("no bracket of the Mandel-Paule root")));
      end if;
      for Step in 1 .. Bisection_Steps loop
         Mid := Lo + (Hi - Lo) * 0.5;
         exit when Mid <= Lo or else Mid >= Hi;
         if Mandel_Paule_F (Values, Uncertainties, Mid, Dof) > 0.0 then
            Lo := Mid;
         else
            Hi := Mid;
         end if;
      end loop;
      return Consensus_From (Values, Uncertainties, Lo + (Hi - Lo) * 0.5);
   end Consensus_Mandel_Paule;
end Ricemath_Gum.Comparison;
