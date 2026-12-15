with Ricemath_Gum.Jets;

--  Float arithmetic and special values are outside SPARK proof.

generic
   with package N is new Ricemath_Gum.Numerics (<>);
   with package J is new Ricemath_Gum.Jets (N);
package Ricemath_Gum.Second_Order with SPARK_Mode => Off is
   --  u_c^2 = sum_i c_i^2 u_i^2
   --          + sum_ij (f_ij^2/2 + c_i f_ijj) u_i^2 u_j^2, both sums over
   --  every i and j. X and U share the input units; the result has the
   --  output units. n^2 model evaluations, one per pair (i, j).
   --  Errors in order: Invalid_Input "x" (empty, nonfinite), "u" (wrong
   --  length, nonfinite or negative), "work" (wrong length); No_Value for
   --  a nonfinite derivative, a negative total or a nonfinite result.
   function Second_Order_Standard_Uncertainty
     (Model : not null access function (X : J.Jet_Array) return N.Jet;
      X, U  : N.Real_Array;
      Work  : in out J.Jet_Array) return N.Real_Result;
end Ricemath_Gum.Second_Order;
