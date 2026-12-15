with AUnit.Assertions;
with Fixtures;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Gum.Combine;

package body Combine_Tests is
   use AUnit.Assertions;
   use Ricemath_Gum;
   generic
      type Real is digits <>;
   procedure Replay_All (Path : String);
   procedure Replay_All (Path : String) is
      package R is new Fixtures.Replay (Real);
      package C is new Ricemath_Gum.Combine (R.N);
      use R.N;
      type Form is (Plain, Correlated, Covariance);
      Current : Form := Plain;
      function Evaluate
        (Variant : String; Size : Natural; Args : Real_Array)
         return Real_Result;
      function Evaluate
        (Variant : String; Size : Natural; Args : Real_Array)
         return Real_Result
      is
         pragma Unreferenced (Variant);
         function Part (First, Last : Integer) return Real_Array
         is (if First > Last
             then [1 .. 0 => 0.0]
             else Args (Args'First + First .. Args'First + Last));
         U_End : constant Natural := Natural'Min (2 * Size, Args'Length);
      begin
         case Current is
            when Plain      =>
               return
                 C.Combined_Standard_Uncertainty
                   (Part (0, Size - 1), Part (Size, Args'Length - 1));

            when Correlated =>
               return
                 C.Combined_Standard_Uncertainty_Correlated
                   (Part (0, Size - 1),
                    Part (Size, U_End - 1),
                    Part (U_End, Args'Length - 1));

            when Covariance =>
               return
                 C.Combined_Standard_Uncertainty_Covariance
                   (Part (0, Size - 1), Part (Size, Args'Length - 1));
         end case;
      end Evaluate;
      type Counts is array (Form) of Natural;
      Rows    : constant Counts := [34, 28, 25];
      Errors  : constant Counts := [7, 8, 6];
      X       : constant Counts :=
        (if Real'Digits > 6 then [25, 19, 19] else [27, 20, 19]);
   begin
      for F in Form loop
         Current := F;
         declare
            Suffix : constant String :=
              (case F is
                 when Plain      => "",
                 when Correlated => "_correlated",
                 when Covariance => "_covariance");
            Report : constant R.Report :=
              R.Run
                (Path,
                 "combined_standard_uncertainty" & Suffix,
                 Evaluate'Access);
         begin
            Assert
              (Report.Failures = 0
               and Report.Rows = Rows (F)
               and Report.Error_Rows = Errors (F)
               and Report.X_Rows = X (F),
               "replay " & F'Image);
         end;
      end loop;
   end Replay_All;

   procedure Check_Replay (Object : in out Fixture) is
      pragma Unreferenced (Object);
      procedure Double is new Replay_All (Long_Float);
      procedure Single is new Replay_All (Float);
   begin
      --  Given scalar fixtures, when replayed, then O/X and errors agree.
      Double ("tests/fixtures/values.tsv");
      Single ("tests/fixtures/values_f32.tsv");
   end Check_Replay;

   generic
      type Real is digits <>;
   package Matrix_Replay is
      procedure Run (Path : String);
   end Matrix_Replay;

   package body Matrix_Replay is
      package R is new Fixtures.Replay (Real);
      package C is new Ricemath_Gum.Combine (R.N);
      use R.N;
      Correlation : Boolean := False;
      function Evaluate
        (Variant : String; Size : Natural; Args : Real_Array)
         return Real_Result;
      function Evaluate
        (Variant : String; Size : Natural; Args : Real_Array)
         return Real_Result
      is
         pragma Unreferenced (Variant);
         Index   : constant Natural := Natural (Args (0));
         M       : constant Natural := Natural (Args (1));
         Output  : Real_Array (0 .. M * M - 1) := [others => 0.0];
         Failure : Error;
      begin
         if Correlation then
            C.Output_Correlation
              (Args (2 .. Args'Last), M, Output, Failure);
         else
            C.Output_Covariance
              (Args (2 .. Size + 1),
               M,
               Args (Size + 2 .. Args'Last),
               Output,
               Failure);
         end if;
         case Failure.Kind is
            when Invalid_Input  =>
               return
                 (Invalid_Input,
                  Failure.Name_Length,
                  Failure.Reason_Length,
                  Failure);

            when No_Value       =>
               return (No_Value, 0, Failure.Reason_Length, Failure);

            when No_Convergence =>
               return (No_Convergence, 0, Failure.Reason_Length, Failure);

            when Success        =>
               null;
         end case;
         for I in 0 .. M - 1 loop
            for J in 0 .. M - 1 loop
               Assert
                 (Output (I * M + J) = Output (J * M + I)
                  and then Real'Copy_Sign (1.0, Output (I * M + J))
                           = Real'Copy_Sign (1.0, Output (J * M + I)),
                  "symmetry");
            end loop;
         end loop;
         return (Success, 0, 0, Output (Index));
      end Evaluate;
      procedure Run (Path : String) is
         Errors : Natural := 0;
      begin
         for Corr in Boolean loop
            Correlation := Corr;
            declare
               Name   : constant String :=
                 (if Corr
                  then "output_correlation"
                  else "output_covariance");
               Report : constant R.Report :=
                 R.Run (Path, Name, Evaluate'Access, Matrix => True);
            begin
               Assert
                 (Report.Failures = 0 and Report.X_Rows > 0,
                  "matrix replay " & Name);
               Errors := Errors + Report.Error_Rows;
            end;
         end loop;
         Assert (Errors = 8, "matrix error rows");
      end Run;
   end Matrix_Replay;

   procedure Check_Matrices (Object : in out Fixture) is
      pragma Unreferenced (Object);
      package Double is new Matrix_Replay (Long_Float);
      package Single is new Matrix_Replay (Float);
   begin
      --  Given generated matrices, when replayed, then O/X bounds and
      --  error kinds and input names agree in both precisions.
      Double.Run ("tests/data/multivariate.tsv");
      Single.Run ("tests/data/multivariate_f32.tsv");
   end Check_Matrices;

   generic
      type Real is digits <>;
   package Properties is
      procedure Run;
   end Properties;

   package body Properties is
      package N is new Numerics (Real);
      package C is new Ricemath_Gum.Combine (N);
      package H is new Ada.Numerics.Generic_Elementary_Functions (Real);
      use N;
      function Plain (A, B : Real_Array) return Real_Result
      renames C.Combined_Standard_Uncertainty;
      function Corr (A, B, D : Real_Array) return Real_Result
      renames C.Combined_Standard_Uncertainty_Correlated;
      function Cov (A, B : Real_Array) return Real_Result
      renames C.Combined_Standard_Uncertainty_Covariance;
      Cs     : constant Real_Array := [1.5, -2.0, 0.25, 3.0];
      U      : constant Real_Array := [0.1, 0.02, 4.0, 0.5];
      R      : constant Real_Array :=
        [1.0, 0.3, -0.2, 0.0]
        & [0.3, 1.0, 0.1, 0.4]
        & [-0.2, 0.1, 1.0, -0.5]
        & [0.0, 0.4, -0.5, 1.0];
      V, Eye : Real_Array (0 .. 15) := [others => 0.0];
      Scaled : Real_Array (Cs'Range);
      Base   : constant Real_Result := Plain (Cs, U);
      Big    : constant Real :=
        (if Real'Digits > 6 then 1.0E200 else 1.0E30);
      function Value (X : Real_Result) return Real;
      function Value (X : Real_Result) return Real is
      begin
         Assert (X.Kind = Success, "property must return a value");
         return X.Value;
      end Value;
      procedure Near (X, Y, K : Real);
      procedure Near (X, Y, K : Real) is
      begin
         Assert (abs (X - Y) <= K * Epsilon * abs Y, "property bound");
      end Near;
      procedure Exact_Cases;
      procedure Exact_Cases is
         function Eq (X : Real_Result; Y : Real) return Boolean
         is (X.Kind = Success and then X.Value = Y);
         D : constant Real := 1.0 - 4.0 * Epsilon;
      begin
         Assert (Eq (Plain ([3.0], [2.0]), 6.0), "one input");
         Assert (Eq (Plain ([-3.0], [2.0]), 6.0), "negative coefficient");
         Assert (Eq (Plain ([0.0, 0.0], [1.0, 2.0]), 0.0), "zero");
         Assert
           (Eq (Corr ([3.0, 4.0], [1.0, 1.0], [1.0, 0.0, 0.0, 1.0]), 5.0),
            "identity");
         Assert
           (Eq (Cov ([1.0, 1.0], [9.0, 0.0, 0.0, 16.0]), 5.0),
            "covariance");
         Assert
           (Eq (Corr ([1.0, -1.0], [0.5, 0.5], [1.0, 1.0, 1.0, 1.0]), 0.0),
            "cancellation");
         Assert
           (Eq (Cov ([1.0, 1.0], [D, -1.0, -1.0, D]), 0.0),
            "rounding allowance");
      end Exact_Cases;
      procedure Outputs;
      procedure Outputs is
         V         : constant Real_Array := [4.0, -1.0, -1.0, 9.0];
         Out_2, R2 : Real_Array (0 .. 3) := [others => 0.0];
         One       : Real_Array (0 .. 0) := [0.0];
         Failure   : Error;
      begin
         C.Output_Covariance (Cs, 2, V, Out_2, Failure);
         Assert (Failure.Kind = Success, "output covariance");
         for I in 0 .. 1 loop
            C.Output_Covariance
              (Cs (2 * I .. 2 * I + 1), 1, V, One, Failure);
            Assert (Failure.Kind = Success, "single output");
            Near
              (One (0), Value (Cov (Cs (2 * I .. 2 * I + 1), V))**2, 8.0);
         end loop;
         Assert (Out_2 (1) = Out_2 (2), "symmetric");
         C.Output_Correlation (Out_2, 2, R2, Failure);
         Assert (Failure.Kind = Success, "output correlation");
         Assert (R2 (0) = 1.0 and R2 (3) = 1.0, "unit diagonal");
         Assert (abs R2 (1) <= 1.0, "bounded");
      end Outputs;
      procedure Run is
      begin
         Exact_Cases;
         Outputs;
         --  Given permuted or scaled inputs, when combined, then the
         --  order and scale properties of the Rust tests hold.
         Near
           (Value
              (Plain
                 ([Cs (3), Cs (1), Cs (0), Cs (2)],
                  [U (3), U (1), U (0), U (2)])),
            Value (Base),
            4.0);
         for I in Cs'Range loop
            Scaled (I) := -8.0 * Cs (I);
            Eye (I * 4 + I) := 1.0;
            for J in U'Range loop
               V (I * 4 + J) := (U (I) * U (J)) * R (I * 4 + J);
            end loop;
         end loop;
         Near (Value (Plain (Scaled, U)), 8.0 * Value (Base), 4.0);
         Near (Value (Corr (Cs, U, Eye)), Value (Base), 8.0);
         Near (Value (Cov (Cs, V)), Value (Corr (Cs, U, R)), 64.0);
         Near
           (Value (Corr ([2.0, 3.0], [1.0, 1.0], [1.0, 1.0, 1.0, 1.0])),
            5.0,
            4.0);
         Near (Value (Plain ([Big, Big], [3.0, 4.0])), 5.0 * Big, 8.0);
         Near
           (Value
              (Cov
                 ([1.0, 1.0, 1.0],
                  [4.0, 1.0, 2.0, 1.0, 5.0, 0.5, 2.0, 0.5, 6.0])),
            H.Sqrt (22.0),
            8.0);
      end Run;
   end Properties;

   generic
      type Real is digits <>;
   procedure Boundaries;
   procedure Boundaries is
      package N is new Numerics (Real);
      package C is new Ricemath_Gum.Combine (N);
      use N;
      Output  : Real_Array (3 .. 6) := [others => 0.0];
      One     : Real_Array (7 .. 7) := [0.0];
      Empty   : constant Real_Array (1 .. 0) := [];
      Failure : Error;
      Big     : constant Real :=
        (if Real'Digits > 6 then 1.0E200 else 1.0E20);
      Tiny    : constant Real := 1.0 / Big;
      procedure Invalid_Name (Name, Message : String);
      procedure Invalid_Name (Name, Message : String) is
      begin
         Assert
           (Failure.Kind = Invalid_Input and then Failure.Name = Name,
            Message);
      end Invalid_Name;
   begin
      --  Given boundary inputs, when matrices are computed, then the
      --  Rust validation order and stable scaling are preserved.
      C.Output_Correlation ([1.0], Natural'Last, Output, Failure);
      Invalid_Name ("u_y", "matrix size overflow");
      C.Output_Correlation ([N.NaN], 1, Output, Failure);
      Invalid_Name ("u_y", "finite check before output length");
      C.Output_Covariance (Empty, 0, Empty, Output, Failure);
      Invalid_Name ("m", "m before c");
      C.Output_Covariance ([N.NaN], 2, Empty, Output, Failure);
      Assert
        (Failure.Kind = Invalid_Input
         and then Failure.Name = "c"
         and then Failure.Reason = "must have m complete rows",
         "shape before finite check");
      C.Output_Covariance ([N.Max], 1, [1.0], One, Failure);
      Assert (Failure.Kind = No_Value, "overflow error value");
      C.Output_Covariance
        ([1.0, -1.0], 1, [1.0, 2.0, 2.0, 1.0], One, Failure);
      Assert (Failure.Kind = No_Value, "negative output variance");
      C.Output_Covariance
        ([1.0, -1.0], 1, [1.0, 1.0, 1.0, 1.0], One, Failure);
      Assert
        (Failure.Kind = Success and then abs One (7) <= N.Min_Positive,
         "cancelled output variance");
      C.Output_Covariance
        ([0.0, 0.0], 1, [1.0, 0.0, 0.0, 1.0], One, Failure);
      Assert
        (Failure.Kind = Success and then abs One (7) <= N.Min_Positive,
         "zero coefficient row");
      C.Output_Covariance ([Big], 1, [Tiny], One, Failure);
      Assert
        (Failure.Kind = Success
         and then abs (One (7) - Big) <= 8.0 * N.Epsilon * Big,
         "scaled product avoids intermediate overflow");
      C.Output_Correlation
        ([N.Max, N.Max, N.Max, N.Max], 2, Output, Failure);
      Assert
        (Failure.Kind = Success
         and then abs (Output (4) - 1.0) <= 4.0 * N.Epsilon,
         "divide by larger standard uncertainty first");
   end Boundaries;

   procedure Check_Properties (Object : in out Fixture) is
      pragma Unreferenced (Object);
      package Double is new Properties (Long_Float);
      package Single is new Properties (Float);
      procedure Double_Edges is new Boundaries (Long_Float);
      procedure Single_Edges is new Boundaries (Float);
      package F32 is new Ricemath_Gum.Combine (Ricemath_Gum.Single);
      package F64 is new Ricemath_Gum.Combine (Ricemath_Gum.Double);
      X32 : constant Ricemath_Gum.Single.Real_Result :=
        F32.Combined_Standard_Uncertainty
          ([1.5, -2.0, 0.25, 3.0], [0.1, 0.02, 4.0, 0.5]);
      X64 : constant Ricemath_Gum.Double.Real_Result :=
        F64.Combined_Standard_Uncertainty
          ([1.5, -2.0, 0.25, 3.0], [0.1, 0.02, 4.0, 0.5]);
   begin
      Double.Run;
      Single.Run;
      Double_Edges;
      Single_Edges;
      Assert
        (X32.Kind = Success
         and then X64.Kind = Success
         and then abs (Long_Float (X32.Value) - X64.Value)
                  <= 1.0E-6 * X64.Value,
         "Rust f32 agreement bound");
   end Check_Properties;
end Combine_Tests;
