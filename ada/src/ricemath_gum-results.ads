--  Float arithmetic and special values are outside SPARK proof.

generic
   with package N is new Ricemath_Gum.Numerics (<>);
package Ricemath_Gum.Results with SPARK_Mode => Off is
   use N;
   function Finite (X : Real) return Boolean
   is (abs X <= Real'Last);
   function Success_Of (X : Real) return Real_Result
   is (Success, 0, 0, X);
   function Fail (Name, Reason : String) return Real_Result
   is (Invalid_Input, Name'Length, Reason'Length, Invalid (Name, Reason));
   function No_Value_Failure (Reason : String) return Real_Result
   is (No_Value, 0, Reason'Length, No_Value_Error (Reason));
   --  Same as Rust "value": a result that is not finite is No_Value.
   function Value_Of (X : Real) return Real_Result
   is (if Finite (X)
       then Success_Of (X)
       else
         No_Value_Failure
           ("the result is not a finite value of the type"));
end Ricemath_Gum.Results;
