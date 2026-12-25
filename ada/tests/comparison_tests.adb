with Ada.Characters.Latin_1;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixtures;
with Ricemath_Gum.Comparison;
with Ricemath_Gum.Conformity;

package body Comparison_Tests is
   use AUnit.Assertions;
   use all type Ricemath_Gum.Status_Kind;

   Tab : constant Character := Ada.Characters.Latin_1.HT;

   function Numbers (Text, Sep : String) return Fixtures.Strings.Vector;
   function Numbers (Text, Sep : String) return Fixtures.Strings.Vector is
      Result : Fixtures.Strings.Vector;
   begin
      if Text /= "-" then
         Result := Fixtures.Split (Text, Sep (Sep'First));
      end if;
      return Result;
   end Numbers;

   generic
      type Real is digits <>;
   procedure Check_Real (Double : Boolean);

   procedure Check_Real (Double : Boolean) is
      package F is new Fixtures.Replay (Real);
      package Cf is new Ricemath_Gum.Conformity (F.N);
      package Cp is new Ricemath_Gum.Comparison (F.N);
      use F.N;
      use Cf;

      --  The values of a row as a Real_Array.
      function Convert (V : Fixtures.Strings.Vector) return Real_Array;
      function Convert (V : Fixtures.Strings.Vector) return Real_Array is
         Result : Real_Array (0 .. Natural (V.Length) - 1);
      begin
         for I in Result'Range loop
            Result (I) := Real (Fixtures.Number (V (I + 1)));
         end loop;
         return Result;
      end Convert;

      --  Whether the failure of Got has the name or kind that Want gives.
      function Matches
        (Want : String;
         Kind : Ricemath_Gum.Status_Kind;
         Name : String) return Boolean;
      function Matches
        (Want : String;
         Kind : Ricemath_Gum.Status_Kind;
         Name : String) return Boolean
      is
         Prefix : constant String := "InvalidInput:";
      begin
         if Want = "NoValue" then
            return Kind = No_Value;
         elsif Want'Length > Prefix'Length
           and then Want (Want'First .. Want'First + Prefix'Length - 1)
                    = Prefix
         then
            return
              Kind = Invalid_Input
              and then Name = Want (Want'First + Prefix'Length .. Want'Last);
         end if;
         return Kind = Invalid_Input and then Name = Want;
      end Matches;

      function Close
        (Got, Want, Tol : Real; Relative : Boolean) return Boolean;
      function Close
        (Got, Want, Tol : Real; Relative : Boolean) return Boolean is
      begin
         if Got = Want then
            return True;
         end if;
         return
           abs (Got - Want) <= (if Relative then Tol * abs Want else Tol);
      end Close;

      Failures : Natural := 0;
      Rows     : Natural := 0;
      Errors   : Natural := 0;

      procedure Fail (Line : String);
      procedure Fail (Line : String) is
      begin
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("row failed: " & Line);
      end Fail;

      --  Compares Got with the expected texts.
      procedure Compare
        (Line : String;
         Got  : Real_Array;
         Want : Fixtures.Strings.Vector;
         Tol  : Real;
         Rel  : Boolean;
         Tau0 : Boolean := False);
      procedure Compare
        (Line : String;
         Got  : Real_Array;
         Want : Fixtures.Strings.Vector;
         Tol  : Real;
         Rel  : Boolean;
         Tau0 : Boolean := False)
      is
         W : constant Real_Array := Convert (Want);
      begin
         if W'Length /= Got'Length then
            Fail (Line);
            return;
         end if;
         for I in W'Range loop
            if Tau0 and then W (I) = 0.0 then
               if abs Got (Got'First + I) > 1.0E-14 then
                  Fail (Line);
               end if;
            elsif not Close (Got (Got'First + I), W (I), Tol, Rel) then
               Fail (Line);
            end if;
         end loop;
      end Compare;

      procedure Conformity_Row
        (Line : String; Fields : Fixtures.Strings.Vector);
      procedure Conformity_Row
        (Line : String; Fields : Fixtures.Strings.Vector)
      is
         Name          : constant String := Fields (1);
         A             : constant Real_Array :=
           Convert (Numbers (Fields (2), " "));
         Tol           : constant Real :=
           Real (Fixtures.Number (Fields (if Double then 7 else 8)));
         Rel           : constant Boolean := Fields (6) = "rel";
         Want          : Fixtures.Strings.Vector :=
           Numbers (Fields (4), ",");
         Err           : constant String := Fields (3);
         One           : Real_Result;
         Pair          : Limit_Results.Result;
         Dec           : Decision_Results.Result;
         Kind          : Ricemath_Gum.Status_Kind := Success;
         Text          : String (1 .. 64) := [others => ' '];
         Last          : Natural := 0;
         Value, Second : Real := 0.0;
         Two           : Boolean := False;
         Letter        : Character := ' ';
         procedure Take (R : Real_Result);
         procedure Take (R : Real_Result) is
         begin
            Kind := R.Kind;
            if R.Kind = Success then
               Value := R.Value;
            elsif R.Kind = Invalid_Input then
               Last := R.Failure.Name'Length;
               Text (1 .. Last) := R.Failure.Name;
            end if;
         end Take;
      begin
         if Name = "conformity_probability" then
            Take
              (Conformity_Probability (A (0), A (1), A (2), A (3), A (4)));
         elsif Name = "nonconformance_probability" then
            Take
              (Nonconformance_Probability
                 (A (0), A (1), A (2), A (3), A (4)));
         elsif Name = "guard_band_simple" then
            Take (Guard_Band_Simple (A (0), A (1)));
         elsif Name = "measurement_capability_index" then
            Take (Measurement_Capability_Index (A (0), A (1), A (2)));
         elsif Name = "test_uncertainty_ratio" then
            Take (Test_Uncertainty_Ratio (A (0), A (1), A (2)));
         elsif Name = "consumer_risk" then
            Take
              (Consumer_Risk
                 (A (0), A (1), A (2), A (3), A (4), A (5), A (6)));
         elsif Name = "producer_risk" then
            Take
              (Producer_Risk
                 (A (0), A (1), A (2), A (3), A (4), A (5), A (6)));
         elsif Name = "acceptance_limits"
           or else Name = "acceptance_limits_guarded"
         then
            Two := True;
            Pair :=
              (if Name = "acceptance_limits"
               then Acceptance_Limits (A (0), A (1), A (2), A (3))
               else Acceptance_Limits_Guarded (A (0), A (1), A (2)));
            Kind := Pair.Kind;
            if Kind = Success then
               Value := Pair.Value.Lower;
               Second := Pair.Value.Upper;
            elsif Kind = Invalid_Input then
               Last := Pair.Failure.Name'Length;
               Text (1 .. Last) := Pair.Failure.Name;
            end if;
         elsif Name = "decision" then
            Dec :=
              Decision
                (A (0),
                 A (1),
                 A (2),
                 A (3),
                 (Kind  => Rule_Kind'Val (Integer (A (4))),
                  Value => A (5)));
            Kind := Dec.Kind;
            if Kind = Success then
               Value := Dec.Value.Probability;
               Letter :=
                 (if Dec.Value.Decision = Accept_Item then 'A' else 'R');
            elsif Kind = Invalid_Input then
               Last := Dec.Failure.Name'Length;
               Text (1 .. Last) := Dec.Failure.Name;
            end if;
         else
            Fail ("unknown function " & Name);
            return;
         end if;
         if Err /= "-" then
            Errors := Errors + 1;
            if not Matches (Err, Kind, Text (1 .. Last)) then
               Fail (Line);
            end if;
            return;
         end if;
         Rows := Rows + 1;
         if Kind /= Success then
            Fail (Line);
            return;
         end if;
         if Letter /= ' ' then
            if Want (1) /= [1 => Letter] then
               Fail (Line);
            end if;
            Want.Delete_First;
         end if;
         Compare
           (Line,
            (if Two then [Value, Second] else [Value]),
            Want,
            Tol,
            Rel);
      end Conformity_Row;

      procedure Comparison_Row
        (Line : String; Fields : Fixtures.Strings.Vector);
      procedure Comparison_Row
        (Line : String; Fields : Fixtures.Strings.Vector)
      is
         Name  : constant String := Fields (1);
         P     : constant Real_Array :=
           Convert (Numbers (Fields (3), ","));
         Q     : constant Real_Array :=
           Convert (Numbers (Fields (4), ","));
         Idx   : constant Natural := Natural'Value (Fields (5));
         Err   : constant String := Fields (6);
         Want  : constant Fixtures.Strings.Vector :=
           Numbers (Fields (7), ",");
         One   : Real_Result;
         Eq    : Cp.Equivalence_Results.Result;
         Cn    : Cp.Consensus_Results.Result;
         Ch    : Cp.Chi_Square_Results.Result;
         Cl    : Cp.Class_Results.Result;
         Kind  : Ricemath_Gum.Status_Kind := Success;
         Text  : String (1 .. 64) := [others => ' '];
         Last  : Natural := 0;
         Got   : Real_Array (0 .. 2) := [others => 0.0];
         Count : Natural := 3;
         Class : Cp.Score_Kind;
         procedure Take (R : Real_Result);
         procedure Take (R : Real_Result) is
         begin
            Kind := R.Kind;
            Count := 1;
            if R.Kind = Success then
               Got (0) := R.Value;
            elsif R.Kind = Invalid_Input then
               Last := R.Failure.Name'Length;
               Text (1 .. Last) := R.Failure.Name;
            end if;
         end Take;
      begin
         if Name = "en_number" then
            Take (Cp.En_Number (P (0), P (1), P (2), P (3)));
         elsif Name = "zeta_score" then
            Take (Cp.Zeta_Score (P (0), P (1), P (2), P (3)));
         elsif Name = "z_score" then
            Take (Cp.Z_Score (P (0), P (1), P (2)));
         elsif Name = "z_prime_score" then
            Take (Cp.Z_Prime_Score (P (0), P (1), P (2), P (3)));
         elsif not Double then
            return;
         elsif Name = "score_class" then
            Class :=
              (if Fields (2) = "En"
               then Cp.En
               elsif Fields (2) = "Zeta"
               then Cp.Zeta
               elsif Fields (2) = "Z"
               then Cp.Z
               else Cp.Z_Prime);
            Cl := Cp.Classify_Score (P (0), Class);
            Kind := Cl.Kind;
            Count := 1;
            if Kind = Success then
               Got (0) := Real (Cp.Score_Class'Pos (Cl.Value));
            elsif Kind = Invalid_Input then
               Last := Cl.Failure.Name'Length;
               Text (1 .. Last) := Cl.Failure.Name;
            end if;
         elsif Name
               in "degree_of_equivalence"
                | "pairwise_degree_of_equivalence"
                | "degree_of_equivalence_to_weighted_mean"
         then
            Eq :=
              (if Name = "degree_of_equivalence"
               then
                 Cp.Degree_Of_Equivalence
                   (P (0), P (1), P (2), P (3), P (4))
               elsif Name = "pairwise_degree_of_equivalence"
               then
                 Cp.Pairwise_Degree_Of_Equivalence
                   (P (0), P (1), P (2), P (3))
               else Cp.Degree_Of_Equivalence_To_Weighted_Mean (P, Q, Idx));
            Kind := Eq.Kind;
            if Kind = Success then
               Got := [Eq.Value.D, Eq.Value.U, Eq.Value.Expanded];
            elsif Kind = Invalid_Input then
               Last := Eq.Failure.Name'Length;
               Text (1 .. Last) := Eq.Failure.Name;
            end if;
         elsif Name = "consistency_chi_square" then
            Ch := Cp.Consistency_Chi_Square (P, Q);
            Kind := Ch.Kind;
            if Kind = Success then
               Got := [Ch.Value.Chi2, Real (Ch.Value.Dof), Ch.Value.P];
            elsif Kind = Invalid_Input then
               Last := Ch.Failure.Name'Length;
               Text (1 .. Last) := Ch.Failure.Name;
            end if;
         elsif Name
               in "consensus_dersimonian_laird" | "consensus_mandel_paule"
         then
            Cn :=
              (if Name = "consensus_dersimonian_laird"
               then Cp.Consensus_Dersimonian_Laird (P, Q)
               else Cp.Consensus_Mandel_Paule (P, Q));
            Kind := Cn.Kind;
            if Kind = Success then
               Got := [Cn.Value.Mean, Cn.Value.U, Cn.Value.Tau2];
            elsif Kind = Invalid_Input then
               Last := Cn.Failure.Name'Length;
               Text (1 .. Last) := Cn.Failure.Name;
            end if;
         else
            Fail ("unknown function " & Name);
            return;
         end if;
         if Err /= "-" then
            if Double then
               Errors := Errors + 1;
            end if;
            if not Matches (Err, Kind, Text (1 .. Last)) then
               Fail (Line);
            end if;
            return;
         end if;
         Rows := Rows + 1;
         if Kind /= Success then
            Fail (Line);
            return;
         end if;
         Compare
           (Line,
            Got (0 .. Count - 1),
            Want,
            (if Double then 1.0E-12 else 1.0E-4),
            True,
            Tau0 => True);
      end Comparison_Row;

      procedure Each_Row (Path : String; Conformity : Boolean);
      procedure Each_Row (Path : String; Conformity : Boolean) is
         File : Ada.Text_IO.File_Type;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line'Length > 0
                 and then Line (Line'First) /= '#'
                 and then Line (Line'First .. Line'First + 7) /= "function"
               then
                  if Conformity then
                     Conformity_Row (Line, Fixtures.Split (Line, Tab));
                  else
                     Comparison_Row (Line, Fixtures.Split (Line, Tab));
                  end if;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
      end Each_Row;
   begin
      Each_Row ("tests/data/conformity.tsv", True);
      Assert (Rows >= 60 and Errors >= 20, "conformity rows");
      Assert (Failures = 0, "conformity replay");
      Rows := 0;
      Errors := 0;
      Each_Row ("tests/data/comparison.tsv", False);
      Assert (Rows >= 40, "comparison rows");
      Assert (Failures = 0, "comparison replay");
   end Check_Real;

   procedure Check (Object : in out Fixture) is
      pragma Unreferenced (Object);
      procedure Check_Double is new Check_Real (Long_Float);
      procedure Check_Single is new Check_Real (Float);
   begin
      Check_Double (True);
      Check_Single (False);
   end Check;
end Comparison_Tests;
