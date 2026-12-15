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

   procedure Check_Helpers (Object : in out Fixture) is
      pragma Unreferenced (Object);
      package D is new Ricemath_Gum.Float_Helpers (Long_Float);
      package S is new Ricemath_Gum.Float_Helpers (Float);
   begin
      --  Given float helpers, when evaluated, then both precisions agree.
      Assert (D.Sqrt (4.0) = 2.0 and S.Sqrt (4.0) = 2.0, "sqrt");
      Assert (not D.Is_Finite (D.N.Infinity), "double infinity");
      Assert (not S.Is_Finite (S.N.Infinity), "single infinity");
      Assert (not D.Is_Finite (D.Sqrt (-1.0)), "double domain");
      Assert (not S.Is_Finite (S.Sqrt (-1.0)), "single domain");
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
