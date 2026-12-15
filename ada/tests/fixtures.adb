with Ada.Text_IO;
with Ada.Strings.Unbounded;
with Ada.Characters.Handling;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixtures is
   function Split (Text : String; Sep : Character) return Strings.Vector is
      Result : Strings.Vector;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Sep then
            Result.Append (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Text (Start .. Text'Last));
      return Result;
   end Split;
   function Parse (Text : String) return Table is
      Result      : Table;
      Lines       : constant Strings.Vector := Split (Text, ASCII.LF);
      Line_Number : Natural := 0;
      use type Row_Count;
   begin
      for Raw of Lines loop
         Line_Number := Line_Number + 1;
         exit when Line_Number = Natural (Lines.Length) and Raw = "";
         declare
            Last   : constant Integer :=
              Raw'Last
              - (if Raw'Length > 0 and then Raw (Raw'Last) = ASCII.CR
                 then 1
                 else 0);
            Line   : constant String := Raw (Raw'First .. Last);
            Fields : constant Strings.Vector := Split (Line, ASCII.HT);
         begin
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            elsif Result.Columns.Is_Empty then
               if Line = "" then
                  raise Format_Error with "missing header";
               end if;
               Result.Columns := Fields;
            elsif Fields.Length /= Result.Columns.Length then
               raise Format_Error with "wrong field count";
            else
               Result.Rows.Append (Fields);
            end if;
         end;
      end loop;
      if Result.Columns.Is_Empty then
         raise Format_Error with "missing header";
      end if;
      return Result;
   exception
      when Format_Error =>
         raise Format_Error with "bad fixture at line" & Line_Number'Image;
   end Parse;
   function Load (Path : String) return String;
   function Load (Path : String) return String is
      use Ada.Text_IO;
      use Ada.Strings.Unbounded;
      File : File_Type;
      Text : Unbounded_String;
   begin
      Open (File, In_File, Path);
      while not End_Of_File (File) loop
         Append (Text, Get_Line (File) & ASCII.LF);
      end loop;
      Close (File);
      return To_String (Text);
   exception
      when others =>
         if Is_Open (File) then
            Close (File);
         end if;
         raise;
   end Load;
   function Read (Path : String) return Table
   is (Parse (Load (Path)));
   function Read_Matrix (Path : String) return Table is
      use Ada.Strings.Unbounded;
      Raw    : constant String := Load (Path);
      Text   : Unbounded_String;
      I      : Positive := Raw'First;
      Result : Table;
   begin
      Result.Columns :=
        Split ("function,n,args,error,o,scale,k,x,variant,unit", ',');
      while I <= Raw'Last loop
         if I < Raw'Last and then Raw (I .. I + 1) = "\t" then
            Append (Text, ASCII.HT);
            I := I + 2;
         else
            Append (Text, Raw (I));
            I := I + 1;
         end if;
      end loop;
      for Line of Split (To_String (Text), ASCII.LF) loop
         if Line /= "" and then Line (Line'First) /= '#' then
            declare
               Fields : Strings.Vector := Split (Line, ASCII.HT);
            begin
               if Fields (4) /= "-" and Fields (4) /= "NoValue" then
                  Fields.Replace_Element (4, "InvalidInput:" & Fields (4));
               end if;
               Fields.Append ("-");
               Fields.Append ("eps");
               Result.Rows.Append (Fields);
            end;
         end if;
      end loop;
      return Result;
   end Read_Matrix;
   function Field
     (Data : Table; Row : Positive; Column : String) return String is
   begin
      for I in Data.Columns.First_Index .. Data.Columns.Last_Index loop
         if Data.Columns (I) = Column then
            return Data.Rows (Row) (I);
         end if;
      end loop;
      raise Format_Error with "missing column " & Column;
   end Field;
   function Number (Text : String) return Long_Float is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
      package N renames Ricemath_Gum.Double;
   begin
      if Lower = "nan" then
         return N.NaN;
      elsif Lower = "inf" or Lower = "+inf" then
         return N.Infinity;
      elsif Lower = "-inf" then
         return -N.Infinity;
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         raise Format_Error with "bad number " & Text;
   end Number;
   package body Replay is
      function Bits is new
        Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
      use type Interfaces.Unsigned_64;
      function Arguments (Text : String) return N.Real_Array;
      function Arguments (Text : String) return N.Real_Array is
         Parts  : constant Strings.Vector := Split (Text, ',');
         Result : N.Real_Array (0 .. Natural (Parts.Length) - 1);
      begin
         if Text = "-" then
            return [1 .. 0 => 0.0];
         end if;
         for I in Result'Range loop
            Result (I) := Real (Number (Parts (I + 1)));
         end loop;
         return Result;
      end Arguments;
      function Matches (Want : String; Got : N.Real_Result) return Boolean;
      function Matches (Want : String; Got : N.Real_Result) return Boolean
      is
         use Ricemath_Gum;
         Prefix : constant String := "InvalidInput:";
      begin
         case Got.Kind is
            when Success        =>
               return Want = "-";

            when No_Value       =>
               return Want = "NoValue";

            when No_Convergence =>
               return Want = "NoConvergence";

            when Invalid_Input  =>
               return Want = Prefix & Got.Failure.Name;
         end case;
      end Matches;
      procedure Check
        (Data   : Table;
         I      : Positive;
         Got    : N.Real_Result;
         Result : in out Report);
      procedure Check
        (Data   : Table;
         I      : Positive;
         Got    : N.Real_Result;
         Result : in out Report)
      is
         function F (Column : String) return String
         is (Field (Data, I, Column));
         Y, O, Unit, Bound, X : Long_Float;
         use type Ricemath_Gum.Status_Kind;
      begin
         if F ("error") /= "-" then
            Result.Error_Rows := Result.Error_Rows + 1;
         end if;
         if not Matches (F ("error"), Got) then
            Ada.Text_IO.Put_Line
              ("error mismatch "
               & F ("args")
               & " want "
               & F ("error")
               & " got "
               & Got.Kind'Image);
            Result.Failures := Result.Failures + 1;
            return;
         elsif Got.Kind /= Ricemath_Gum.Success then
            return;
         end if;
         Y := Long_Float (Got.Value);
         O := Number (F ("o"));
         if abs O > Long_Float'Last then
            if Bits (Y) /= Bits (O) then
               Result.Failures := Result.Failures + 1;
            end if;
            return;
         end if;
         Unit := Number (F ("scale"));
         if F ("unit") = "eps" then
            Unit := Long_Float (N.Epsilon) * Unit;
         elsif F ("unit") /= "abs" then
            raise Format_Error with "bad unit";
         end if;
         Bound := Number (F ("k")) * Unit;
         if F ("unit") = "eps" and then Unit > 0.0 then
            Result.Worst :=
              Long_Float'Max (Result.Worst, abs (Y - O) / Unit);
         end if;
         if not (Bound <= 0.0 and then Bits (Y) = Bits (O))
           and then not (abs (Y - O) <= Bound)
         then
            Ada.Text_IO.Put_Line
              ("O mismatch "
               & F ("args")
               & Y'Image
               & O'Image
               & Bound'Image);
            Result.Failures := Result.Failures + 1;
         end if;
         if F ("x") /= "-" then
            Result.X_Rows := Result.X_Rows + 1;
            X := Number (F ("x"));
            if not (abs (Y - X) <= Bound + abs (X - O)) then
               Result.Failures := Result.Failures + 1;
            end if;
         end if;
      end Check;
      function Run
        (Path, Name : String;
         Evaluate   :
           not null access function
             (Variant : String; Size : Natural; Args : N.Real_Array)
              return N.Real_Result;
         Matrix     : Boolean := False) return Report
      is
         Data   : constant Table :=
           (if Matrix then Read_Matrix (Path) else Read (Path));
         Result : Report;
      begin
         for I in Data.Rows.First_Index .. Data.Rows.Last_Index loop
            if Field (Data, I, "function") = Name then
               declare
                  Size : constant String := Field (Data, I, "n");
                  Got  : constant N.Real_Result :=
                    Evaluate
                      (Field (Data, I, "variant"),
                       (if Size = "-" then 0 else Natural'Value (Size)),
                       Arguments (Field (Data, I, "args")));
               begin
                  Result.Rows := Result.Rows + 1;
                  Check (Data, I, Got, Result);
               end;
            end if;
         end loop;
         if Result.Rows = 0 then
            raise Format_Error with "no rows of " & Name;
         end if;
         return Result;
      end Run;
   end Replay;
end Fixtures;
