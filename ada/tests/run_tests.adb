with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with AUnit.Assertions;
with AUnit.Test_Fixtures;
with Ricemath_Gum;

procedure Run_Tests with SPARK_Mode => Off is
   --  AUnit allocates its test suite.
   package Foundation_Tests is
      --  AUnit owns the test fixture and assertions.
      type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
      procedure Constants (Test : in out Fixture);
   end Foundation_Tests;

   package body Foundation_Tests is
      use AUnit.Assertions;
      use Ricemath_Gum;

      generic
         type Real is digits <>;
         with package Numbers is new Ricemath_Gum.Generic_Real (Real);
      procedure Check_Constants;

      procedure Check_Constants is
         use Numbers;
         Expected : constant Real_Array :=
           [0.0,
            1.0,
            2.0,
            0.5,
            Real (Long_Float'(3.141592653589793)),
            2.0**(1 - Real'Machine_Mantissa),
            Real'Last,
            2.0**(Real'Machine_Emin - 1)];
      begin
         Assert
           (Real_Array'[Zero, One, Two, Half, Pi, Epsilon, Max, Min_Positive]
            = Expected,
            "Rust finite constants");
         Assert
           (Mantissa_Digits = (if Real'Size = 32 then 24 else 53),
            "Rust mantissa bits");
         Assert (Infinity > Max and then NaN /= NaN, "Rust special values");
      end Check_Constants;

      procedure Constants (Test : in out Fixture) is
         pragma Unreferenced (Test);
         procedure Single is new Check_Constants (Float, Singles);
         procedure Double is new Check_Constants (Long_Float, Doubles);
      begin
         Assert (Version = Ada.Command_Line.Argument (1), "Cargo version");
         Assert
           (Display ((Invalid_Input, 1, 1, "x", "c")) = "invalid input c: x",
            "invalid input text");
         Assert (Display ((No_Value, 0, 1, "r")) = "no value: r", "no value");
         Assert
           (Display ((No_Convergence, 0, 1, "r")) = "no convergence: r",
            "no convergence");
         Assert
           (Display ((Invalid_Input, 0, 0, "", "")) = "invalid input : ",
            "empty text");
         Single;
         Double;
      end Constants;
   end Foundation_Tests;

   use type AUnit.Status;
   package Caller is new AUnit.Test_Caller (Foundation_Tests.Fixture);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create
           ("Version, errors and both float types",
            Foundation_Tests.Constants'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
