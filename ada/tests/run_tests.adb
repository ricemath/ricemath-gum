with Combine_More_Tests;
with Combine_Tests;
with Fixture_Tests;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Fixtures;
with Ricemath_Gum;
with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;

package body Run_Tests is

   package Foundation is
      type Fixture is new AUnit.Test_Fixtures.Test_Fixture
      with null record;
      procedure Check_Version (Object : in out Fixture);
      procedure Check_Errors (Object : in out Fixture);
      procedure Check_Numerics (Object : in out Fixture);
   end Foundation;

   package body Foundation is
      use AUnit.Assertions;
      use Ricemath_Gum;

      procedure Check_Version (Object : in out Fixture) is
         pragma Unreferenced (Object);
         File  : Ada.Text_IO.File_Type;
         Found : Boolean := False;
      begin
         --  Given Cargo.toml, when Version is read, then it agrees.
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line = "version = """ & Version & """" then
                  Found := True;
                  exit;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Found, "Version differs from Cargo.toml");
      end Check_Version;

      procedure Check_Errors (Object : in out Fixture) is
         pragma Unreferenced (Object);
      begin
         --  Given each error, when formatted, then Rust text agrees.
         Assert
           (Text (Invalid ("c", "x")) = "invalid input c: x", "invalid");
         Assert (Text (No_Value_Error ("r")) = "no value: r", "no value");
         Assert
           (Text (No_Convergence_Error ("r")) = "no convergence: r",
            "limit");
         Assert
           (Text (Invalid ("", "")) = "invalid input : ", "empty fields");
         Assert
           (Text (No_Value_Error ("")) = "no value: ", "empty reason");
         Assert
           (Text (No_Convergence_Error ("")) = "no convergence: ",
            "empty limit");
         Assert (Text ((Kind => Success, others => <>)) = "", "success");
      end Check_Errors;

      generic
         type Real is digits <>;
      procedure Check_Real
        (Bits : Positive; Min_Exponent, Max_Exponent : Integer);

      procedure Check_Real
        (Bits : Positive; Min_Exponent, Max_Exponent : Integer)
      is
         package N is new Ricemath_Gum.Numerics (Real);
         use N;
         procedure Equal (Actual, Expected : Real; Message : String);
         procedure Equal (Actual, Expected : Real; Message : String) is
         begin
            Assert (Actual = Expected, Message);
         end Equal;
         Pi_64  : constant Long_Float := 3.141592653589793;
         Result : constant Real_Result :=
           (Kind          => Success,
            Name_Length   => 0,
            Reason_Length => 0,
            Value         => One);
      begin
         --  Given either real type, when constants are read, then they agree.
         Equal (Zero, 0.0, "zero");
         Equal (One, 1.0, "one");
         Equal (Two, 2.0, "two");
         Equal (Half, 0.5, "half");
         Equal (Pi, Real (Pi_64), "pi rounds from f64");
         Equal (Epsilon, 2.0**(1 - Bits), "epsilon");
         Equal (Max, (2.0 - 2.0**(1 - Bits)) * 2.0**Max_Exponent, "max");
         Equal (Min_Positive, 2.0**Min_Exponent, "min normal");
         Assert (Mantissa_Digits = Bits, "mantissa");
         Assert (not (NaN <= Zero) and not (NaN >= Zero), "NaN");
         Assert (Infinity > Max, "infinity");
         Equal (Result.Value, One, "successful result");
      end Check_Real;

      procedure Check_Numerics (Object : in out Fixture) is
         pragma Unreferenced (Object);
         procedure Check_Float is new Check_Real (Float);
         procedure Check_Long is new Check_Real (Long_Float);
      begin
         Check_Float (24, -126, 127);
         Check_Long (53, -1022, 1023);
      end Check_Numerics;
   end Foundation;
   package Caller is new AUnit.Test_Caller (Foundation.Fixture);
   package Fixture_Caller is new AUnit.Test_Caller (Fixture_Tests.Fixture);
   package Combine_Caller is new AUnit.Test_Caller (Combine_Tests.Fixture);
   package More_Caller is new
     AUnit.Test_Caller (Combine_More_Tests.Fixture);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("version", Foundation.Check_Version'Access));
      Result.Add_Test
        (Caller.Create ("errors", Foundation.Check_Errors'Access));
      Result.Add_Test
        (Caller.Create ("both reals", Foundation.Check_Numerics'Access));
      Result.Add_Test
        (Fixture_Caller.Create
           ("fixture reader", Fixture_Tests.Check_Reader'Access));
      Result.Add_Test
        (Fixture_Caller.Create
           ("float helpers", Fixture_Tests.Check_Helpers'Access));
      Result.Add_Test
        (Fixture_Caller.Create
           ("replay guards", Fixture_Tests.Check_Replay'Access));
      Result.Add_Test
        (Combine_Caller.Create
           ("combine replay", Combine_Tests.Check_Replay'Access));
      Result.Add_Test
        (Combine_Caller.Create
           ("combine small cases",
            Combine_Tests.Check_Small_Cases'Access));
      Result.Add_Test
        (Combine_Caller.Create
           ("combine errors", Combine_Tests.Check_Errors'Access));
      Result.Add_Test
        (Combine_Caller.Create
           ("combine outputs", Combine_Tests.Check_Outputs'Access));
      Result.Add_Test
        (More_Caller.Create
           ("matrix replay", Combine_More_Tests.Check_Matrices'Access));
      Result.Add_Test
        (More_Caller.Create
           ("combine properties",
            Combine_More_Tests.Check_Properties'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
