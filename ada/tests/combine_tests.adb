with AUnit.Assertions;
with Fixtures;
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
      --  Given all scalar fixture rows, when replayed, then O/X and errors agree.
      Double ("tests/fixtures/values.tsv");
      Single ("tests/fixtures/values_f32.tsv");
   end Check_Replay;

   generic
      type Real is digits <>;
   procedure Small_Cases;

   procedure Small_Cases is
      package N is new Ricemath_Gum.Numerics (Real);
      package C is new Ricemath_Gum.Combine (N);
      use N;
      function Plain (A, B : Real_Array) return Real_Result
      renames C.Combined_Standard_Uncertainty;
      function Corr (A, B, D : Real_Array) return Real_Result
      renames C.Combined_Standard_Uncertainty_Correlated;
      function Covariance (A, B : Real_Array) return Real_Result
      renames C.Combined_Standard_Uncertainty_Covariance;
      function Eq (X : Real_Result; Y : Real) return Boolean
      is (X.Kind = Success and then X.Value = Y);
      Eye : constant Real_Array := [1.0, 0.0, 0.0, 1.0];
      Cov : constant Real_Array := [9.0, 0.0, 0.0, 16.0];
   begin
      --  Given exact inputs, when combined, then results are exact.
      Assert (Eq (Plain ([3.0], [2.0]), 6.0), "one input");
      Assert (Eq (Plain ([-3.0], [2.0]), 6.0), "negative coefficient");
      Assert (Eq (Plain ([0.0, 0.0], [1.0, 2.0]), 0.0), "zero");
      Assert (Eq (Corr ([3.0, 4.0], [1.0, 1.0], Eye), 5.0), "correlated");
      Assert (Eq (Covariance ([1.0, 1.0], Cov), 5.0), "covariance");
      Assert
        (Eq (Corr ([1.0, -1.0], [0.5, 0.5], [1.0, 1.0, 1.0, 1.0]), 0.0),
         "full correlation");
   end Small_Cases;

   procedure Check_Small_Cases (Object : in out Fixture) is
      pragma Unreferenced (Object);
      procedure Double is new Small_Cases (Long_Float);
      procedure Single is new Small_Cases (Float);
   begin
      Double;
      Single;
   end Check_Small_Cases;

   procedure Check_Errors (Object : in out Fixture) is
      pragma Unreferenced (Object);
      package N is new Ricemath_Gum.Numerics (Long_Float);
      package C is new Ricemath_Gum.Combine (N);
      use N;
      function Plain (A, B : Real_Array) return Real_Result
      renames C.Combined_Standard_Uncertainty;
      function Corr (A, B, D : Real_Array) return Real_Result
      renames C.Combined_Standard_Uncertainty_Correlated;
      function Covariance (A, B : Real_Array) return Real_Result
      renames C.Combined_Standard_Uncertainty_Covariance;
      Empty : constant Real_Array (1 .. 0) := [];
      function Names (X : Real_Result; Name : String) return Boolean
      is (X.Kind = Invalid_Input and then X.Failure.Name = Name);
      Asym  : constant Real_Array := [1.0, 0.5, 0.25, 1.0];
      Bad   : constant Real_Array := [1.0, 2.0, 2.0, 1.0];
   begin
      --  Given bad inputs, when combined, then the error is as in Rust.
      Assert (Names (Plain (Empty, Empty), "c"), "empty c");
      Assert (Names (Plain ([1.0], [-1.0]), "u"), "negative u");
      Assert (Names (Plain ([1.0], [N.NaN]), "u"), "NaN u");
      Assert
        (Names (Corr ([1.0, 1.0], [1.0, 1.0], Asym), "r"),
         "not symmetric");
      Assert (Covariance ([1.0, -1.0], Bad).Kind = No_Value, "not PSD");
      Assert (Plain ([1.0E300], [1.0E300]).Kind = No_Value, "overflow");
      --  Given a scaled matrix with a rounding-size negative sum, when
      --  summed, then the result is 0.
      declare
      begin
         Assert
           (Covariance
              ([1.0, 1.0],
               [1.0 - 4.0 * N.Epsilon, -1.0, -1.0, 1.0 - 4.0 * N.Epsilon])
              .Value
            = 0.0,
            "rounding allowance");
      end;
   end Check_Errors;

   procedure Check_Outputs (Object : in out Fixture) is
      pragma Unreferenced (Object);
      package N is new Ricemath_Gum.Numerics (Long_Float);
      package C is new Ricemath_Gum.Combine (N);
      use N;
      function Covariance (A, B : Real_Array) return Real_Result
      renames C.Combined_Standard_Uncertainty_Covariance;
      Cc        : constant Real_Array := [1.5, -2.0, 0.25, 3.0];
      V         : constant Real_Array := [4.0, -1.0, -1.0, 9.0];
      Out_2, R2 : Real_Array (0 .. 3) := [others => 0.0];
      One       : Real_Array (0 .. 0) := [0.0];
      Empty     : constant Real_Array (1 .. 0) := [];
      Failure   : Error;
   begin
      --  Given c and v, when the output covariance is made, then a
      --  single row agrees with the squared combined uncertainty.
      C.Output_Covariance (Cc, 2, V, Out_2, Failure);
      Assert (Failure.Kind = Success, "output covariance");
      for I in 0 .. 1 loop
         C.Output_Covariance (Cc (2 * I .. 2 * I + 1), 1, V, One, Failure);
         declare
            Uc : constant Real_Result :=
              Covariance (Cc (2 * I .. 2 * I + 1), V);
         begin
            Assert
              (abs (One (0) - Uc.Value * Uc.Value)
               <= 8.0 * N.Epsilon * One (0),
               "single row");
         end;
      end loop;
      Assert (Out_2 (1) = Out_2 (2), "symmetric");
      C.Output_Correlation (Out_2, 2, R2, Failure);
      Assert (Failure.Kind = Success, "output correlation");
      Assert (R2 (0) = 1.0 and R2 (3) = 1.0, "unit diagonal");
      Assert (abs R2 (1) <= 1.0, "bounded");
      --  Given bad arguments, when called, then errors follow the order.
      C.Output_Correlation (Empty, 0, R2, Failure);
      Assert
        (Failure.Kind = Invalid_Input and then Failure.Name = "m",
         "m zero");
      C.Output_Correlation ([1.0, 0.0, 1.0, 1.0], 2, R2, Failure);
      Assert
        (Failure.Kind = Invalid_Input and then Failure.Name = "u_y",
         "u_y asymmetric");
      C.Output_Correlation ([1.0], 1, R2, Failure);
      Assert
        (Failure.Kind = Invalid_Input and then Failure.Name = "out",
         "out length");
      C.Output_Covariance ([N.Max], 1, [1.0], One, Failure);
      Assert (Failure.Kind = No_Value, "output overflow");
      C.Output_Correlation ([-1.0], 1, One, Failure);
      Assert (Failure.Kind = No_Value, "negative variance");
   end Check_Outputs;
end Combine_Tests;
