package Ricemath_Gum
  with SPARK_Mode => On
is
   Version : constant String := "0.1.1";

   type Status_Kind is (Success, Invalid_Input, No_Value, No_Convergence);
   subtype Error_Kind is Status_Kind range Invalid_Input .. No_Convergence;

   --  String lengths are caller-owned discriminants. No heap is needed.
   type Error
     (Kind          : Error_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      Reason : String (1 .. Reason_Length);
      case Kind is
         when Invalid_Input =>
            Name : String (1 .. Name_Length);

         when No_Value | No_Convergence =>
            null;
      end case;
   end record;

   function Display (Item : Error) return String
   with
     Pre =>
       Item.Reason_Length <= Natural'Last - 16
       and then Item.Name_Length <= Natural'Last - 16 - Item.Reason_Length;

   type Batch_Error_Kind is (Length_Mismatch, Lane);
   type Batch_Error
     (Kind          : Batch_Error_Kind;
      Cause_Kind    : Error_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      case Kind is
         when Length_Mismatch =>
            Input, Output : Natural;

         when Lane =>
            Index : Natural;
            Cause : Error (Cause_Kind, Name_Length, Reason_Length);
      end case;
   end record;
end Ricemath_Gum;
