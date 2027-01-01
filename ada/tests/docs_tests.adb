with Ada.Characters.Handling;
with Ada.Characters.Latin_1;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Gum_Example;

package body Docs_Tests is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;

   function Find_Root return String;
   function Find_Root return String is
   begin
      if Ada.Directories.Exists ("docs/ada.md") then
         return "";
      end if;
      return "../";
   end Find_Root;

   function Lines (Path : String) return Unbounded_String;
   function Lines (Path : String) return Unbounded_String is
      File   : Ada.Text_IO.File_Type;
      Result : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Result, Ada.Text_IO.Get_Line (File));
         Append (Result, Ada.Characters.Latin_1.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Lines;

   --  The next line of Text after Position, and its end.
   procedure Next_Line
     (Text     : String;
      Position : in out Positive;
      Line     : out Unbounded_String);
   procedure Next_Line
     (Text     : String;
      Position : in out Positive;
      Line     : out Unbounded_String)
   is
      Stop : Natural := Position;
   begin
      while Stop <= Text'Last
        and then Text (Stop) /= Ada.Characters.Latin_1.LF
      loop
         Stop := Stop + 1;
      end loop;
      Line := To_Unbounded_String (Text (Position .. Stop - 1));
      Position := Stop + 1;
   end Next_Line;

   procedure Check_Example (Object : in out Fixture) is
      pragma Unreferenced (Object);
      Doc      : constant String :=
        To_String (Lines (Find_Root & "docs/ada.md"));
      Marker   : constant String :=
        "<!-- expected output of ada/examples/gum_example.adb -->";
      Start    : constant Natural := Ada.Strings.Fixed.Index (Doc, Marker);
      Expected : constant String := Gum_Example.Output;
      Position : Positive;
      Line     : Unbounded_String;
      Mine     : Positive := Expected'First;
      Want     : Unbounded_String;
      Number   : Natural := 0;
   begin
      Assert (Start > 0, "docs/ada.md has no expected-output marker");
      Position := Start;
      Next_Line (Doc, Position, Line);
      Next_Line (Doc, Position, Line);
      Assert (To_String (Line) = "```text", "output block must open");
      while Mine <= Expected'Last loop
         Number := Number + 1;
         Next_Line (Doc, Position, Line);
         Next_Line (Expected, Mine, Want);
         Assert
           (Line = Want,
            "docs/ada.md output line"
            & Natural'Image (Number)
            & " differs: "
            & To_String (Line));
      end loop;
      Next_Line (Doc, Position, Line);
      Assert (To_String (Line) = "```", "output block must close");
   end Check_Example;

   --  Exceptions to the header test, each with its reason. The names of
   --  a group have the same reason.
   function Is_Exception (Name : String) return Boolean;
   function Is_Exception (Name : String) return Boolean is
   begin
      --  C-only helpers: the Ada kind is Status_Kind and the version is
      --  in alire.toml.
      if Name in "error_kind" | "error_kind_name" | "version" then
         return True;
      end if;
      --  The Ada library has no conformity or comparison package and no
      --  analytic region factor: the Ada page does not list them.
      return
        Name
        in "acceptance_limits"
         | "acceptance_limits_guarded"
         | "conformity_decision"
         | "conformity_probability"
         | "consensus_dersimonian_laird"
         | "consensus_mandel_paule"
         | "consistency_chi_square"
         | "consumer_risk"
         | "coverage_region_factor"
         | "degree_of_equivalence"
         | "degree_of_equivalence_to_weighted_mean"
         | "en_number"
         | "guard_band_simple"
         | "measurement_capability_index"
         | "nonconformance_probability"
         | "pairwise_degree_of_equivalence"
         | "producer_risk"
         | "score_class"
         | "test_uncertainty_ratio"
         | "z_prime_score"
         | "z_score"
         | "zeta_score";
   end Is_Exception;

   function Has_Section (Doc, Name : String) return Boolean;
   function Has_Section (Doc, Name : String) return Boolean is
      Title : String := Name;
      Up    : Boolean := True;
   begin
      for C of Title loop
         if Up then
            C := Ada.Characters.Handling.To_Upper (C);
         end if;
         Up := C = '_';
      end loop;
      return
        Ada.Strings.Fixed.Index
          (Doc,
           Ada.Characters.Latin_1.LF
           & "### "
           & Title
           & Ada.Characters.Latin_1.LF)
        > 0;
   end Has_Section;

   function Is_Number_Form (Header, Doc, Name : String) return Boolean;
   function Is_Number_Form (Header, Doc, Name : String) return Boolean is
      Width : Natural := 0;
   begin
      if Name'Length > 4
        and then Name (Name'Last - 3 .. Name'Last) in "_f32" | "_i64"
      then
         Width := 4;
      elsif Name'Length > 6
        and then Name (Name'Last - 5 .. Name'Last) = "_ratio"
      then
         Width := 6;
      else
         return False;
      end if;
      declare
         Plain : constant String := Name (Name'First .. Name'Last - Width);
      begin
         --  The number forms of this language come with their own task.
         return
           Ada.Strings.Fixed.Index (Header, "rm_gum_" & Plain & "(") > 0
           and then (Has_Section (Doc, Plain)
                     or else Is_Exception (Plain));
      end;
   end Is_Number_Form;

   --  Given form names, only a documented or explicitly excepted plain
   --  function in the header permits omission from the Ada page.
   procedure Check_Number_Forms;
   procedure Check_Number_Forms is
      Header   : constant String :=
        "rm_gum_normal_cdf( rm_gum_z_score( rm_gum_missing(";
      Doc      : constant String :=
        Ada.Characters.Latin_1.LF
        & "### Normal_Cdf"
        & Ada.Characters.Latin_1.LF;
      type Suffix_List is array (Positive range <>) of Unbounded_String;
      Suffixes : constant Suffix_List :=
        [To_Unbounded_String ("_f32"),
         To_Unbounded_String ("_ratio"),
         To_Unbounded_String ("_i64")];
   begin
      for Suffix of Suffixes loop
         Assert
           (Is_Number_Form
              (Header, Doc, "normal_cdf" & To_String (Suffix)),
            "documented plain function permits number forms");
         Assert
           (Is_Number_Form (Header, Doc, "z_score" & To_String (Suffix)),
            "explicit plain exception permits number forms");
         Assert
           (not Is_Number_Form
                  (Header, Doc, "missing" & To_String (Suffix)),
            "undocumented plain function must fail");
         Assert
           (not Is_Number_Form
                  ("", Doc, "normal_cdf" & To_String (Suffix)),
            "orphan form must fail even with a page section");
      end loop;
      Assert
        (not Is_Number_Form (Header, Doc, "normal_cdf_other"),
         "other missing names must fail");
      Assert
        (not Is_Number_Form (Header, Doc, "normal_cdf"),
         "plain names must still be checked");
   end Check_Number_Forms;

   --  Given the C header, when a function has no section in docs/ada.md
   --  and no exception, then the test fails and names the function.
   procedure Check_Header (Doc : String);
   procedure Check_Header (Doc : String) is
      Header : constant String :=
        To_String (Lines (Find_Root & "capi/include/ricemath_gum.h"));
      Prefix : constant String := "rm_gum_";
      I      : Natural := Header'First;
      J      : Natural;
   begin
      while I + Prefix'Length <= Header'Last loop
         if Header (I .. I + Prefix'Length - 1) = Prefix then
            J := I + Prefix'Length;
            while J <= Header'Last
              and then (Header (J) in 'a' .. 'z'
                        or else Header (J) in '0' .. '9'
                        or else Header (J) = '_')
            loop
               J := J + 1;
            end loop;
            declare
               Name : constant String :=
                 Header (I + Prefix'Length .. J - 1);
            begin
               if J <= Header'Last
                 and then Header (J) = '('
                 and then not Is_Number_Form (Header, Doc, Name)
                 and then not Is_Exception (Name)
               then
                  Assert
                    (Has_Section (Doc, Name),
                     "docs/ada.md has no section for the C function "
                     & Name);
               end if;
            end;
            I := J;
         else
            I := I + 1;
         end if;
      end loop;
   end Check_Header;

   procedure Check_Functions (Object : in out Fixture) is
      pragma Unreferenced (Object);
      Doc  : constant String :=
        To_String (Lines (Find_Root & "docs/ada.md"));
      type Name_List is array (Positive range <>) of Unbounded_String;
      function U (S : String) return Unbounded_String
      renames To_Unbounded_String;
      List : constant Name_List :=
        [U ("Uncertainty_Budget"),
         U ("Uncertainty_Contributions"),
         U ("Contribution_Shares"),
         U ("Relative_Uncertainty_Power_Model"),
         U ("Combined_Standard_Uncertainty"),
         U ("Combined_Standard_Uncertainty_Correlated"),
         U ("Combined_Standard_Uncertainty_Covariance"),
         U ("Output_Covariance"),
         U ("Output_Correlation"),
         U ("Coverage_Factor"),
         U ("Expanded_Uncertainty"),
         U ("Coverage_Probability"),
         U ("Coverage_Region_Probability"),
         U ("Coverage_Factor_Trapezoidal"),
         U ("Coverage_Probability_Trapezoidal"),
         U ("Coverage_Factor_Arcsine"),
         U ("Sensitivity_Coefficients"),
         U ("Mixed_Derivatives"),
         U ("Monte_Carlo_Fixed"),
         U ("Monte_Carlo_Fixed_Correlated"),
         U ("Monte_Carlo_Adaptive"),
         U ("Normal_Cdf"),
         U ("Normal_Quantile"),
         U ("Uniform_Open"),
         U ("Sample"),
         U ("Second_Order_Standard_Uncertainty"),
         U ("Student_T_Cdf"),
         U ("Student_T_Quantile"),
         U ("Type_A_Evaluation"),
         U ("Type_A_Covariance_Of_Means"),
         U ("Type_A_Correlation"),
         U ("Mc_Summary"),
         U ("Gum_Validation"),
         U ("Mc_Multivariate_Summary"),
         U ("Mc_Coverage_Region_Factor"),
         U ("Effective_Degrees_Of_Freedom"),
         U ("Type_B_Degrees_Of_Freedom"),
         U ("Type_B_Rectangular"),
         U ("Type_B_Triangular"),
         U ("Type_B_Arcsine"),
         U ("Type_B_Trapezoidal"),
         U ("Type_B_Curvilinear_Trapezoidal")];
   begin
      for Name of List loop
         Assert
           (Ada.Strings.Fixed.Index
              (Doc,
               Ada.Characters.Latin_1.LF
               & "### "
               & To_String (Name)
               & Ada.Characters.Latin_1.LF)
            > 0,
            "docs/ada.md has no section for " & To_String (Name));
      end loop;
      Check_Number_Forms;
      Check_Header (Doc);
   end Check_Functions;

   procedure Check_Alire (Object : in out Fixture) is
      pragma Unreferenced (Object);
      Text   : constant String :=
        To_String (Lines (Find_Root & "ada/alire.toml"));
      Key    : constant String := "description = """;
      From   : constant Natural := Ada.Strings.Fixed.Index (Text, Key);
      Last   : Natural;
      type Name_List is array (Positive range <>) of Unbounded_String;
      Fields : constant Name_List :=
        [To_Unbounded_String ("long-description"),
         To_Unbounded_String ("website"),
         To_Unbounded_String ("authors"),
         To_Unbounded_String ("maintainers"),
         To_Unbounded_String ("maintainers-logins"),
         To_Unbounded_String ("licenses"),
         To_Unbounded_String ("tags")];
   begin
      Assert (From > 0, "alire.toml has no description");
      Last :=
        Ada.Strings.Fixed.Index
          (Text (From + Key'Length .. Text'Last), """");
      Assert (Last - (From + Key'Length) <= 72, "description over 72");
      for Field of Fields loop
         Assert
           (Ada.Strings.Fixed.Index (Text, To_String (Field) & " = ") > 0,
            "alire.toml has no " & To_String (Field));
      end loop;
   end Check_Alire;
end Docs_Tests;
