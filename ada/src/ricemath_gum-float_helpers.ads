with Ada.Numerics.Generic_Elementary_Functions;
with Interfaces;

--  Float arithmetic and special values are outside SPARK proof.

generic
   type Real is digits <>;
package Ricemath_Gum.Float_Helpers with SPARK_Mode => Off is
   package N is new Numerics (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function From_F64 (X : Long_Float) return Real
   is (Real (X));
   function To_F64 (X : Real) return Long_Float
   is (Long_Float (X));
   function From_U32 (X : Interfaces.Unsigned_32) return Real
   is (Real (X));
   function Absolute (X : Real) return Real
   is (abs X);
   function Minimum (X, Y : Real) return Real
   is (if X < Y then X else Y);
   function Maximum (X, Y : Real) return Real
   is (if X > Y then X else Y);
   function Is_NaN (X : Real) return Boolean
   is (X /= X);
   function Is_Finite (X : Real) return Boolean
   is (abs X <= Real'Last);
   function Floor (X : Real) return Real
   is (Real'Floor (X));
   function Sqrt (X : Real) return Real;
   function Exp (X : Real) return Real;
   function Exp_M1 (X : Real) return Real;
   function Ln (X : Real) return Real;
   function Ln_1p (X : Real) return Real;
   function Sin (X : Real) return Real;
   function Cos (X : Real) return Real;
   function Powi (X : Real; Power : Integer) return Real;
   function Powf (X, Power : Real) return Real;
   function Erf (X : Real) return Real;
   function Erfc (X : Real) return Real;
   function Ln_Gamma (X : Real) return Real;
end Ricemath_Gum.Float_Helpers;
