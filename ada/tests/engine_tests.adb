with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixtures;
with Interfaces;
with Plain_Models;
with Ricemath_Gum.Dual_Numbers;
with Ricemath_Gum.Budget;
with Ricemath_Gum.Monte_Carlo;
with Ricemath_Gum.Results;
with Ricemath_Gum.Welch;

package body Engine_Tests is
   use AUnit.Assertions;
   use all type Ricemath_Gum.Status_Kind;
   use type Interfaces.Unsigned_64;

   function Tail (T : String) return String
   is (T (T'First + 1 .. T'Last));

   State : Interfaces.Unsigned_64 := 0;

   --  SplitMix64, the generator of the Rust tests.
   function Next return Interfaces.Unsigned_64;
   function Next return Interfaces.Unsigned_64 is
      Z : Interfaces.Unsigned_64;
   begin
      State := State + 16#9E37_79B9_7F4A_7C15#;
      Z := State;
      Z :=
        (Z xor Interfaces.Shift_Right (Z, 30)) * 16#BF58_476D_1CE4_E5B9#;
      Z :=
        (Z xor Interfaces.Shift_Right (Z, 27)) * 16#94D0_49BB_1331_11EB#;
      return Z xor Interfaces.Shift_Right (Z, 31);
   end Next;

   generic
      type Real is digits <>;
   procedure Check_Real (Path : String);

   procedure Check_Real (Path : String) is
      package F is new Fixtures.Replay (Real);
      package R is new Ricemath_Gum.Results (F.N);
      package Plain is new Plain_Models (F.N);
      package D is new Ricemath_Gum.Dual_Numbers (F.N);
      package Mc is new Ricemath_Gum.Monte_Carlo (F.N);
      package W is new Ricemath_Gum.Welch (F.N);
      package B is new Ricemath_Gum.Budget (F.N, D);
      use F.N;
      package H is new Ada.Numerics.Generic_Elementary_Functions (Real);
      function Sqrt (X : Real) return Real renames H.Sqrt;
      Model  : Fixtures.Strings.Vector;
      Report : F.Report;

      function Of_Failure
        (Failure : Ricemath_Gum.Error) return Real_Result;
      function Of_Failure (Failure : Ricemath_Gum.Error) return Real_Result
      is
      begin
         case Failure.Kind is
            when Invalid_Input  =>
               return R.Fail (Failure.Name, Failure.Reason);

            when No_Convergence =>
               return
                 (No_Convergence,
                  0,
                  Failure.Reason'Length,
                  Ricemath_Gum.No_Convergence_Error (Failure.Reason));

            when others         =>
               return R.No_Value_Failure (Failure.Reason);
         end case;
      end Of_Failure;

      function Field_Of (S : Mc_Summary; Name : String) return Real
      is (if Name = "mean"
          then S.Mean
          elsif Name = "u"
          then S.Standard_Uncertainty
          elsif Name = "sym_low"
          then S.Symmetric_Low
          elsif Name = "sym_high"
          then S.Symmetric_High
          elsif Name = "short_low"
          then S.Shortest_Low
          else S.Shortest_High);

      function Plain_Model (X : Real_Array) return Real;
      function Plain_Model (X : Real_Array) return Real
      is (Plain.Eval (Model (1), X));

      function Dual_Model (X : D.Dual_Array) return Dual;
      function Dual_Model (X : D.Dual_Array) return Dual is
         use D;
         A : constant Natural := X'First;
         function K (V : Real) return Dual
         is (From_Value (V));
         M : constant String := Model (1);
      begin
         if M = "linear" then
            return X (A) + K (2.0) * X (A + 1) - K (3.0) * X (A + 2);
         elsif M = "product" then
            return X (A) * X (A + 1) / X (A + 2);
         elsif M = "power" then
            return
              Powi (X (A), 2) * Sqrt (X (A + 1)) / Powi (X (A + 2), 3);
         elsif M = "decay" then
            return X (A) * Exp (-(X (A + 1) * X (A + 2)));
         elsif M = "trig" then
            return X (A) * Sin (X (A + 1)) + Cos (X (A) * X (A + 1));
         elsif M = "log_ratio" then
            return X (A + 2) * Ln (X (A) / X (A + 1));
         elsif M = "gauge" then
            return
              (X (A) * (K (1.0) + X (A + 1) * X (A + 2)) + X (A + 3))
              / (K (1.0) + X (A + 4) * X (A + 2));
         elsif M = "product2" then
            return X (A) * X (A + 1);
         elsif M = "square" then
            return X (A) * X (A);
         end if;
         return X (A);
      end Dual_Model;

      --  The distributions named by "normal.rectangular" and the rest.
      function Inputs_Of
        (Names : String; A : Real_Array) return Mc.Distribution_Array;
      function Inputs_Of
        (Names : String; A : Real_Array) return Mc.Distribution_Array
      is
         Parts  : constant Fixtures.Strings.Vector :=
           Fixtures.Split (Names, '.');
         Result : Mc.Distribution_Array (0 .. Natural (Parts.Length) - 1);
         Pos    : Natural := A'First;
      begin
         for I in Result'Range loop
            declare
               Name : constant String := Parts (I + 1);
               Lo   : constant Real := A (Pos);
               Hi   : constant Real := A (Pos + 1);
            begin
               Pos := Pos + 2;
               if Name = "normal" then
                  Result (I) := (Normal, Lo, Hi);
               elsif Name = "rectangular" then
                  Result (I) := (Rectangular, Lo, Hi);
               elsif Name = "triangular" then
                  Result (I) := (Triangular, Lo, Hi, A (Pos));
                  Pos := Pos + 1;
               elsif Name = "arcsine" then
                  Result (I) := (Arcsine, Lo, Hi);
               else
                  Result (I) := (Student_T, Lo, Hi, A (Pos));
                  Pos := Pos + 1;
               end if;
            end;
         end loop;
         return Result;
      end Inputs_Of;

      function Fixed
        (V : String; Size : Natural; A : Real_Array) return Real_Result;
      function Fixed
        (V : String; Size : Natural; A : Real_Array) return Real_Result
      is
         P       : constant Fixtures.Strings.Vector :=
           Fixtures.Split (V, '/');
         Trials  : constant Natural := Natural'Value (Tail (P (4)));
         Values  : Real_Array (0 .. Trials - 1) := [others => 0.0];
         X       : Real_Array (0 .. Size - 1) := [others => 0.0];
         Output  : Mc_Summary;
         Failure : Ricemath_Gum.Error;
      begin
         Model := P;
         State := Interfaces.Unsigned_64'Value (Tail (P (3)));
         Mc.Monte_Carlo_Fixed
           (Plain_Model'Access,
            Inputs_Of (P (2), A),
            Next'Access,
            A (A'Last),
            X,
            Values,
            Output,
            Failure);
         if Failure.Kind /= Success then
            return Of_Failure (Failure);
         end if;
         Ada.Text_IO.Put_Line
           (V & " " & Long_Float (Field_Of (Output, P (5)))'Image);
         return R.Success_Of (Field_Of (Output, P (5)));
      end Fixed;

      function Adaptive
        (V : String; Size : Natural; A : Real_Array) return Real_Result;
      function Adaptive
        (V : String; Size : Natural; A : Real_Array) return Real_Result
      is
         P       : constant Fixtures.Strings.Vector :=
           Fixtures.Split (V, '/');
         Values  : Real_Array (0 .. 399_999) := [others => 0.0];
         X       : Real_Array (0 .. Size - 1) := [others => 0.0];
         Output  : Mc_Result;
         Failure : Ricemath_Gum.Error;
      begin
         Model := P;
         State := Interfaces.Unsigned_64'Value (Tail (P (3)));
         Mc.Monte_Carlo_Adaptive
           (Plain_Model'Access,
            Inputs_Of (P (2), A),
            Next'Access,
            A (A'Last),
            Natural'Value (Tail (P (4))),
            X,
            Values,
            Output,
            Failure);
         if Failure.Kind /= Success then
            return Of_Failure (Failure);
         end if;
         return R.Success_Of (Field_Of (Output.Summary, P (5)));
      end Adaptive;

      function Budget_Row
        (V : String; Size : Natural; A : Real_Array) return Real_Result;
      function Budget_Row
        (V : String; Size : Natural; A : Real_Array) return Real_Result
      is
         P       : constant Fixtures.Strings.Vector :=
           Fixtures.Split (V, '/');
         B0      : constant Natural := A'First;
         Corr    : constant Boolean := P (2) = "corr";
         Work    : D.Dual_Array (1 .. Size) := [others => (0.0, 0.0)];
         C       : Real_Array (1 .. Size) := [others => 0.0];
         Output  : Budget;
         Failure : Ricemath_Gum.Error;
         Nu_Part : constant Real_Array :=
           A (B0 + 2 * Size .. B0 + 3 * Size - 1);
         Matrix  : constant Real_Array :=
           (if Corr
            then A (B0 + 3 * Size .. B0 + 3 * Size + Size * Size - 1)
            else [1 .. 0 => 0.0]);
      begin
         Model := P;
         B.Uncertainty_Budget
           (Dual_Model'Access,
            A (B0 .. B0 + Size - 1),
            A (B0 + Size .. B0 + 2 * Size - 1),
            Nu_Part,
            Matrix,
            Corr,
            A (A'Last),
            Work,
            C,
            Output,
            Failure);
         if Failure.Kind /= Success then
            return Of_Failure (Failure);
         end if;
         return
           R.Success_Of
             (if P (3) = "y"
              then Output.Y
              elsif P (3) = "uc"
              then Output.Combined_Standard_Uncertainty
              elsif P (3) = "nu_eff"
              then Output.Effective_Degrees_Of_Freedom
              elsif P (3) = "k"
              then Output.Coverage_Factor
              else Output.Expanded_Uncertainty);
      end Budget_Row;

      function Effective
        (V : String; Size : Natural; A : Real_Array) return Real_Result;
      function Effective
        (V : String; Size : Natural; A : Real_Array) return Real_Result
      is
         pragma Unreferenced (V);
         B0    : constant Natural := A'First;
         U_End : constant Natural := B0 + Natural'Min (2 * Size, A'Length);
      begin
         return
           W.Effective_Degrees_Of_Freedom
             (A (B0 .. B0 + Size - 1),
              A (B0 + Size .. U_End - 1),
              A (U_End .. A'Last));
      end Effective;

      function Type_B
        (V : String; Size : Natural; A : Real_Array) return Real_Result;
      function Type_B
        (V : String; Size : Natural; A : Real_Array) return Real_Result
      is
         pragma Unreferenced (V, Size);
      begin
         return W.Type_B_Degrees_Of_Freedom (A (A'First));
      end Type_B;

      function Close (Got, Want : Real; Eps : Real) return Boolean
      is (abs (Got - Want) <= Eps * Epsilon * abs Want);

      procedure Properties;
      procedure Properties is
         Got        : Real_Result;
         Out_Values : Real_Array (1 .. 3) := [others => 0.0];
         Share      : Real_Result;
      begin
         --  Given one term, when nu_eff is found, then it equals nu.
         Got := W.Effective_Degrees_Of_Freedom ([2.0], [0.5], [7.0]);
         Assert
           (Got.Kind = Success and then Close (Got.Value, 7.0, 4.0),
            "one term");
         --  Given infinite nu, then nu_eff is infinite.
         Got :=
           W.Effective_Degrees_Of_Freedom
             ([1.0, -2.0, 3.0],
              [0.5, 1.0, 2.0],
              [Infinity, Infinity, Infinity]);
         Assert
           (Got.Kind = Success and then Got.Value = Infinity, "infinite");
         --  Given large c, then the scaled form avoids overflow.
         Got :=
           W.Effective_Degrees_Of_Freedom
             ([1.0E15, 1.0E15], [1.0, 1.0], [3.0, 3.0]);
         Assert
           (Got.Kind = Success and then Close (Got.Value, 6.0, 16.0),
            "scaled");
         --  Given checks, then each fails in order.
         Got :=
           W.Effective_Degrees_Of_Freedom
             ([NaN], [1 .. 0 => 0.0], [1 .. 0 => 0.0]);
         Assert
           (Got.Kind = Invalid_Input and then Got.Failure.Name = "c", "c");
         Got := W.Effective_Degrees_Of_Freedom ([1.0], [-1.0], [0.0]);
         Assert
           (Got.Kind = Invalid_Input and then Got.Failure.Name = "u", "u");
         Got := W.Effective_Degrees_Of_Freedom ([0.0], [0.0], [NaN]);
         Assert
           (Got.Kind = Invalid_Input and then Got.Failure.Name = "nu",
            "nu");
         --  Given relative uncertainty, then nu = 1 / (2 r^2).
         Got := W.Type_B_Degrees_Of_Freedom (0.5);
         Assert
           (Got.Kind = Success and then Got.Value = 2.0, "type b 0.5");
         Got := W.Type_B_Degrees_Of_Freedom (0.0);
         Assert
           (Got.Kind = Success and then Got.Value = Infinity, "type b 0");
         Got := W.Type_B_Degrees_Of_Freedom (-0.5);
         Assert
           (Got.Kind = Invalid_Input
            and then Got.Failure.Name = "relative_uncertainty",
            "type b negative");
         --  Given half-width a, then the Type B distributions agree.
         Got := W.Type_B_Rectangular (3.0);
         Assert
           (Got.Kind = Success
            and then Close (Got.Value, 3.0 / Sqrt (3.0), 4.0),
            "rect");
         Got := W.Type_B_Triangular (6.0);
         Assert
           (Got.Kind = Success
            and then Close (Got.Value, 6.0 / Sqrt (6.0), 4.0),
            "tri");
         Got := W.Type_B_Arcsine (2.0);
         Assert
           (Got.Kind = Success
            and then Close (Got.Value, 2.0 / Sqrt (2.0), 4.0),
            "arc");
         Got := W.Type_B_Rectangular (-1.0);
         Assert
           (Got.Kind = Invalid_Input
            and then Got.Failure.Name = "half_width",
            "a");
         Got := W.Type_B_Trapezoidal (1.0, 1.5);
         Assert
           (Got.Kind = Invalid_Input and then Got.Failure.Name = "beta",
            "beta");
         Got := W.Type_B_Trapezoidal (1.0, 0.0);
         Assert
           (Got.Kind = Success
            and then Close (Got.Value, 1.0 / Sqrt (6.0), 4.0),
            "beta 0");
         Got := W.Type_B_Curvilinear_Trapezoidal (1.0, 2.0);
         Assert
           (Got.Kind = Invalid_Input and then Got.Failure.Name = "d", "d");
         Got := W.Type_B_Curvilinear_Trapezoidal (1.0, 0.0);
         Assert
           (Got.Kind = Success
            and then Close (Got.Value, 1.0 / Sqrt (3.0), 4.0),
            "d 0");
         --  Given c and u, then contributions and shares agree.
         Share :=
           B.Uncertainty_Contributions
             ([3.0, -4.0, 0.0], [1.0, 1.0, 1.0], Out_Values);
         Assert
           (Share.Kind = Success
            and then Out_Values (1) = 3.0
            and then Out_Values (2) = 4.0
            and then Close (Share.Value, 5.0, 4.0),
            "contributions");
         Share :=
           B.Contribution_Shares
             ([3.0, -4.0, 0.0], [1.0, 1.0, 1.0], Out_Values);
         Assert
           (Share.Kind = Success
            and then Close (Out_Values (1), 9.0 / 25.0, 4.0)
            and then Close (Out_Values (2), 16.0 / 25.0, 4.0),
            "shares");
         Share :=
           B.Contribution_Shares
             ([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], Out_Values);
         Assert (Share.Kind = No_Value, "zero shares");
         Share :=
           B.Contribution_Shares ([1.0, 1.0], [1.0, 1.0], Out_Values);
         Assert
           (Share.Kind = Invalid_Input and then Share.Failure.Name = "out",
            "out length");
         Share :=
           B.Relative_Uncertainty_Power_Model
             ([1.0, 2.0], [2.0, 4.0], [0.2, 0.4]);
         Assert
           (Share.Kind = Success
            and then Close (Share.Value, Sqrt (0.01 + 0.04), 4.0),
            "power model");
         Share := B.Relative_Uncertainty_Power_Model ([1.0], [0.0], [0.2]);
         Assert
           (Share.Kind = Invalid_Input and then Share.Failure.Name = "x",
            "x zero");
      end Properties;

      procedure Monte_Carlo_Properties;
      procedure Monte_Carlo_Properties is
         Inputs  : constant Mc.Distribution_Array :=
           [0 => (Rectangular, 0.0, 1.0)];
         X       : Real_Array (0 .. 0) := [0.0];
         First   : Mc_Summary;
         Second  : Mc_Summary;
         Failure : Ricemath_Gum.Error;
         Values  : Real_Array (0 .. 999) := [others => 0.0];
         Empty   : constant Mc.Distribution_Array (1 .. 0) := [];
      begin
         Model := Fixtures.Split ("first", '/');
         --  Given one seed twice, when run, then the summaries agree.
         State := 31;
         Mc.Monte_Carlo_Fixed
           (Plain_Model'Access,
            Inputs,
            Next'Access,
            0.95,
            X,
            Values,
            First,
            Failure);
         Assert (Failure.Kind = Success, "fixed runs");
         State := 31;
         Mc.Monte_Carlo_Fixed
           (Plain_Model'Access,
            Inputs,
            Next'Access,
            0.95,
            X,
            Values,
            Second,
            Failure);
         Assert (Failure.Kind = Success and then First = Second, "seed");
         --  Given no inputs, p outside (0, 1), then the errors follow.
         Mc.Monte_Carlo_Fixed
           (Plain_Model'Access,
            Empty,
            Next'Access,
            0.95,
            X,
            Values,
            Second,
            Failure);
         Assert
           (Failure.Kind = Invalid_Input and then Failure.Name = "inputs",
            "inputs");
         Mc.Monte_Carlo_Fixed
           (Plain_Model'Access,
            Inputs,
            Next'Access,
            1.0,
            X,
            Values,
            Second,
            Failure);
         Assert
           (Failure.Kind = Invalid_Input and then Failure.Name = "p", "p");
      end Monte_Carlo_Properties;
   begin
      Report := F.Run (Path, "monte_carlo_fixed", Fixed'Access);
      Ada.Text_IO.Put_Line
        (Report.Rows'Image
         & Report.Error_Rows'Image
         & Report.Failures'Image);
      Assert
        (Report.Rows = 34
         and then Report.Error_Rows = 2
         and then Report.Failures = 0,
         "monte_carlo_fixed replay");
      Report := F.Run (Path, "monte_carlo_adaptive", Adaptive'Access);
      Assert
        (Report.Rows = 15
         and then Report.Error_Rows = 3
         and then Report.Failures = 0,
         "monte_carlo_adaptive replay");
      Report := F.Run (Path, "uncertainty_budget", Budget_Row'Access);
      Assert
        (Report.Rows = 34
         and then Report.Error_Rows = 4
         and then Report.Failures = 0,
         "uncertainty_budget replay");
      Report :=
        F.Run (Path, "effective_degrees_of_freedom", Effective'Access);
      Assert
        (Report.Rows = 27
         and then Report.Error_Rows = 7
         and then Report.Failures = 0,
         "effective replay");
      Report := F.Run (Path, "type_b_degrees_of_freedom", Type_B'Access);
      Assert
        (Report.Rows = 14
         and then Report.Error_Rows = 4
         and then Report.Failures = 0,
         "type b replay");
      Properties;
      Monte_Carlo_Properties;
   end Check_Real;

   procedure Check (Object : in out Fixture) is
      pragma Unreferenced (Object);
      procedure Check_Double is new Check_Real (Long_Float);
      procedure Check_Single is new Check_Real (Float);
   begin
      Check_Double ("tests/fixtures/values.tsv");
      Check_Single ("tests/fixtures/values_f32.tsv");
   end Check;
end Engine_Tests;
