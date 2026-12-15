with Ada.Unchecked_Conversion;
with System;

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

   --  IEEE representations are outside SPARK proof.
   generic
      type Real is digits <>;
   package IEEE with SPARK_Mode => Off is
      type Bits is array (1 .. Real'Size) of Boolean with Pack;
      function Convert is new Ada.Unchecked_Conversion (Bits, Real);
      use type System.Bit_Order;
      function Position (Bit : Positive) return Positive
      is (if System.Default_Bit_Order = System.Low_Order_First
          then Bit
          else Real'Size - Bit + 1);
      function Special (Not_A_Number : Boolean) return Real
      is (Convert
            ([for Bit in 1 .. Real'Size =>
                (Position (Bit) >= Real'Machine_Mantissa
                 and then Position (Bit) < Real'Size)
                or else (Not_A_Number
                         and then Position (Bit)
                                  = Real'Machine_Mantissa - 1)]));
   end IEEE;

   --  Copyright (c) 2026 Kevin J. Rice
   --  Float arithmetic and special values are outside SPARK proof.

   generic
      type Real is digits <>;
   package Numerics with SPARK_Mode => Off is
      Zero            : constant Real := 0.0;
      One             : constant Real := 1.0;
      Two             : constant Real := 2.0;
      Half            : constant Real := 0.5;
      Pi_64           : constant Long_Float := 3.141592653589793;
      Pi              : constant Real := Real (Pi_64);
      Epsilon         : constant Real := Real'Model_Epsilon;
      Max             : constant Real := Real'Last;
      Min_Positive    : constant Real := 2.0**(Real'Machine_Emin - 1);
      Mantissa_Digits : constant Positive := Real'Machine_Mantissa;
      package IEEE_Values is new IEEE (Real);
      NaN             : constant Real := IEEE_Values.Special (True);
      Infinity        : constant Real := IEEE_Values.Special (False);

      type Real_Array is array (Natural range <>) of Real;
      type Real_Result
        (Kind          : Status_Kind := Success;
         Name_Length   : Text_Length := 0;
         Reason_Length : Text_Length := 0)
      is record
         case Kind is
            when Success =>
               Value : Real;

            when others =>
               Failure : Error (Kind, Name_Length, Reason_Length);
         end case;
      end record;
      type Dual is record
         Value, Derivative : Real;
      end record;
      subtype Jet_Coefficients is Real_Array (0 .. 9);
      type Jet is record
         Coefficients : Jet_Coefficients;
      end record;
      type Derivatives is record
         Value, D_I, D_J, D_II, D_IJ, D_JJ : Real;
         D_III, D_IIJ, D_IJJ, D_JJJ        : Real;
      end record;
      type Budget is record
         Y, Combined_Standard_Uncertainty, Effective_Degrees_Of_Freedom :
           Real;
         Coverage_Factor, Expanded_Uncertainty                          :
           Real;
      end record;
      type Type_A is record
         Mean,
         Standard_Deviation,
         Standard_Uncertainty,
         Degrees_Of_Freedom : Real;
      end record;
      type Mc_Summary is record
         Mean, Standard_Uncertainty                                 : Real;
         Symmetric_Low, Symmetric_High, Shortest_Low, Shortest_High : Real;
      end record;
      type Gum_Validation is record
         D_Low, D_High, Numerical_Delta : Real;
         Passed                         : Boolean;
      end record;
      type Mc_Result is record
         Summary             : Mc_Summary;
         Trials, Batches     : Natural;
         Numerical_Tolerance : Real;
      end record;
      type Distribution_Kind is
        (Normal, Rectangular, Triangular, Arcsine, Student_T);
      type Distribution (Kind : Distribution_Kind := Normal) is record
         case Kind is
            when Normal | Student_T =>
               Mean : Real;
               case Kind is
                  when Normal =>
                     Standard_Deviation : Real;

                  when Student_T =>
                     Scale, Degrees_Of_Freedom : Real;

                  when others =>
                     null;
               end case;

            when Rectangular | Triangular | Arcsine =>
               Lower, Upper : Real;
               case Kind is
                  when Triangular =>
                     Mode : Real;

                  when others =>
                     null;
               end case;

         end case;
      end record;
   end Numerics;

   package Single is new Numerics (Float);
   package Double is new Numerics (Long_Float);
end Ricemath_Gum;
