with Ada.Containers.Generic_Array_Sort;
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Text_IO;
with Ricemath_Gum.Results;

package body Ricemath_Gum.Summary is
   use N;
   package H is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package R is new Ricemath_Gum.Results (N);
   package Long_IO is new Ada.Text_IO.Float_IO (Long_Float);
   procedure Sort is new
     Ada.Containers.Generic_Array_Sort (Natural, Real, Real_Array);

   Few : constant String := "too few values for p";

   function Ok return Real_Result
   is (R.Success_Of (0.0));
   function Check_All_Finite
     (Name : String; S : Real_Array) return Real_Result
   is (if (for all V of S => R.Finite (V))
       then Ok
       else R.Fail (Name, "each value must be finite"));
   function Check_Len
     (Name : String; S : Real_Array; Len : Natural) return Real_Result
   is (if S'Length = Len
       then Ok
       else R.Fail (Name, "has the wrong length"));

   procedure Set (Check : Real_Result; Failure : out Ricemath_Gum.Error);
   procedure Set (Check : Real_Result; Failure : out Ricemath_Gum.Error) is
   begin
      if Check.Kind = Success then
         Failure := (Kind => Success, others => <>);
      else
         Failure := Check.Failure;
      end if;
   end Set;

   --  Rank is one-based, as the ranks of the Rust code. A rank outside
   --  the array gives NaN, as the Rust helper "entry".
   function At_Rank (S : Real_Array; Rank : Count) return Real
   is (if Rank >= 1 and then Rank <= Count (S'Length)
       then S (S'First + Natural (Rank) - 1)
       else NaN);

   type Accumulator is record
      Sum, Compensation : Real := 0.0;
   end record;

   procedure Add (A : in out Accumulator; V : Real);
   procedure Add (A : in out Accumulator; V : Real) is
      Next : constant Real := A.Sum + V;
      Lost : constant Real :=
        (if abs A.Sum >= abs V
         then (A.Sum - Next) + V
         else (V - Next) + A.Sum);
   begin
      A.Compensation := A.Compensation + Lost;
      A.Sum := Next;
   end Add;
   function Total (A : Accumulator) return Real
   is (A.Sum + A.Compensation);

   function Observation_Count
     (Name : String; X : Real_Array) return Real_Result;
   function Paired_Count (X, Y : Real_Array) return Real_Result;
   function Mean_Of (X : Real_Array) return Real_Result;
   function Evaluate_Observations
     (X : Real_Array; Result : out Type_A) return Real_Result;
   function Covariance_Of_Means
     (X, Y : Real_Array; Mx, My : Real) return Real_Result;
   procedure Shortest_Ends
     (Values : Real_Array; Q : Count; Low, High : out Real);
   function Numerical_Tolerance
     (U : Real; Significant : Positive) return Real;
   function Multivariate_Shape
     (Values : Real_Array; M : Natural; Trials : out Natural)
      return Real_Result;
   function Factor
     (Covariance : Real_Array; M : Natural; Work : in out Real_Array)
      return Real_Result;
   function Squared_Distance
     (Values   : Real_Array;
      Row      : Natural;
      M        : Natural;
      Estimate : Real_Array;
      Work     : in out Real_Array) return Real_Result;

   function Observation_Count
     (Name : String; X : Real_Array) return Real_Result
   is (if X'Length < 2
       then R.Fail (Name, "at least two observations required")
       else Check_All_Finite (Name, X));

   function Paired_Count (X, Y : Real_Array) return Real_Result is
      Check : Real_Result := Observation_Count ("x", X);
   begin
      if Check.Kind = Success then
         Check := Check_Len ("y", Y, X'Length);
      end if;
      if Check.Kind = Success then
         Check := Check_All_Finite ("y", Y);
      end if;
      return Check;
   end Paired_Count;

   function Mean_Of (X : Real_Array) return Real_Result is
      Acc : Accumulator;
   begin
      for V of X loop
         Add (Acc, V);
      end loop;
      return R.Value_Of (Total (Acc) / Real (X'Length));
   end Mean_Of;

   function Evaluate_Observations
     (X : Real_Array; Result : out Type_A) return Real_Result
   is
      Count_X : constant Natural := X'Length;
      Acc     : Accumulator;
      Mean    : constant Real_Result := Mean_Of (X);
      Sd, Se  : Real_Result;
   begin
      Result := (others => 0.0);
      if Mean.Kind /= Success then
         return Mean;
      end if;
      for V of X loop
         Add (Acc, (V - Mean.Value) * (V - Mean.Value));
      end loop;
      Sd := R.Value_Of (H.Sqrt (Total (Acc) / Real (Count_X - 1)));
      if Sd.Kind /= Success then
         return Sd;
      end if;
      Se := R.Value_Of (Sd.Value / H.Sqrt (Real (Count_X)));
      if Se.Kind /= Success then
         return Se;
      end if;
      Result := (Mean.Value, Sd.Value, Se.Value, Real (Count_X - 1));
      return Ok;
   end Evaluate_Observations;

   function Covariance_Of_Means
     (X, Y : Real_Array; Mx, My : Real) return Real_Result
   is
      Acc : Accumulator;
      Nn  : constant Real := Real (X'Length);
   begin
      for K in 0 .. X'Length - 1 loop
         Add (Acc, (X (X'First + K) - Mx) * (Y (Y'First + K) - My));
      end loop;
      return R.Value_Of (Total (Acc) / (Nn * (Nn - 1.0)));
   end Covariance_Of_Means;

   procedure Type_A_Evaluation
     (Values  : Real_Array;
      Result  : out Type_A;
      Failure : out Ricemath_Gum.Error)
   is
      Check : Real_Result := Observation_Count ("values", Values);
   begin
      Result := (others => 0.0);
      if Check.Kind = Success then
         Check := Evaluate_Observations (Values, Result);
      end if;
      Set (Check, Failure);
   end Type_A_Evaluation;

   function Type_A_Covariance_Of_Means
     (X, Y : Real_Array) return Real_Result
   is
      Check  : constant Real_Result := Paired_Count (X, Y);
      Mx, My : Real_Result;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      Mx := Mean_Of (X);
      if Mx.Kind /= Success then
         return Mx;
      end if;
      My := Mean_Of (Y);
      if My.Kind /= Success then
         return My;
      end if;
      return Covariance_Of_Means (X, Y, Mx.Value, My.Value);
   end Type_A_Covariance_Of_Means;

   function Type_A_Correlation (X, Y : Real_Array) return Real_Result is
      Check : Real_Result := Paired_Count (X, Y);
      A, B  : Type_A;
      Cov   : Real_Result;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      Check := Evaluate_Observations (X, A);
      if Check.Kind = Success then
         Check := Evaluate_Observations (Y, B);
      end if;
      if Check.Kind /= Success then
         return Check;
      end if;
      if A.Standard_Uncertainty <= 0.0
        or else B.Standard_Uncertainty <= 0.0
      then
         return R.No_Value_Failure ("a mean has zero uncertainty");
      end if;
      Cov := Covariance_Of_Means (X, Y, A.Mean, B.Mean);
      if Cov.Kind /= Success then
         return Cov;
      end if;
      Check :=
        R.Value_Of
          (Cov.Value / (A.Standard_Uncertainty * B.Standard_Uncertainty));
      if Check.Kind /= Success then
         return Check;
      end if;
      return R.Success_Of (Real'Min (Real'Max (Check.Value, -1.0), 1.0));
   end Type_A_Correlation;

   procedure U32_Floor
     (V : Long_Float; Result : out Count; Found : out Boolean)
   is
      Limit : constant Long_Float := Long_Float (Count'Last);
   begin
      Result := 0;
      Found := False;
      if not (abs V <= Long_Float'Last) or else V < 0.0 then
         return;
      elsif V >= Limit then
         Found := V < Limit + 1.0;
         Result := Count'Last;
      else
         Found := True;
         Result := Count (Long_Float'Floor (V));
      end if;
   end U32_Floor;

   procedure Coverage_Counts
     (M       : Count;
      P       : Long_Float;
      Q, R    : out Count;
      Failure : out Ricemath_Gum.Error)
   is
      Q_Floor : Count;
      Found   : Boolean;
      Gap     : Count;
   begin
      Q := 0;
      R := 0;
      Failure := Invalid ("values", Few);
      U32_Floor
        (Long_Float'Floor (P * Long_Float (M) + 0.5), Q_Floor, Found);
      if not Found or else Q_Floor < 1 or else Q_Floor > M then
         return;
      end if;
      Gap := M - Q_Floor;
      R := (if Gap mod 2 = 0 then Gap / 2 else (Gap + 1) / 2);
      if R < 1 or else R + Q_Floor > M then
         R := 0;
         return;
      end if;
      Q := Q_Floor;
      Failure := (Kind => Success, others => <>);
   end Coverage_Counts;

   --  The ends of the shortest interval of q values (first on ties).
   procedure Shortest_Ends
     (Values : Real_Array; Q : Count; Low, High : out Real)
   is
      Last       : constant Count := Count (Values'Length) - Q;
      Best       : Count := 1;
      Best_Width : Real := At_Rank (Values, 1 + Q) - At_Rank (Values, 1);
      Width      : Real;
   begin
      for S in 2 .. Last loop
         Width := At_Rank (Values, S + Q) - At_Rank (Values, S);
         if Width < Best_Width then
            Best_Width := Width;
            Best := S;
         end if;
      end loop;
      Low := At_Rank (Values, Best);
      High := At_Rank (Values, Best + Q);
   end Shortest_Ends;

   procedure Mc_Summary
     (Values  : in out Real_Array;
      P       : Real;
      Result  : out N.Mc_Summary;
      Failure : out Ricemath_Gum.Error)
   is
      Check     : Real_Result := Check_All_Finite ("values", Values);
      M, Q, Rho : Count;
      Mean, U   : Real_Result;
      Acc       : Accumulator;
   begin
      Result := (others => 0.0);
      if Check.Kind = Success
        and then not (R.Finite (P) and then P > 0.0 and then P < 1.0)
      then
         Check := R.Fail ("p", "must be finite and in (0, 1)");
      end if;
      if Check.Kind /= Success then
         Set (Check, Failure);
         return;
      end if;
      M := Count (Values'Length);
      Coverage_Counts (M, Long_Float (P), Q, Rho, Failure);
      if Failure.Kind /= Success then
         return;
      end if;
      Sort (Values);
      Mean := Mean_Of (Values);
      if Mean.Kind /= Success then
         Set (Mean, Failure);
         return;
      end if;
      if M < 2 then
         Failure := Invalid ("values", Few);
         return;
      end if;
      for V of Values loop
         Add (Acc, (V - Mean.Value) * (V - Mean.Value));
      end loop;
      U := R.Value_Of (H.Sqrt (Total (Acc) / Real (M - 1)));
      if U.Kind /= Success then
         Set (U, Failure);
         return;
      end if;
      Result.Mean := Mean.Value;
      Result.Standard_Uncertainty := U.Value;
      Shortest_Ends (Values, Q, Result.Shortest_Low, Result.Shortest_High);
      Result.Symmetric_Low := At_Rank (Values, Rho);
      Result.Symmetric_High := At_Rank (Values, Rho + Q);
   end Mc_Summary;

   --  Half of 10^(e - digits + 1), e the decimal exponent of U after
   --  rounding to the digits. The text has at least two significant
   --  digits; one digit is rounded here from the second.
   function Numerical_Tolerance
     (U : Real; Significant : Positive) return Real
   is
      Text    : String (1 .. 40) := [others => ' '];
      Marker  : Natural := 0;
      Sign    : Integer := 1;
      Exp_Val : Integer := 0;
      Lead    : Natural := 0;
   begin
      Long_IO.Put
        (Text,
         Long_Float (U),
         Aft => Integer'Max (Significant - 1, 1),
         Exp => 3);
      for I in Text'Range loop
         if Text (I) = 'E' then
            Marker := I;
         elsif Marker = 0 and then Text (I) in '0' .. '9' then
            if Lead = 0 then
               Lead := I;
            end if;
         end if;
      end loop;
      for I in Marker + 1 .. Text'Last loop
         if Text (I) = '-' then
            Sign := -1;
         elsif Text (I) in '0' .. '9' then
            Exp_Val := Exp_Val * 10 + Character'Pos (Text (I)) - 48;
         end if;
      end loop;
      Exp_Val := Sign * Exp_Val;
      if Significant = 1 and then Text (Lead + 2) >= '5' then
         if Text (Lead) = '9' then
            Exp_Val := Exp_Val + 1;
         end if;
      end if;
      return Real (0.5 * 10.0**(Exp_Val - (Significant - 1)));
   end Numerical_Tolerance;

   procedure Gum_Validation
     (Y, U_Expanded, Low, High, U_Mc : Real;
      Significant_Digits             : Natural;
      Result                         : out N.Gum_Validation;
      Failure                        : out Ricemath_Gum.Error)
   is
      Name                : constant String :=
        (if not R.Finite (Y)
         then "y"
         elsif not (R.Finite (U_Expanded) and then U_Expanded >= 0.0)
         then "u_expanded"
         elsif not R.Finite (Low)
         then "low"
         elsif not (R.Finite (High) and then High >= Low)
         then "high"
         elsif not (R.Finite (U_Mc) and then U_Mc > 0.0)
         then "u_mc"
         elsif Significant_Digits not in 1 .. 6
         then "significant_digits"
         else "");
      Delta_Value         : Real;
      Low_Diff, High_Diff : Real_Result;
   begin
      Result := (0.0, 0.0, 0.0, False);
      if Name /= "" then
         Failure := Invalid (Name, "outside the argument domain");
         return;
      end if;
      Delta_Value := Numerical_Tolerance (U_Mc, Significant_Digits);
      Low_Diff := R.Value_Of (abs (Y - U_Expanded - Low));
      High_Diff := R.Value_Of (abs (Y + U_Expanded - High));
      if Low_Diff.Kind /= Success then
         Set (Low_Diff, Failure);
      elsif High_Diff.Kind /= Success then
         Set (High_Diff, Failure);
      else
         Set (Ok, Failure);
         Result :=
           (Low_Diff.Value,
            High_Diff.Value,
            Delta_Value,
            Low_Diff.Value <= Delta_Value
            and then High_Diff.Value <= Delta_Value);
      end if;
   end Gum_Validation;

   --  Checks of the trials; Trials is the number of rows.
   function Multivariate_Shape
     (Values : Real_Array; M : Natural; Trials : out Natural)
      return Real_Result
   is
      Check : constant Real_Result := Check_All_Finite ("values", Values);
   begin
      Trials := 0;
      if Check.Kind /= Success then
         return Check;
      elsif M = 0 or else Values'Length mod M /= 0 then
         return R.Fail ("m", "must be positive and divide values.len()");
      elsif Values'Length / M < 2 then
         return R.Fail ("values", "at least two trials required");
      end if;
      Trials := Values'Length / M;
      return Ok;
   end Multivariate_Shape;

   procedure Mc_Multivariate_Summary
     (Values     : Real_Array;
      M          : Natural;
      Estimate   : in out Real_Array;
      Covariance : in out Real_Array;
      Failure    : out Ricemath_Gum.Error)
   is
      Trials : Natural;
      Check  : Real_Result := Multivariate_Shape (Values, M, Trials);
      Item   : Real_Result;
      Acc    : Accumulator;
   begin
      if Check.Kind = Success then
         Check := Check_Len ("estimate", Estimate, M);
      end if;
      if Check.Kind = Success then
         Check := Check_Len ("covariance", Covariance, M * M);
      end if;
      Set (Check, Failure);
      if Check.Kind /= Success then
         return;
      end if;
      for I in 0 .. M - 1 loop
         Acc := (others => 0.0);
         for T in 0 .. Trials - 1 loop
            Add (Acc, Values (Values'First + T * M + I));
         end loop;
         Item := R.Value_Of (Total (Acc) / Real (Trials));
         if Item.Kind /= Success then
            Set (Item, Failure);
            return;
         end if;
         Estimate (Estimate'First + I) := Item.Value;
      end loop;
      for Ij in 0 .. M * M - 1 loop
         Acc := (others => 0.0);
         for T in 0 .. Trials - 1 loop
            Add
              (Acc,
               (Values (Values'First + T * M + Ij / M)
                - Estimate (Estimate'First + Ij / M))
               * (Values (Values'First + T * M + Ij mod M)
                  - Estimate (Estimate'First + Ij mod M)));
         end loop;
         Item := R.Value_Of (Total (Acc) / Real (Trials - 1));
         if Item.Kind /= Success then
            Set (Item, Failure);
            return;
         end if;
         Covariance (Covariance'First + Ij) := Item.Value;
      end loop;
   end Mc_Multivariate_Summary;

   --  Cholesky factor of Covariance in the first M*M values of Work.
   function Factor
     (Covariance : Real_Array; M : Natural; Work : in out Real_Array)
      return Real_Result
   is
      B     : constant Natural := Work'First;
      Acc   : Accumulator;
      Pivot : Real_Result;
      Item  : Real_Result;
   begin
      for I in 0 .. M - 1 loop
         for J in 0 .. I loop
            Acc := (others => 0.0);
            for K in 0 .. J - 1 loop
               Add (Acc, Work (B + I * M + K) * Work (B + J * M + K));
            end loop;
            Pivot :=
              R.Value_Of
                (Covariance (Covariance'First + I * M + J) - Total (Acc));
            if Pivot.Kind /= Success then
               return Pivot;
            elsif I = J and then Pivot.Value <= 0.0 then
               return
                 R.No_Value_Failure
                   ("covariance is not positive definite");
            end if;
            Item :=
              R.Value_Of
                (if I = J
                 then H.Sqrt (Pivot.Value)
                 else Pivot.Value / Work (B + J * M + J));
            if Item.Kind /= Success then
               return Item;
            end if;
            Work (B + I * M + J) := Item.Value;
         end loop;
      end loop;
      return Ok;
   end Factor;

   --  Squared distance of one trial; Z is kept in row 0 of Work after
   --  the diagonal, as in the Rust code.
   function Squared_Distance
     (Values   : Real_Array;
      Row      : Natural;
      M        : Natural;
      Estimate : Real_Array;
      Work     : in out Real_Array) return Real_Result
   is
      B      : constant Natural := Work'First;
      Square : Real := 0.0;
      Acc    : Accumulator;
      Z      : Real_Result;
   begin
      for I in 0 .. M - 1 loop
         Acc := (others => 0.0);
         for J in 0 .. I - 1 loop
            Add (Acc, Work (B + I * M + J) * Work (B + J + 1));
         end loop;
         Z :=
           R.Value_Of
             ((Values (Values'First + Row * M + I)
               - Estimate (Estimate'First + I)
               - Total (Acc))
              / Work (B + I * M + I));
         if Z.Kind /= Success then
            return Z;
         end if;
         if I + 1 < M then
            Work (B + I + 1) := Z.Value;
         end if;
         Square := Square + Z.Value * Z.Value;
      end loop;
      return R.Value_Of (Square);
   end Squared_Distance;

   function Mc_Coverage_Region_Factor
     (Values     : Real_Array;
      M          : Natural;
      Estimate   : Real_Array;
      Covariance : Real_Array;
      P          : Real;
      Work       : in out Real_Array) return Real_Result
   is
      Trials   : Natural;
      Check    : Real_Result := Multivariate_Shape (Values, M, Trials);
      Q        : Count;
      Found    : Boolean;
      Distance : Real_Result;
   begin
      if Check.Kind = Success then
         Check := Check_Len ("estimate", Estimate, M);
      end if;
      if Check.Kind = Success then
         Check := Check_All_Finite ("estimate", Estimate);
      end if;
      if Check.Kind = Success then
         Check := Check_Len ("covariance", Covariance, M * M);
      end if;
      if Check.Kind = Success then
         Check := Check_All_Finite ("covariance", Covariance);
      end if;
      if Check.Kind = Success
        and then not (R.Finite (P) and then P > 0.0 and then P < 1.0)
      then
         Check := R.Fail ("p", "must be finite and in (0, 1)");
      end if;
      if Check.Kind = Success then
         Check := Check_Len ("work", Work, M * M + Trials);
      end if;
      if Check.Kind /= Success then
         return Check;
      end if;
      U32_Floor (Long_Float (P) * Long_Float (Trials) + 0.5, Q, Found);
      if not Found or else Q < 1 or else Q > Count (Trials) then
         return R.Fail ("values", Few);
      end if;
      Check := Factor (Covariance, M, Work);
      if Check.Kind /= Success then
         return Check;
      end if;
      for Row in 0 .. Trials - 1 loop
         Distance := Squared_Distance (Values, Row, M, Estimate, Work);
         if Distance.Kind /= Success then
            return Distance;
         end if;
         Work (Work'First + M * M + Row) := Distance.Value;
      end loop;
      Sort (Work (Work'First + M * M .. Work'Last));
      return
        R.Value_Of
          (H.Sqrt (At_Rank (Work (Work'First + M * M .. Work'Last), Q)));
   end Mc_Coverage_Region_Factor;
end Ricemath_Gum.Summary;
