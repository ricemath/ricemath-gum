with Ricemath_Gum.IEEE;

--  Copyright (c) 2026 Kevin J. Rice
--  Floating-point arithmetic and IEEE special values are outside SPARK proof.

generic
   type Real is digits <>;
package Ricemath_Gum.Numerics with SPARK_Mode => Off is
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
   package IEEE_Values is new Ricemath_Gum.IEEE (Real);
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
end Ricemath_Gum.Numerics;
