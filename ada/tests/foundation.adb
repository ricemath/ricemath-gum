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
      --  Given Cargo.toml, when Version is read, then its package version agrees.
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
      --  Given every error kind, when formatted, then Rust Display text agrees.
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
      Assert (Text ((Kind => Success)) = "", "success");
   end Check_Errors;

   generic
      type Real is digits <>;
   procedure Check_Real;

   procedure Check_Real is
      package N is new Ricemath_Gum.Numerics (Real);
      use N;
      Pi_64  : constant Long_Float := 3.141592653589793;
      Result : constant Real_Result := (Kind => Success, Value => One);
   begin
      --  Given either real type, when constants are read, then Rust values agree.
      Assert
        (Zero = 0.0 and One = 1.0 and Two = 2.0 and Half = 0.5, "exact");
      Assert (Pi = Real (Pi_64), "pi rounds from f64");
      Assert (Epsilon = Real'Model_Epsilon, "epsilon");
      Assert (Max = Real'Last, "max");
      Assert (Min_Positive = 2.0**(Real'Machine_Emin - 1), "min normal");
      Assert (Mantissa_Digits = Real'Machine_Mantissa, "mantissa");
      Assert (not (NaN <= Zero) and not (NaN >= Zero), "NaN");
      Assert (Infinity > Max, "infinity");
      Assert (Result.Value = One, "successful result");
   end Check_Real;

   procedure Check_Numerics (Object : in out Fixture) is
      pragma Unreferenced (Object);
      procedure Check_Float is new Check_Real (Float);
      procedure Check_Long is new Check_Real (Long_Float);
   begin
      Check_Float;
      Check_Long;
   end Check_Numerics;
end Foundation;
