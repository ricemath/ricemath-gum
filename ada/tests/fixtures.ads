with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;
with Ricemath_Gum;

--  Test parsing and float comparisons are outside SPARK proof.

package Fixtures
  with SPARK_Mode => Off
is
   Format_Error : exception;
   package Strings is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   use type Strings.Vector;
   package Row_Vectors is new
     Ada.Containers.Vectors (Positive, Strings.Vector);
   subtype Row_Count is Ada.Containers.Count_Type;
   type Table is record
      Columns : Strings.Vector;
      Rows    : Row_Vectors.Vector;
   end record;
   function Split (Text : String; Sep : Character) return Strings.Vector;
   function Read_Matrix (Path : String) return Table;
   function Read_Region (Path : String) return Table;
   function Parse (Text : String) return Table;
   function Read (Path : String) return Table;
   function Field
     (Data : Table; Row : Positive; Column : String) return String;
   function Number (Text : String) return Long_Float;
   generic
      type Real is digits <>;
   package Replay is
      package N is new Ricemath_Gum.Numerics (Real);
      type Report is record
         Rows, Error_Rows, X_Rows, Failures : Natural := 0;
      end record;
      function Run
        (Path, Name : String;
         Evaluate   :
           not null access function
             (Variant : String; Size : Natural; Args : N.Real_Array)
              return N.Real_Result;
         Matrix     : Boolean := False;
         Region     : Boolean := False) return Report;
   end Replay;
end Fixtures;
