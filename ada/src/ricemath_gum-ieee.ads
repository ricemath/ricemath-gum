--  IEEE encodings require a representation conversion outside SPARK.

generic
   type Real is digits <>;
package Ricemath_Gum.IEEE with SPARK_Mode => Off is
   function Special (Not_A_Number : Boolean) return Real;
end Ricemath_Gum.IEEE;
