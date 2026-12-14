with Ada.Unchecked_Conversion;
with Interfaces;
with System;

package body Ricemath_Gum.Generic_Real is
   function Special (Quiet_NaN : Boolean) return Real is
      use type System.Bit_Order;
      type Bytes is array (1 .. Real'Size / 8) of Interfaces.Unsigned_8
      with Component_Size => 8;
      function Convert is new Ada.Unchecked_Conversion (Bytes, Real);
      Bits : Bytes := [others => 0];
      High : constant Positive :=
        (if System.Default_Bit_Order = System.Low_Order_First
         then Bits'Last
         else Bits'First);
      Next : constant Positive :=
        (if System.Default_Bit_Order = System.Low_Order_First
         then High - 1
         else High + 1);
   begin
      pragma Assert (Real'Size = 32 or Real'Size = 64);
      Bits (High) := 16#7F#;
      Bits (Next) :=
        (if Real'Size = 32
         then (if Quiet_NaN then 16#C0# else 16#80#)
         else (if Quiet_NaN then 16#F8# else 16#F0#));
      return Convert (Bits);
   end Special;
   NaN      : constant Real := Special (True);
   Infinity : constant Real := Special (False);
end Ricemath_Gum.Generic_Real;
