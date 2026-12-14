with Ada.Unchecked_Conversion;
with Interfaces;
with System;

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

   generic
      type Real is digits <>;
   package Generic_Real with SPARK_Mode => Off is
      --  IEEE floating arithmetic and special values are outside SPARK.
      Zero            : constant Real := 0.0;
      One             : constant Real := 1.0;
      Two             : constant Real := 2.0;
      Half            : constant Real := 0.5;
      Pi_64           : constant Long_Float := 3.141592653589793;
      Pi              : constant Real := Real (Pi_64);
      Epsilon         : constant Real := 2.0**(1 - Real'Machine_Mantissa);
      Max             : constant Real := Real'Last;
      Min_Positive    : constant Real := 2.0**(Real'Machine_Emin - 1);
      Mantissa_Digits : constant Positive := Real'Machine_Mantissa;
      NaN             : constant Real;
      Infinity        : constant Real;

      type Real_Array is array (Natural range <>) of Real;
      subtype Jet_Coefficients is Real_Array (0 .. 9);
      type Dual is record
         Value, Derivative : Real;
      end record;
      type Jet is record
         Coefficients : Jet_Coefficients;
      end record;
      type Derivatives is record
         Value, D_I, D_J, D_II, D_IJ, D_JJ, D_III, D_IIJ, D_IJJ, D_JJJ : Real;
      end record;
      type Type_A is record
         Mean, Standard_Deviation, Standard_Uncertainty, Degrees_Of_Freedom :
           Real;
      end record;
      type Mc_Summary is record
         Mean, Standard_Uncertainty                                 : Real;
         Symmetric_Low, Symmetric_High, Shortest_Low, Shortest_High : Real;
      end record;
      type Gum_Validation is record
         D_Low, D_High, Numerical_Delta : Real;
         Passed                         : Boolean;
      end record;
      type Budget is record
         Y, Combined_Standard_Uncertainty, Effective_Degrees_Of_Freedom : Real;
         Coverage_Factor, Expanded_Uncertainty                          : Real;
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

      type Result
        (Kind          : Status_Kind := Success;
         Name_Length   : Natural := 0;
         Reason_Length : Natural := 0)
      is record
         case Kind is
            when Success =>
               Value : Real;

            when others =>
               Failure : Error (Kind, Name_Length, Reason_Length);
         end case;
      end record;
   private
      use type System.Bit_Order;
      type Bytes is array (1 .. Real'Size / 8) of Interfaces.Unsigned_8
      with Component_Size => 8;
      function Convert is new Ada.Unchecked_Conversion (Bytes, Real);
      High     : constant Positive :=
        (if System.Default_Bit_Order = System.Low_Order_First
         then Bytes'Last
         else Bytes'First);
      Next     : constant Positive :=
        (if System.Default_Bit_Order = System.Low_Order_First
         then High - 1
         else High + 1);
      Empty    : constant Bytes := [others => 0];
      NaN      : constant Real :=
        Convert
          ((Empty
            with delta
              High => 16#7F#,
              Next => (if Real'Size = 32 then 16#C0# else 16#F8#)));
      Infinity : constant Real :=
        Convert
          ((Empty
            with delta
              High => 16#7F#,
              Next => (if Real'Size = 32 then 16#80# else 16#F0#)));
   end Generic_Real;

   package Singles is new Generic_Real (Float);
   package Doubles is new Generic_Real (Long_Float);
end Ricemath_Gum;
