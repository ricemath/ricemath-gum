with Ada.Exceptions;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with Fixtures;
with Ricemath_Gum.Float_Helpers;

package body Fixture_Tests is
   use AUnit.Assertions;
   use Ricemath_Gum;
   use type Fixtures.Row_Count;

   procedure Check_Reader (Object : in out Fixture) is
      pragma Unreferenced (Object);
      procedure Check (Name : String);
      procedure Check (Name : String) is
         Ada_Table : constant Fixtures.Table :=
           Fixtures.Read ("tests/fixtures/" & Name);
         Go_Table  : constant Fixtures.Table :=
           Fixtures.Read ("go/testdata/fixtures/" & Name);
      begin
         --  Given each fixture, when read, then Go row counts agree.
         Assert (Ada_Table.Rows.Length = Go_Table.Rows.Length, Name);
         Assert (Ada_Table.Rows.Length > 0, "empty fixture");
      end Check;
      Tab : constant Character := ASCII.HT;
   begin
      Check ("values.tsv");
      Check ("values_f32.tsv");
      declare
         T : constant Fixtures.Table :=
           Fixtures.Parse
             ("# comment"
              & ASCII.LF
              & "a"
              & Tab
              & "b"
              & ASCII.CR
              & ASCII.LF
              & Tab
              & "-"
              & ASCII.CR
              & ASCII.LF);
      begin
         Assert (Fixtures.Field (T, 1, "a") = "", "empty field");
         Assert (Fixtures.Field (T, 1, "b") = "-", "missing field");
      end;
      begin
         declare
            T : constant Fixtures.Table :=
              Fixtures.Parse ("a" & Tab & "b" & ASCII.LF & "bad");
         begin
            Assert (T.Rows.Is_Empty, "bad row accepted");
         end;
         Assert (False, "bad row did not raise");
      exception
         when E : Fixtures.Format_Error =>
            --  Given a bad row, when read, then the error names its line.
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 2")
               > 0,
               "missing line number");
      end;
   end Check_Reader;

   generic
      type Real is digits <>;
   procedure Helpers;
   procedure Helpers is
      package H is new Ricemath_Gum.Float_Helpers (Real);
      use H;
      type Values is array (Positive range <>) of Real;
      Got  : constant Values :=
        [Floor (1.5),
         Absolute (-2.0),
         Sqrt (4.0),
         Exp (0.0),
         Exp_M1 (0.0),
         Ln (1.0),
         Ln_1p (0.0),
         Sin (0.0),
         Cos (0.0),
         Powi (2.0, 3),
         Powf (2.0, 3.0),
         Erf (0.0),
         Erfc (0.0),
         Ln_Gamma (1.0)];
      Want : constant Values :=
        [1.0,
         2.0,
         2.0,
         1.0,
         0.0,
         0.0,
         0.0,
         0.0,
         1.0,
         8.0,
         8.0,
         0.0,
         1.0,
         0.0];
   begin
      --  Given Go helper inputs, when evaluated, then values agree.
      for I in Got'Range loop
         Assert (abs (Got (I) - Want (I)) <= 0.0, "Go helper" & I'Image);
      end loop;
      Assert (Is_NaN (Minimum (1.0, N.NaN)), "min NaN");
      Assert (Is_NaN (Maximum (1.0, N.NaN)), "max NaN");
      Assert (Minimum (N.NaN, 1.0) > 0.0, "min selects second");
      Assert (not Is_Finite (N.Infinity), "infinity");
      Assert (Is_NaN (Sqrt (-1.0)), "sqrt domain");
      Assert
        (abs (Exp_M1 (N.Epsilon) / N.Epsilon - 1.0) <= N.Epsilon,
         "small expm1");
      Assert
        (abs (Ln_1p (N.Epsilon) / N.Epsilon - 1.0) <= N.Epsilon,
         "small log1p");
   end Helpers;

   generic
      type Real is digits <>;
   procedure Check_Normal (Path : String);
   procedure Check_Normal (Path : String) is
      package H is new Ricemath_Gum.Float_Helpers (Real);
      package R is new Fixtures.Replay (Real);
      function Cdf
        (Variant : String; N : Natural; Args : R.N.Real_Array)
         return R.N.Real_Result;
      function Cdf
        (Variant : String; N : Natural; Args : R.N.Real_Array)
         return R.N.Real_Result
      is
         pragma Unreferenced (Variant, N);
      begin
         if H.Is_NaN (Args (0)) then
            return (Invalid_Input, 1, 0, (Invalid_Input, 1, 0, "", "z"));
         end if;
         return (Success, 0, 0, 0.5 * H.Erfc (-Args (0) / H.Sqrt (2.0)));
      end Cdf;
      Report : constant R.Report := R.Run (Path, "normal_cdf", Cdf'Access);
   begin
      --  Given normal fixtures, when erfc is used, then O/X bounds hold.
      Assert
        (Report.Failures = 0, "normal replay" & Report.Failures'Image);
      Assert (Report.X_Rows > 0, "route X not checked");
   end Check_Normal;

   generic
      type Real is digits <>;
   procedure Special_Values;
   procedure Special_Values is
      package H is new Ricemath_Gum.Float_Helpers (Real);
      use H;
      Negzero : constant Real := Real'Copy_Sign (0.0, -1.0);
      Sum     : Real := 0.0;
   begin
      --  Given helper edge cases, when evaluated, then limits agree.
      Assert
        (Real'Copy_Sign (1.0, Minimum (0.0, Negzero)) < 0.0,
         "equal minimum selects second");
      Assert
        (Real'Copy_Sign (1.0, Maximum (0.0, Negzero)) < 0.0,
         "equal maximum selects second");
      Assert (Is_NaN (Powf (-2.0, 0.5)), "power domain");
      Assert (not Is_Finite (Powi (Negzero, -3)), "zero pole");
      Assert
        (Real'Copy_Sign (1.0, Exp_M1 (Negzero)) < 0.0,
         "expm1 signed zero");
      Assert (abs (Powi (-2.0, -3) + 0.125) <= 0.0, "negative power");
      Assert (abs (To_F64 (From_U32 (7)) - 7.0) <= 0.0, "conversion");
      Assert (Is_NaN (Real (Fixtures.Number ("nan"))), "parse nan");
      Assert
        (not Is_Finite (Real (Fixtures.Number ("-inf"))),
         "parse infinity");
      for I in 2 .. 20 loop
         Sum := Sum + Ln (Real (I));
         Assert
           (abs (Ln_Gamma (Real (I + 1)) - Sum) <= 64.0 * N.Epsilon * Sum,
            "gamma factorial");
      end loop;
      Assert
        (abs (Ln_Gamma (0.5) - Ln (N.Pi) / 2.0) <= 64.0 * N.Epsilon,
         "gamma half");
      Assert
        (abs (Ln_Gamma (-0.5) - Ln (2.0 * Sqrt (N.Pi)))
         <= 64.0 * N.Epsilon,
         "gamma reflection");
      Assert (abs (Erf (-1.0) + Erf (1.0)) <= 0.0, "erf odd");
      Assert
        (abs (Erf (1.0) + Erfc (1.0) - 1.0) <= N.Epsilon,
         "erf complement");
   end Special_Values;

   procedure Check_Helpers (Object : in out Fixture) is
      pragma Unreferenced (Object);
      procedure Single is new Helpers (Float);
      procedure Double is new Helpers (Long_Float);
      procedure Edges_Single is new Special_Values (Float);
      procedure Edges_Double is new Special_Values (Long_Float);
      procedure Normal_Single is new Check_Normal (Float);
      procedure Normal_Double is new Check_Normal (Long_Float);
   begin
      Single;
      Double;
      Edges_Single;
      Edges_Double;
      Normal_Single ("tests/fixtures/values_f32.tsv");
      Normal_Double ("tests/fixtures/values.tsv");
   end Check_Helpers;

   procedure Check_Replay (Object : in out Fixture) is
      pragma Unreferenced (Object);
      package R is new Fixtures.Replay (Long_Float);
      function Oracle
        (Variant : String; N : Natural; Args : R.N.Real_Array)
         return R.N.Real_Result;
      function Oracle
        (Variant : String; N : Natural; Args : R.N.Real_Array)
         return R.N.Real_Result
      is
         pragma Unreferenced (Variant, N);
      begin
         return (Success, 0, 0, Args (0));
      end Oracle;
      Report : R.Report;
   begin
      --  Given a missing function, when replayed, then replay rejects it.
      begin
         Report :=
           R.Run ("tests/fixtures/values.tsv", "absent", Oracle'Access);
         Assert (False, "missing function accepted");
      exception
         when Fixtures.Format_Error =>
            null;
      end;
      --  Given wrong values, when replayed, then failures are counted.
      Report :=
        R.Run ("tests/fixtures/values.tsv", "normal_cdf", Oracle'Access);
      Assert (Report.Failures > 0, "wrong results accepted");
      Assert (Report.Rows > 0 and Report.Error_Rows > 0, "replay counts");
   end Check_Replay;
end Fixture_Tests;
