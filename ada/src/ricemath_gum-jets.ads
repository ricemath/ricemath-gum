--  Float arithmetic and special values are outside SPARK proof.

generic
   with package N is new Ricemath_Gum.Numerics (<>);
package Ricemath_Gum.Jets with SPARK_Mode => Off is
   use N;
   type Jet_Array is array (Natural range <>) of Jet;
   type Derivatives_Result
     (Kind          : Status_Kind := Success;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      case Kind is
         when Success =>
            Data : Derivatives;

         when others =>
            Failure : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   --  Only the first coefficient is set; chosen units; no errors.
   function Constant_Jet (V : Real) return Jet;
   --  First coefficient: the value, same units as the jet; no errors.
   function Value (A : Jet) return Real
   is (A.Coefficients (0));
   --  By coefficient: shared units; IEEE errors.
   function "+" (A, B : Jet) return Jet;
   function "-" (A, B : Jet) return Jet;
   function "-" (A : Jet) return Jet;
   --  Product of the polynomials cut after order 3: product units.
   function "*" (A, B : Jet) return Jet;
   --  A * (1/B), 1/b derived by Taylor rules: quotient units; IEEE errors.
   function "/" (A, B : Jet) return Jet;
   --  g(a)+g'(a)D+g''(a)D^2/2+g'''(a)D^3/6 for each function below.
   --  sqrt: square root units, NaN if a<0.
   --  exp: dimensionless, infinity on overflow.
   --  ln: dimensionless, NaN if a<0, -infinity at zero.
   --  sin, cos: dimensionless, NaN at infinity.
   --  powi(k): units^k; constant 1 if k=0; IEEE errors.
   function Sqrt (A : Jet) return Jet;
   function Exp (A : Jet) return Jet;
   function Ln (A : Jet) return Jet;
   function Sin (A : Jet) return Jet;
   function Cos (A : Jet) return Jet;
   function Powi (A : Jet; K : Integer) return Jet;
   --  Evaluate the model once with jets: s on input i, t on input j.
   --  Each field has the output unit over the units of its inputs.
   --  Errors in order: Invalid_Input x (empty/nonfinite), i, j, work
   --  (wrong length); No_Value for a nonfinite field.
   function Mixed_Derivatives
     (Model : not null access function (X : Jet_Array) return Jet;
      X     : Real_Array;
      I, J  : Natural;
      Work  : in out Jet_Array) return Derivatives_Result;
end Ricemath_Gum.Jets;
