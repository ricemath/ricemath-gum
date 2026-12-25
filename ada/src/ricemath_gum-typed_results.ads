--  Float arithmetic and special values are outside SPARK proof.

--  A result with one value of any type, or the same failures as
--  Real_Result. Used for the records of several values.

generic
   with package N is new Ricemath_Gum.Numerics (<>);
   type Value_Type is private;
package Ricemath_Gum.Typed_Results with SPARK_Mode => Off is
   type Result
     (Kind          : Status_Kind := Success;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      case Kind is
         when Success =>
            Value : Value_Type;

         when others =>
            Failure : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   function Ok (Value : Value_Type) return Result
   is (Success, 0, 0, Value);

   --  The failure of F, which must not be a success.
   function Failed (F : N.Real_Result) return Result
   is (if F.Kind = Invalid_Input
       then (Invalid_Input, F.Name_Length, F.Reason_Length, F.Failure)
       elsif F.Kind = No_Value
       then (No_Value, F.Name_Length, F.Reason_Length, F.Failure)
       else (No_Convergence, F.Name_Length, F.Reason_Length, F.Failure));
end Ricemath_Gum.Typed_Results;
