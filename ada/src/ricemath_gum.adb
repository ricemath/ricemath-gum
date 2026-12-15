with Ada.Unchecked_Conversion;
with System;

package body Ricemath_Gum with SPARK_Mode => On is
   package body IEEE with SPARK_Mode => Off is

      function Special (Not_A_Number : Boolean) return Real is
         --  Build the IEEE exponent and quiet bit without overflow arithmetic.
         type Bits is array (1 .. Real'Size) of Boolean with Pack;
         function Convert is new Ada.Unchecked_Conversion (Bits, Real);
         Data          : Bits := [others => False];
         Fraction_Bits : constant Positive := Real'Machine_Mantissa - 1;
         use type System.Bit_Order;
         function Position (Bit : Positive) return Positive
         is (if System.Default_Bit_Order = System.Low_Order_First
             then Bit
             else Real'Size - Bit + 1);
      begin
         for Bit in Fraction_Bits + 1 .. Real'Size - 1 loop
            Data (Position (Bit)) := True;
         end loop;
         if Not_A_Number then
            Data (Position (Fraction_Bits)) := True;
         end if;
         return Convert (Data);
      end Special;
   end IEEE;
end Ricemath_Gum;
