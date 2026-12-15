with AUnit.Assertions;
with Fixtures;
with Ricemath_Gum.Results;
with Ricemath_Gum.Summary;

package body Summary_Tests is
   use AUnit.Assertions;
   use all type Ricemath_Gum.Status_Kind;

   generic
      type Real is digits <>;
   procedure Check_Real (Path : String);

   procedure Check_Real (Path : String) is
      package F is new Fixtures.Replay (Real);
      package S is new Ricemath_Gum.Summary (F.N);
      package R is new Ricemath_Gum.Results (F.N);
      use F.N;

      function Golden (M : Natural; A, B : Long_Float) return Real_Array;
      function Golden (M : Natural; A, B : Long_Float) return Real_Array is
         Result : Real_Array (0 .. M - 1);
         X, W   : Long_Float;
      begin
         --  The golden set of the module doc.
         for K in Result'Range loop
            X := Long_Float (K + 1) * 0.6180339887498949;
            W := X - Long_Float'Floor (X);
            Result (K) := Real (A + B * ((W * W) * W));
         end loop;
         return Result;
      end Golden;

      function Replay
        (V : String; Size : Natural; A : Real_Array) return Real_Result;
      function Replay
        (V : String; Size : Natural; A : Real_Array) return Real_Result
      is
         Parts   : constant Fixtures.Strings.Vector :=
           Fixtures.Split (V, '/');
         Head    : constant String := Parts.Element (1);
         Is_Gold : constant Boolean := Head (Head'First) = 'g';
         Values  : Real_Array :=
           (if Is_Gold
            then
              Golden
                (Natural'Value (Head (Head'First + 1 .. Head'Last)),
                 Long_Float (A (A'First + 1)),
                 Long_Float (A (A'First + 2)))
            else A (A'First .. A'First + Size - 1));
         P       : constant Real :=
           (if Is_Gold then A (A'First + 3) else A (A'First + Size));
         Output  : Mc_Summary;
         Failure : Ricemath_Gum.Error;
         Field   : constant String := Parts (2);
      begin
         S.Mc_Summary (Values, P, Output, Failure);
         if Failure.Kind = Invalid_Input then
            return R.Fail (Failure.Name, Failure.Reason);
         elsif Failure.Kind /= Success then
            return R.No_Value_Failure (Failure.Reason);
         end if;
         return
           R.Success_Of
             (if Field = "mean"
              then Output.Mean
              elsif Field = "u"
              then Output.Standard_Uncertainty
              elsif Field = "sym_low"
              then Output.Symmetric_Low
              elsif Field = "sym_high"
              then Output.Symmetric_High
              elsif Field = "short_low"
              then Output.Shortest_Low
              else Output.Shortest_High);
      end Replay;

      function Near (A, B : Real; Scale : Real := 4.0) return Boolean
      is (abs (A - B) <= Scale * Epsilon * Real'Max (1.0, abs B));

      procedure Summary_Properties;
      procedure Summary_Properties is
         Unsorted : Real_Array :=
           [3.0, -1.5, 4.0, 0.25, 4.0, -8.0, 1.0, 2.5];
         Gold     : Real_Array := Golden (2000, 0.0, 1.0);
         Same     : Real_Array (1 .. 50) := [others => 2.5];
         Not_Num  : Real_Array := [1.0, NaN, 1.0];
         Few      : Real_Array := [1.0, 2.0, 3.0];
         Output   : Mc_Summary;
         Failure  : Ricemath_Gum.Error;
      begin
         --  Given unsorted values, when summarised, then they are sorted
         --  and the mean is inside.
         S.Mc_Summary (Unsorted, 0.5, Output, Failure);
         Assert (Failure.Kind = Success, "unsorted");
         Assert
           ((for all I in Unsorted'First + 1 .. Unsorted'Last =>
               Unsorted (I - 1) <= Unsorted (I)),
            "sorted");
         Assert
           (Output.Mean >= Unsorted (Unsorted'First)
            and then Output.Mean <= Unsorted (Unsorted'Last),
            "mean inside");
         --  Given the golden set, then the shortest interval is not wider.
         S.Mc_Summary (Gold, 0.95, Output, Failure);
         Assert
           (Failure.Kind = Success
            and then Output.Shortest_High - Output.Shortest_Low
                     <= Output.Symmetric_High - Output.Symmetric_Low,
            "shortest not wider");
         --  Given constant values, then every end equals the value.
         S.Mc_Summary (Same, 0.95, Output, Failure);
         Assert
           (Failure.Kind = Success
            and then Output.Standard_Uncertainty = 0.0
            and then Output.Mean = 2.5
            and then Output.Symmetric_Low = 2.5
            and then Output.Symmetric_High = 2.5
            and then Output.Shortest_Low = 2.5
            and then Output.Shortest_High = 2.5,
            "constant");
         --  Given a NaN or too few values, then "values" is rejected.
         S.Mc_Summary (Not_Num, 0.5, Output, Failure);
         Assert
           (Failure.Kind = Invalid_Input and then Failure.Name = "values",
            "nan");
         S.Mc_Summary (Few, 0.95, Output, Failure);
         Assert
           (Failure.Kind = Invalid_Input and then Failure.Name = "values",
            "few");
      end Summary_Properties;

      procedure Counts_Properties;
      procedure Counts_Properties is
         Q, Rho    : S.Count;
         Found     : Boolean;
         Floor_V   : S.Count;
         Failure   : Ricemath_Gum.Error;
         type Pair is record
            M    : S.Count;
            P    : Long_Float;
            Q, R : S.Count;
         end record;
         Pairs     : constant array (1 .. 5) of Pair :=
           [(3, 1.0 / 3.0, 1, 1),
            (4, 0.5, 2, 1),
            (5, 0.4, 2, 2),
            (4, 0.75, 3, 1),
            (S.Count'Last,
             1.0 / Long_Float (S.Count'Last),
             1,
             S.Count'Last / 2)];
         Bad       : constant array (1 .. 4) of Long_Float :=
           [Long_Float (Infinity), -1.0, -0.5, 4294967296.0];
         Bad_Pairs : constant array (1 .. 4) of Pair :=
           [(4, 0.0, 0, 0),
            (4, 1.0, 0, 0),
            (4, 2.0, 0, 0),
            (0, 0.5, 0, 0)];
      begin
         --  Given non-finite or negative values, then no count.
         for V of Bad loop
            S.U32_Floor (V, Floor_V, Found);
            Assert (not Found, "floor domain");
         end loop;
         --  Given edge values, then the floor is exact.
         S.U32_Floor (0.5, Floor_V, Found);
         Assert (Found and then Floor_V = 0, "floor 0.5");
         S.U32_Floor (1.5, Floor_V, Found);
         Assert (Found and then Floor_V = 1, "floor 1.5");
         S.U32_Floor (2147483648.0, Floor_V, Found);
         Assert (Found and then Floor_V = 2147483648, "floor 2^31");
         S.U32_Floor (4294967294.5, Floor_V, Found);
         Assert (Found and then Floor_V = S.Count'Last - 1, "floor max-1");
         S.U32_Floor (4294967295.5, Floor_V, Found);
         Assert (Found and then Floor_V = S.Count'Last, "floor max");
         --  Given rank and parity edges, then q and r agree with Rust.
         for E of Pairs loop
            S.Coverage_Counts (E.M, E.P, Q, Rho, Failure);
            Assert
              (Failure.Kind = Success and then Q = E.Q and then Rho = E.R,
               "counts");
         end loop;
         for E of Bad_Pairs loop
            S.Coverage_Counts (E.M, E.P, Q, Rho, Failure);
            Assert (Failure.Kind = Invalid_Input, "counts error");
         end loop;
      end Counts_Properties;

      procedure Other_Properties;
      procedure Other_Properties is
         Data    : constant Real_Array := [1.0, 2.0, 3.0, 4.0];
         Double  : constant Real_Array := [2.0, 4.0, 6.0, 8.0];
         Mixed   : constant Real_Array := [4.0, 1.0, 3.0, 2.0];
         Flat    : constant Real_Array := [1.0, 1.0, 1.0, 1.0];
         Output  : Type_A;
         Failure : Ricemath_Gum.Error;
         Got     : Real_Result;
         Check   : Gum_Validation;
         Mean    : Real_Array (0 .. 1);
         Cov     : Real_Array (0 .. 3);
         Trials  : constant Real_Array :=
           [1.0, 2.0, 2.0, 5.0, 3.0, 7.0, 4.0, 8.0];
         Work    : Real_Array (0 .. 7);
      begin
         --  Given 1, 2, 3, 4, then mean 2.5, u = s / 2 and nu = 3.
         S.Type_A_Evaluation (Data, Output, Failure);
         Assert
           (Failure.Kind = Success
            and then Near (Output.Mean, 2.5)
            and then Near (Output.Standard_Deviation, 1.2909944487358056)
            and then Near (Output.Standard_Uncertainty, 0.6454972243679028)
            and then Output.Degrees_Of_Freedom = 3.0,
            "type a");
         S.Type_A_Evaluation ([1.0], Output, Failure);
         Assert
           (Failure.Kind = Invalid_Input and then Failure.Name = "values",
            "one value");
         S.Type_A_Evaluation ([1.0, NaN], Output, Failure);
         Assert (Failure.Kind = Invalid_Input, "nan value");
         --  Given y = 2x, then covariance of means and correlation.
         Got := S.Type_A_Covariance_Of_Means (Data, Double);
         Assert
           (Got.Kind = Success
            and then Near (Got.Value, 2.0 * 1.6666666666666667 / 4.0),
            "covariance");
         Got := S.Type_A_Correlation (Data, Double);
         Assert
           (Got.Kind = Success and then Near (Got.Value, 1.0), "r = 1");
         Got := S.Type_A_Correlation (Data, Mixed);
         Assert
           (Got.Kind = Success and then Near (Got.Value, 0.0, 40.0),
            "r = 0");
         Got := S.Type_A_Correlation (Data, Flat);
         Assert (Got.Kind = No_Value, "zero uncertainty");
         Got := S.Type_A_Correlation (Data, [1.0, 2.0]);
         Assert
           (Got.Kind = Invalid_Input and then Got.Failure.Name = "y",
            "y length");
         --  Given a valid validation, then delta = 0.5 * 10^(e - d + 1).
         S.Gum_Validation (1.0, 0.5, 0.5, 1.5, 0.01, 2, Check, Failure);
         Assert
           (Failure.Kind = Success
            and then Check.Passed
            and then abs (Check.Numerical_Delta - 0.0005)
                     <= 1.0E-6 * 0.0005,
            "validation");
         S.Gum_Validation (1.0, 0.5, 0.5, 1.5, 0.96, 1, Check, Failure);
         Assert
           (Failure.Kind = Success
            and then abs (Check.Numerical_Delta - 0.5) <= 1.0E-6,
            "delta one digit");
         S.Gum_Validation (1.0, 0.5, 0.5, 1.5, 0.01, 7, Check, Failure);
         Assert
           (Failure.Kind = Invalid_Input
            and then Failure.Name = "significant_digits",
            "digits");
         S.Gum_Validation (1.0, 0.5, 2.0, 1.5, 0.01, 2, Check, Failure);
         Assert
           (Failure.Kind = Invalid_Input and then Failure.Name = "high",
            "high");
         --  Given four trials of two outputs, then mean and covariance.
         S.Mc_Multivariate_Summary (Trials, 2, Mean, Cov, Failure);
         Assert
           (Failure.Kind = Success
            and then Near (Mean (0), 2.5)
            and then Near (Mean (1), 5.5)
            and then Near (Cov (0), 1.6666666666666667)
            and then Near (Cov (1), Cov (2)),
            "multivariate");
         S.Mc_Multivariate_Summary (Trials, 3, Mean, Cov, Failure);
         Assert
           (Failure.Kind = Invalid_Input and then Failure.Name = "m", "m");
         --  Given the covariance, then the factor is positive.
         Got :=
           S.Mc_Coverage_Region_Factor (Trials, 2, Mean, Cov, 0.5, Work);
         Assert
           (Got.Kind = Success and then Got.Value > 0.0, "region factor");
         Got :=
           S.Mc_Coverage_Region_Factor (Trials, 2, Mean, Cov, 1.0, Work);
         Assert
           (Got.Kind = Invalid_Input and then Got.Failure.Name = "p", "p");
         Got :=
           S.Mc_Coverage_Region_Factor
             (Trials, 2, Mean, [1.0, 2.0, 2.0, 1.0], 0.5, Work);
         Assert (Got.Kind = No_Value, "not positive definite");
      end Other_Properties;

      Report : F.Report;
   begin
      Report := F.Run (Path, "mc_summary", Replay'Access);
      Assert
        (Report.Rows = 64
         and then Report.Error_Rows = 4
         and then Report.X_Rows = 0
         and then Report.Failures = 0,
         "mc_summary replay");
      Summary_Properties;
      Counts_Properties;
      Other_Properties;
   end Check_Real;

   procedure Check (Object : in out Fixture) is
      pragma Unreferenced (Object);
      procedure Check_Double is new Check_Real (Long_Float);
      procedure Check_Single is new Check_Real (Float);
   begin
      Check_Double ("tests/fixtures/values.tsv");
      Check_Single ("tests/fixtures/values_f32.tsv");
   end Check;
end Summary_Tests;
