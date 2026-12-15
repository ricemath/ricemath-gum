with Ricemath_Gum;
--  Float arithmetic in the independent test models is outside SPARK proof.

generic
   with package N is new Ricemath_Gum.Numerics (<>);
package Plain_Models with SPARK_Mode => Off is
   function Eval (Name : String; X : N.Real_Array) return N.Real;
end Plain_Models;
