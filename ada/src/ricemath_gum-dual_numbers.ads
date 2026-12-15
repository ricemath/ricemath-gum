--  Float arithmetic and special values are outside SPARK proof.

generic
   with package N is new Ricemath_Gum.Numerics (<>);
package Ricemath_Gum.Dual_Numbers with SPARK_Mode => Off is
   use N;
   type Dual_Array is array (Natural range <>) of Dual;
   --  (v,0), value v: chosen units; no errors.
   function From_Value (V : Real) return Dual
   is ((V, 0.0));
   --  Read the value or derivative; same units as its field; no errors.
   function Value (A : Dual) return Real
   is (A.Value);
   function Slope (A : Dual) return Real
   is (A.Derivative);
   --  (a+b,a'+b') and (a-b,a'-b'): shared units; IEEE errors.
   function "+" (A, B : Dual) return Dual
   is ((A.Value + B.Value, A.Derivative + B.Derivative));
   function "-" (A, B : Dual) return Dual
   is ((A.Value - B.Value, A.Derivative - B.Derivative));
   --  (-a,-a'): same units; IEEE errors.
   function "-" (A : Dual) return Dual
   is ((-A.Value, -A.Derivative));
   --  (ab,a'b+ab'): product units; IEEE errors.
   function "*" (A, B : Dual) return Dual
   is ((A.Value * B.Value,
        A.Derivative * B.Value + A.Value * B.Derivative));
   --  (a/b,(a'-(a/b)b')/b): quotient units; IEEE errors.
   function "/" (A, B : Dual) return Dual;
   --  (sqrt(a),a'/(2 sqrt(a))): square root units; NaN if a < 0.
   function Sqrt (A : Dual) return Dual;
   --  (exp(a),exp(a)a'): dimensionless; infinity on overflow.
   function Exp (A : Dual) return Dual;
   --  (ln(a),a'/a): dimensionless; NaN if a < 0, -infinity at 0.
   function Ln (A : Dual) return Dual;
   --  (sin(a),cos(a)a'), (cos(a),-sin(a)a'): no units; NaN at infinity.
   function Sin (A : Dual) return Dual;
   function Cos (A : Dual) return Dual;
   --  (a^k,k a^(k-1)a'): units^k; derivative 0 if k=0; IEEE errors.
   function Powi (A : Dual; K : Integer) return Dual;
   --  Seed each input once; c_i=dy/dx_i, output/input units; return y.
   --  Errors in order: Invalid_Input x (empty/nonfinite), work, c
   --  (wrong lengths); No_Value for a nonfinite value or coefficient.
   function Sensitivity_Coefficients
     (Model : not null access function (X : Dual_Array) return Dual;
      X     : Real_Array;
      Work  : in out Dual_Array;
      C     : in out Real_Array) return Real_Result;
end Ricemath_Gum.Dual_Numbers;
