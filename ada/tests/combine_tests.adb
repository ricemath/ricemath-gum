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
      --  Given scalar fixtures, when replayed, then O/X and errors agree.
      Double ("tests/fixtures/values.tsv");
      Single ("tests/fixtures/values_f32.tsv");
   end Check_Replay;

end Combine_Tests;
