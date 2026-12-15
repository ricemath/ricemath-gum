--  Copyright (c) 2026 Kevin J. Rice

package Ricemath_Gum
  with SPARK_Mode => On
is
   Version : constant String := "0.1.1";
   type Status_Kind is (Success, Invalid_Input, No_Value, No_Convergence);
   subtype Text_Length is Natural range 0 .. 1024;
   type Error
     (Kind          : Status_Kind := Success;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      Reason : String (1 .. Reason_Length);
      case Kind is
         when Invalid_Input =>
            Name : String (1 .. Name_Length);

         when others =>
            null;
      end case;
   end record;

   function Invalid (Name, Reason : String) return Error
   is ((Invalid_Input, Name'Length, Reason'Length, Reason, Name))
   with
     Pre =>
       Name'Length <= Text_Length'Last
       and then Reason'Length <= Text_Length'Last;
   function No_Value_Error (Reason : String) return Error
   is ((No_Value, 0, Reason'Length, Reason))
   with Pre => Reason'Length <= Text_Length'Last;
   function No_Convergence_Error (Reason : String) return Error
   is ((No_Convergence, 0, Reason'Length, Reason))
   with Pre => Reason'Length <= Text_Length'Last;
   function Text (Item : Error) return String
   is (case Item.Kind is
         when Success        => "",
         when Invalid_Input  =>
           "invalid input " & Item.Name & ": " & Item.Reason,
         when No_Value       => "no value: " & Item.Reason,
         when No_Convergence => "no convergence: " & Item.Reason);

   type Batch_Error_Kind is (Length_Mismatch, Lane);
   type Batch_Error
     (Kind                       : Batch_Error_Kind;
      Failure_Kind               : Status_Kind;
      Name_Length, Reason_Length : Text_Length)
   is record
      case Kind is
         when Length_Mismatch =>
            Input, Output : Natural;

         when Lane =>
            Index   : Natural;
            Failure : Error (Failure_Kind, Name_Length, Reason_Length);
      end case;
   end record;
end Ricemath_Gum;
