with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Gum;
with Ricemath_Gum.Numerics;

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
      Assert (Text (Invalid ("c", "x")) = "invalid input c: x", "invalid");
      Assert (Text (No_Value_Error ("r")) = "no value: r", "no value");
      Assert
        (Text (No_Convergence_Error ("r")) = "no convergence: r", "limit");
      Assert
        (Text (Invalid ("", "")) = "invalid input : ", "empty fields");
      Assert (Text (No_Value_Error ("")) = "no value: ", "empty reason");
      Assert
        (Text (No_Convergence_Error ("")) = "no convergence: ",
         "empty limit");
      Assert (Text ((Kind => Success, others => <>)) = "", "success");
   end Check_Errors;

   generic
      type Real is digits <>;
   procedure Check_Real (Bits : Positive);

   procedure Check_Real (Bits : Positive) is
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
      if Bits = 24 then
         Equal (Epsilon, 2.0**(-23), "f32 epsilon");
         Equal (Max, Real ((2.0 - 2.0**(-23)) * 2.0**127), "f32 max");
         Equal (Min_Positive, 2.0**(-126), "f32 min normal");
      else
         Equal (Epsilon, 2.0**(-52), "f64 epsilon");
         Equal (Max, Real ((2.0 - 2.0**(-52)) * 2.0**1023), "f64 max");
         Equal (Min_Positive, 2.0**(-1022), "f64 min normal");
      end if;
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
      Check_Float (24);
      Check_Long (53);
   end Check_Numerics;
end Foundation;
