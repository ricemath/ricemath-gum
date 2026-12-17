with Ada.Long_Float_Text_IO;
with Ricemath_Gum.Combine;
with Ricemath_Gum.Coverage;

package body Gum_Example is
   package N renames Ricemath_Gum.Double;
   package Combine is new Ricemath_Gum.Combine (N);
   package Coverage is new Ricemath_Gum.Coverage (N);

   function Image (Value : Long_Float) return String;
   function Image (Value : Long_Float) return String is
      Text : String (1 .. 15);
   begin
      Ada.Long_Float_Text_IO.Put (Text, Value, Aft => 9, Exp => 2);
      return Text;
   end Image;

   function Output return String is
      C      : constant N.Real_Array := [-0.002173083131720221];
      U      : constant N.Real_Array := [0.008765454478991595];
      Empty  : constant N.Real_Array (1 .. 0) := [others => 0.0];
      Uc     : constant N.Real_Result :=
        Combine.Combined_Standard_Uncertainty (C, U);
      Bad    : constant N.Real_Result :=
        Combine.Combined_Standard_Uncertainty (Empty, Empty);
      Expand : constant N.Real_Result :=
        Coverage.Expanded_Uncertainty (Uc.Value, 0.95, 9.0);
      LF     : constant Character := Character'Val (10);
   begin
      return
        "uc = "
        & Image (Uc.Value)
        & LF
        & "U = "
        & Image (Expand.Value)
        & LF
        & "error = "
        & Ricemath_Gum.Text (Bad.Failure)
        & LF;
   end Output;
end Gum_Example;
