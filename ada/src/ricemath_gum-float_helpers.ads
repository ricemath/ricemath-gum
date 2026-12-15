with Ada.Numerics.Generic_Elementary_Functions;

--  Float arithmetic and special values are outside SPARK proof.

generic
   type Real is digits <>;
package Ricemath_Gum.Float_Helpers with SPARK_Mode => Off is
   package N is new Numerics (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Is_Finite (X : Real) return Boolean
   is (abs X <= Real'Last);
   function Sqrt (X : Real) return Real
   is (if X < 0.0 then N.NaN else Math.Sqrt (X));
end Ricemath_Gum.Float_Helpers;
