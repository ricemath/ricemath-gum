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
   package Foundation_Tests
     with SPARK_Mode => Off
   is
      --  AUnit owns the test fixture and assertions.
      type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
      procedure Errors (Test : in out Fixture);
      procedure Constants (Test : in out Fixture);
   end Foundation_Tests;

   package body Foundation_Tests is
      use AUnit.Assertions;
      use Ricemath_Gum;

      procedure Errors (Test : in out Fixture) is
         pragma Unreferenced (Test);
         Expected_Version : constant String :=
           (if Ada.Command_Line.Argument_Count = 1
            then Ada.Command_Line.Argument (1)
            else "0.1.1");
      begin
         Assert (Version = Expected_Version, "Cargo version");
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
      end Errors;

      generic
         type Real is digits <>;
         with package Numbers is new Ricemath_Gum.Generic_Real (Real);
      procedure Check_Constants;

      procedure Check_Constants is
         use Numbers;
         Failure_Result : constant Result :=
           (Kind          => Invalid_Input,
            Name_Length   => 1,
            Reason_Length => 1,
            Failure       => (Invalid_Input, 1, 1, "x", "c"));
         procedure Equal (Actual, Expected : Real; Label_Text : String);
         procedure Equal (Actual, Expected : Real; Label_Text : String) is
         begin
            Assert (Actual = Expected, Label_Text);
         end Equal;
      begin
         Equal (Zero, 0.0, "zero");
         Equal (One, 1.0, "one");
         Equal (Two, 2.0, "two");
         Equal (Half, 0.5, "half");
         Equal (Pi, Real (Long_Float'(3.141592653589793)), "Rust pi");
         if Real'Size = 32 then
            Equal (Epsilon, 2.0**(-23), "Rust f32 epsilon");
            Assert (Mantissa_Digits = 24, "Rust f32 mantissa");
            Equal (Max, (2.0 - 2.0**(-23)) * 2.0**127, "Rust f32 max");
            Equal (Min_Positive, 2.0**(-126), "Rust f32 minimum");
         else
            Equal (Epsilon, 2.0**(-52), "Rust f64 epsilon");
            Assert (Mantissa_Digits = 53, "Rust f64 mantissa");
            Equal (Max, (2.0 - 2.0**(-52)) * 2.0**1023, "Rust f64 max");
            Equal (Min_Positive, 2.0**(-1022), "Rust f64 minimum");
         end if;
         Assert (Infinity > Max, "positive infinity");
         Assert (NaN /= NaN, "quiet NaN");
         Assert
           (Display (Failure_Result.Failure) = "invalid input c: x",
            "error result retains payload");
         Assert
           (Result'
                (Kind          => Success,
                 Name_Length   => 0,
                 Reason_Length => 0,
                 Value         => Half)
              .Value
            = Half,
            "success result");
      end Check_Constants;

      procedure Constants (Test : in out Fixture) is
         pragma Unreferenced (Test);
         procedure Single is new Check_Constants (Float, Singles);
         procedure Double is new Check_Constants (Long_Float, Doubles);
      begin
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
           ("Rust error texts and version", Foundation_Tests.Errors'Access));
      Result.Add_Test
        (Caller.Create
           ("Float and Long_Float constants",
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
