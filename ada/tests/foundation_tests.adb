with AUnit.Assertions;
with Ada.Command_Line;
with Ricemath_Gum.Generic_Real;
with Ricemath_Gum.Singles;
with Ricemath_Gum.Doubles;

package body Foundation_Tests is
   use AUnit.Assertions;
   use Ricemath_Gum;

   procedure Errors (Test : in out Fixture) is
      pragma Unreferenced (Test);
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
   end Errors;

   generic
      type Real is digits <>;
      with package Numbers is new Ricemath_Gum.Generic_Real (Real);
   procedure Check_Constants;

   procedure Check_Constants is
      use Numbers;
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
      Equal (Epsilon, 2.0**(1 - Real'Machine_Mantissa), "epsilon");
      Assert (Mantissa_Digits = Real'Machine_Mantissa, "mantissa");
      Equal (Max, Real'Last, "maximum");
      Equal (Min_Positive, 2.0**(Real'Machine_Emin - 1), "minimum");
      Assert (Infinity > Max, "positive infinity");
      Assert (NaN /= NaN, "quiet NaN");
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
