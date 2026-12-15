with Ada.Text_IO;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixtures;
with Ricemath_Gum.Combine;
with Ricemath_Gum.Float_Helpers;

--  Fixture replay and float arithmetic are outside SPARK proof.

package body Combine_More_Tests
  with SPARK_Mode => Off
is
   use AUnit.Assertions;
   use Ricemath_Gum;

   function Split
     (Text : String; Sep : Character) return Fixtures.Strings.Vector;
   function Split
     (Text : String; Sep : Character) return Fixtures.Strings.Vector
   is
      Result : Fixtures.Strings.Vector;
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

   generic
      type Real is digits <>;
   package Matrix_Replay is
      procedure Run (Path : String);
   end Matrix_Replay;

   package body Matrix_Replay is
      package N is new Numerics (Real);
      package C is new Ricemath_Gum.Combine (N);
      use N;
      procedure Row (Line : String; Errors : in out Natural);
      procedure Row (Line : String; Errors : in out Natural) is
         Fields      : constant Fixtures.Strings.Vector :=
           Split (Line, ASCII.HT);
         Parts       : constant Fixtures.Strings.Vector :=
           Split (Fields (3), ',');
         Entry_Index : constant Natural := Natural'Value (Parts (1));
         M           : constant Natural := Natural'Value (Parts (2));
         Dim         : constant Natural := Natural'Value (Fields (2));
         Args        : Real_Array (0 .. Natural (Parts.Length) - 3);
         Output      : Real_Array (0 .. M * M - 1) := [others => 0.0];
         Failure     : Error;
         function Number (I : Positive) return Long_Float
         is (Fixtures.Number (Fields (I)));
         O, Scale, Y : Long_Float;
      begin
         for I in Args'Range loop
            Args (I) := Real (Fixtures.Number (Parts (I + 3)));
         end loop;
         if Fields (1) = "output_covariance" then
            C.Output_Covariance
              (Args (0 .. Dim - 1),
               M,
               Args (Dim .. Args'Last),
               Output,
               Failure);
         else
            Assert (Fields (1) = "output_correlation", "function");
            C.Output_Correlation (Args, M, Output, Failure);
         end if;
         if Fields (4) /= "-" then
            Errors := Errors + 1;
            Assert
              ((Failure.Kind = Invalid_Input
                and then Failure.Name = Fields (4))
               or else (Failure.Kind = No_Value
                        and then Fields (4) = "NoValue"),
               Line);
            return;
         end if;
         Assert (Failure.Kind = Success, Line);
         O := Number (5);
         Scale := Number (6);
         Y := Long_Float (Output (Entry_Index));
         Assert
           (abs (Y - O) <= Number (7) * Long_Float (Epsilon) * Scale,
            "O: " & Line);
         Assert (abs (Y - Number (8)) <= 1.0E-6 * Scale, "X: " & Line);
         for I in 0 .. M - 1 loop
            for J in 0 .. M - 1 loop
               Assert
                 (Output (I * M + J) = Output (J * M + I)
                  and then Real'Copy_Sign (1.0, Output (I * M + J))
                           = Real'Copy_Sign (1.0, Output (J * M + I)),
                  "symmetric output");
            end loop;
         end loop;
      end Row;

      procedure Run (Path : String) is
         use Ada.Text_IO;
         use Ada.Strings.Unbounded;
         File         : File_Type;
         Errors, Rows : Natural := 0;
      begin
         Open (File, In_File, Path);
         while not End_Of_File (File) loop
            declare
               Line    : constant String := Get_Line (File);
               Decoded : Unbounded_String;
               I       : Positive := Line'First;
            begin
               if Line'Length > 0 and then Line (Line'First) /= '#' then
                  --  These generated files encode tabs as two characters.
                  while I <= Line'Last loop
                     if I < Line'Last and then Line (I .. I + 1) = "\t"
                     then
                        Append (Decoded, ASCII.HT);
                        I := I + 2;
                     else
                        Append (Decoded, Line (I));
                        I := I + 1;
                     end if;
                  end loop;
                  Row (To_String (Decoded), Errors);
                  Rows := Rows + 1;
               end if;
            end;
         end loop;
         Close (File);
         Assert (Rows > Errors and Errors = 8, "matrix fixture counts");
      exception
         when others =>
            if Is_Open (File) then
               Close (File);
            end if;
            raise;
      end Run;
   end Matrix_Replay;

   procedure Check_Matrices (Object : in out Fixture) is
      pragma Unreferenced (Object);
      package Double is new Matrix_Replay (Long_Float);
      package Single is new Matrix_Replay (Float);
   begin
      --  Given generated matrices, when replayed, then O/X bounds and
      --  error kinds and input names agree in both precisions.
      Double.Run ("tests/data/multivariate.tsv");
      Single.Run ("tests/data/multivariate_f32.tsv");
   end Check_Matrices;

   generic
      type Real is digits <>;
   package Properties is
      procedure Run;
   end Properties;

   package body Properties is
      package N is new Numerics (Real);
      package C is new Ricemath_Gum.Combine (N);
      package H is new Ricemath_Gum.Float_Helpers (Real);
      use N;
      Cs     : constant Real_Array := [1.5, -2.0, 0.25, 3.0];
      U      : constant Real_Array := [0.1, 0.02, 4.0, 0.5];
      R      : constant Real_Array :=
        [1.0,
         0.3,
         -0.2,
         0.0,
         0.3,
         1.0,
         0.1,
         0.4,
         -0.2,
         0.1,
         1.0,
         -0.5,
         0.0,
         0.4,
         -0.5,
         1.0];
      V, Eye : Real_Array (0 .. 15) := [others => 0.0];
      Scaled : Real_Array (Cs'Range);
      Base   : constant Real_Result :=
        C.Combined_Standard_Uncertainty (Cs, U);
      Big    : constant Real :=
        (if Real'Digits > 6 then 1.0E200 else 1.0E30);
      function Value (X : Real_Result) return Real;
      function Value (X : Real_Result) return Real is
      begin
         Assert (X.Kind = Success, "property must return a value");
         return X.Value;
      end Value;
      procedure Near (X, Y, K : Real);
      procedure Near (X, Y, K : Real) is
      begin
         Assert (abs (X - Y) <= K * Epsilon * abs Y, "property bound");
      end Near;
      procedure Run is
      begin
         --  Given permuted or scaled inputs, when combined, then the
         --  order and scale properties of the Rust tests hold.
         Near
           (Value
              (C.Combined_Standard_Uncertainty
                 ([Cs (3), Cs (1), Cs (0), Cs (2)],
                  [U (3), U (1), U (0), U (2)])),
            Value (Base),
            4.0);
         for I in Cs'Range loop
            Scaled (I) := -8.0 * Cs (I);
            Eye (I * 4 + I) := 1.0;
            for J in U'Range loop
               V (I * 4 + J) := (U (I) * U (J)) * R (I * 4 + J);
            end loop;
         end loop;
         Near
           (Value (C.Combined_Standard_Uncertainty (Scaled, U)),
            8.0 * Value (Base),
            4.0);
         Near
           (Value
              (C.Combined_Standard_Uncertainty_Correlated (Cs, U, Eye)),
            Value (Base),
            8.0);
         Near
           (Value (C.Combined_Standard_Uncertainty_Covariance (Cs, V)),
            Value (C.Combined_Standard_Uncertainty_Correlated (Cs, U, R)),
            64.0);
         Near
           (Value
              (C.Combined_Standard_Uncertainty_Correlated
                 ([2.0, 3.0], [1.0, 1.0], [1.0, 1.0, 1.0, 1.0])),
            5.0,
            4.0);
         Near
           (Value
              (C.Combined_Standard_Uncertainty ([Big, Big], [3.0, 4.0])),
            5.0 * Big,
            8.0);
         Near
           (Value
              (C.Combined_Standard_Uncertainty_Covariance
                 ([1.0, 1.0, 1.0],
                  [4.0, 1.0, 2.0, 1.0, 5.0, 0.5, 2.0, 0.5, 6.0])),
            H.Sqrt (22.0),
            8.0);
      end Run;
   end Properties;

   generic
      type Real is digits <>;
   procedure Boundaries;

   procedure Boundaries is
      package N is new Numerics (Real);
      package C is new Ricemath_Gum.Combine (N);
      use N;
      Output  : Real_Array (3 .. 6) := [others => 0.0];
      One     : Real_Array (7 .. 7) := [0.0];
      Empty   : constant Real_Array (1 .. 0) := [];
      Failure : Error;
      Big     : constant Real :=
        (if Real'Digits > 6 then 1.0E200 else 1.0E20);
      Tiny    : constant Real := 1.0 / Big;
   begin
      --  Given boundary inputs, when matrices are computed, then the
      --  Rust validation order and stable scaling are preserved.
      C.Output_Correlation ([1.0], Natural'Last, Output, Failure);
      Assert
        (Failure.Kind = Invalid_Input and then Failure.Name = "u_y",
         "matrix size overflow");
      C.Output_Correlation ([N.NaN], 1, Output, Failure);
      Assert
        (Failure.Kind = Invalid_Input and then Failure.Name = "u_y",
         "finite check before output length");
      C.Output_Covariance (Empty, 0, Empty, Output, Failure);
      Assert
        (Failure.Kind = Invalid_Input and then Failure.Name = "m",
         "m before c");
      C.Output_Covariance ([N.NaN], 2, Empty, Output, Failure);
      Assert
        (Failure.Kind = Invalid_Input
         and then Failure.Name = "c"
         and then Failure.Reason = "must have m complete rows",
         "shape before finite check");
      C.Output_Covariance ([N.Max], 1, [1.0], One, Failure);
      Assert (Failure.Kind = No_Value, "overflow error value");
      C.Output_Covariance
        ([1.0, -1.0], 1, [1.0, 2.0, 2.0, 1.0], One, Failure);
      Assert (Failure.Kind = No_Value, "negative output variance");
      C.Output_Covariance
        ([1.0, -1.0], 1, [1.0, 1.0, 1.0, 1.0], One, Failure);
      Assert
        (Failure.Kind = Success and then abs One (7) <= N.Min_Positive,
         "cancelled output variance");
      C.Output_Covariance
        ([0.0, 0.0], 1, [1.0, 0.0, 0.0, 1.0], One, Failure);
      Assert
        (Failure.Kind = Success and then abs One (7) <= N.Min_Positive,
         "zero coefficient row");
      C.Output_Covariance ([Big], 1, [Tiny], One, Failure);
      Assert
        (Failure.Kind = Success
         and then abs (One (7) - Big) <= 8.0 * N.Epsilon * Big,
         "scaled product avoids intermediate overflow");
      C.Output_Correlation
        ([N.Max, N.Max, N.Max, N.Max], 2, Output, Failure);
      Assert
        (Failure.Kind = Success
         and then abs (Output (4) - 1.0) <= 4.0 * N.Epsilon,
         "divide by larger standard uncertainty first");
   end Boundaries;

   procedure Check_Properties (Object : in out Fixture) is
      pragma Unreferenced (Object);
      package Double is new Properties (Long_Float);
      package Single is new Properties (Float);
      procedure Double_Edges is new Boundaries (Long_Float);
      procedure Single_Edges is new Boundaries (Float);
      package F32 is new Ricemath_Gum.Combine (Ricemath_Gum.Single);
      package F64 is new Ricemath_Gum.Combine (Ricemath_Gum.Double);
      X32 : constant Ricemath_Gum.Single.Real_Result :=
        F32.Combined_Standard_Uncertainty
          ([1.5, -2.0, 0.25, 3.0], [0.1, 0.02, 4.0, 0.5]);
      X64 : constant Ricemath_Gum.Double.Real_Result :=
        F64.Combined_Standard_Uncertainty
          ([1.5, -2.0, 0.25, 3.0], [0.1, 0.02, 4.0, 0.5]);
   begin
      Double.Run;
      Single.Run;
      Double_Edges;
      Single_Edges;
      Assert
        (X32.Kind = Success
         and then X64.Kind = Success
         and then abs (Long_Float (X32.Value) - X64.Value)
                  <= 1.0E-6 * X64.Value,
         "Rust f32 agreement bound");
   end Check_Properties;
end Combine_More_Tests;
