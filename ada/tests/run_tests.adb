with Comparison_Tests;
with Coverage_Tests;
with Engine_Tests;
with Summary_Tests;
with Docs_Tests;
with Dual_Tests;
with Jet_Tests;
with Combine_Tests;
with Fixtures;
with Interfaces;
with Ricemath_Gum.Jets;
with Ricemath_Gum.Normal;
with Ricemath_Gum.Sampling;
with Ricemath_Gum.Second_Order;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Fixtures;
with Ricemath_Gum;
with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;

package body Run_Tests is

   package Foundation is
      type Fixture is new AUnit.Test_Fixtures.Test_Fixture
      with null record;
      procedure Check_Version (Object : in out Fixture);
      procedure Check_Errors (Object : in out Fixture);
      procedure Check_Numerics (Object : in out Fixture);
   end Foundation;

   package body Foundation is
      use AUnit.Assertions;
      use Ricemath_Gum;

      procedure Check_Version (Object : in out Fixture) is
         pragma Unreferenced (Object);
         File  : Ada.Text_IO.File_Type;
         Found : Boolean := False;
      begin
         --  Given Cargo.toml, when Version is read, then it agrees.
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line = "version = """ & Version & """" then
                  Found := True;
                  exit;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Found, "Version differs from Cargo.toml");
      end Check_Version;

      procedure Check_Errors (Object : in out Fixture) is
         pragma Unreferenced (Object);
      begin
         --  Given each error, when formatted, then Rust text agrees.
         Assert
           (Text (Invalid ("c", "x")) = "invalid input c: x", "invalid");
         Assert (Text (No_Value_Error ("r")) = "no value: r", "no value");
         Assert
           (Text (No_Convergence_Error ("r")) = "no convergence: r",
            "limit");
         Assert
           (Text (Invalid ("", "")) = "invalid input : ", "empty fields");
         Assert
           (Text (No_Value_Error ("")) = "no value: ", "empty reason");
         Assert
           (Text (No_Convergence_Error ("")) = "no convergence: ",
            "empty limit");
         Assert (Text ((Kind => Success, others => <>)) = "", "success");
      end Check_Errors;

      generic
         type Real is digits <>;
      procedure Check_Real
        (Bits : Positive; Min_Exponent, Max_Exponent : Integer);

      procedure Check_Real
        (Bits : Positive; Min_Exponent, Max_Exponent : Integer)
      is
         package N is new Ricemath_Gum.Numerics (Real);
         use N;
         procedure Equal (Actual, Expected : Real; Message : String);
         procedure Equal (Actual, Expected : Real; Message : String) is
         begin
            Assert (Actual = Expected, Message);
         end Equal;
         Pi_64  : constant Long_Float := 3.141592653589793;
         Result : constant Real_Result :=
           (Kind          => Success,
            Name_Length   => 0,
            Reason_Length => 0,
            Value         => One);
      begin
         --  Given either real type, when constants are read, then they agree.
         Equal (Zero, 0.0, "zero");
         Equal (One, 1.0, "one");
         Equal (Two, 2.0, "two");
         Equal (Half, 0.5, "half");
         Equal (Pi, Real (Pi_64), "pi rounds from f64");
         Equal (Epsilon, 2.0**(1 - Bits), "epsilon");
         Equal (Max, (2.0 - 2.0**(1 - Bits)) * 2.0**Max_Exponent, "max");
         Equal (Min_Positive, 2.0**Min_Exponent, "min normal");
         Assert (Mantissa_Digits = Bits, "mantissa");
         Assert (not (NaN <= Zero) and not (NaN >= Zero), "NaN");
         Assert (Infinity > Max, "infinity");
         Equal (Result.Value, One, "successful result");
      end Check_Real;

      procedure Check_Numerics (Object : in out Fixture) is
         pragma Unreferenced (Object);
         procedure Check_Float is new Check_Real (Float);
         procedure Check_Long is new Check_Real (Long_Float);
      begin
         Check_Float (24, -126, 127);
         Check_Long (53, -1022, 1023);
      end Check_Numerics;
   end Foundation;
   --  Replay and ports of the tests of normal, sampling, second_order.
   package Distributions is
      type Fixture is new AUnit.Test_Fixtures.Test_Fixture
      with null record;
      procedure Check (Object : in out Fixture);
   end Distributions;

   package body Distributions is
      use AUnit.Assertions;
      use all type Ricemath_Gum.Status_Kind;
      use type Interfaces.Unsigned_64;
      function Tail (T : String) return String
      is (T (T'First + 1 .. T'Last));
      State : Interfaces.Unsigned_64 := 0;

      --  SplitMix64, the generator of the Rust tests.
      function Next return Interfaces.Unsigned_64;
      function Next return Interfaces.Unsigned_64 is
         Z : Interfaces.Unsigned_64;
      begin
         State := State + 16#9E37_79B9_7F4A_7C15#;
         Z := State;
         Z :=
           (Z xor Interfaces.Shift_Right (Z, 30))
           * 16#BF58_476D_1CE4_E5B9#;
         Z :=
           (Z xor Interfaces.Shift_Right (Z, 27))
           * 16#94D0_49BB_1331_11EB#;
         return Z xor Interfaces.Shift_Right (Z, 31);
      end Next;

      generic
         type Real is digits <>;
      procedure Check_Real (Path : String);

      procedure Check_Real (Path : String) is
         package F is new Fixtures.Replay (Real);
         package J is new Ricemath_Gum.Jets (F.N);
         package Nm is new Ricemath_Gum.Normal (F.N);
         package S is new Ricemath_Gum.Sampling (F.N);
         package So is new Ricemath_Gum.Second_Order (F.N, J);
         use F.N;
         use J;
         Model  : Fixtures.Strings.Vector;
         Report : F.Report;

         function Eval (X : Jet_Array) return Jet;
         function Draws
           (V : String; Size : Natural; A : Real_Array) return Real_Result;
         function Second
           (V : String; Size : Natural; A : Real_Array) return Real_Result;
         procedure Properties;

         function Eval (X : Jet_Array) return Jet is
            A : constant Natural := X'First;
            M : constant String := Model (1);
            function K (V : Real) return Jet
            is (Constant_Jet (V));
         begin
            if M = "linear" then
               return X (A) + K (2.0) * X (A + 1) - K (3.0) * X (A + 2);
            elsif M = "product" then
               return X (A) * X (A + 1) / X (A + 2);
            elsif M = "power" then
               return
                 Powi (X (A), 2) * Sqrt (X (A + 1)) / Powi (X (A + 2), 3);
            elsif M = "decay" then
               return X (A) * Exp (-(X (A + 1) * X (A + 2)));
            elsif M = "trig" then
               return X (A) * Sin (X (A + 1)) + Cos (X (A) * X (A + 1));
            elsif M = "log_ratio" then
               return X (A + 2) * Ln (X (A) / X (A + 1));
            elsif M = "gauge" then
               return
                 (X (A) * (K (1.0) + X (A + 1) * X (A + 2)) + X (A + 3))
                 / (K (1.0) + X (A + 4) * X (A + 2));
            elsif M = "product2" then
               return X (A) * X (A + 1);
            elsif M = "square" then
               return X (A) * X (A);
            end if;
            return X (A);
         end Eval;

         function Cdf
           (V : String; Size : Natural; A : Real_Array) return Real_Result;
         function Quantile
           (V : String; Size : Natural; A : Real_Array) return Real_Result;
         function Uniform
           (V : String; Size : Natural; A : Real_Array) return Real_Result;
         function Cdf
           (V : String; Size : Natural; A : Real_Array) return Real_Result
         is
            pragma Unreferenced (V, Size);
         begin
            return Nm.Normal_Cdf (A (A'First));
         end Cdf;
         function Quantile
           (V : String; Size : Natural; A : Real_Array) return Real_Result
         is
            pragma Unreferenced (V, Size);
         begin
            return Nm.Normal_Quantile (A (A'First));
         end Quantile;
         function Uniform
           (V : String; Size : Natural; A : Real_Array) return Real_Result
         is
            pragma Unreferenced (Size, A);
         begin
            return
              (Success,
               0,
               0,
               S.Uniform_Open (Interfaces.Unsigned_64'Value (Tail (V))));
         end Uniform;

         function Draws
           (V : String; Size : Natural; A : Real_Array) return Real_Result
         is
            pragma Unreferenced (Size);
            P   : constant Fixtures.Strings.Vector :=
              Fixtures.Split (V, '/');
            B   : constant Natural := A'First;
            D   : constant Distribution :=
              (if P (1) = "normal"
               then (Normal, A (B), A (B + 1))
               elsif P (1) = "rectangular"
               then (Rectangular, A (B), A (B + 1))
               elsif P (1) = "triangular"
               then (Triangular, A (B), A (B + 2), A (B + 1))
               elsif P (1) = "arcsine"
               then (Arcsine, A (B), A (B + 1))
               else (Student_T, A (B), A (B + 1), A (B + 2)));
            Got : Real_Result;
         begin
            State := Interfaces.Unsigned_64'Value (Tail (P (3)));
            for Count in 0 .. Natural'Value (Tail (P (4))) loop
               Got := S.Sample (D, Next'Access);
               exit when Got.Kind /= Success;
            end loop;
            return Got;
         end Draws;

         function Second
           (V : String; Size : Natural; A : Real_Array) return Real_Result
         is
            Work : J.Jet_Array (1 .. Size);
         begin
            Model := Fixtures.Split (V, '/');
            return
              So.Second_Order_Standard_Uncertainty
                (Eval'Access,
                 A (A'First .. A'First + Size - 1),
                 A (A'First + Size .. A'Last),
                 Work);
         end Second;

         procedure Properties is
            Unit     : constant Real := 2.0**(1 - Mantissa_Digits);
            Work     : J.Jet_Array (1 .. 2);
            One_Work : J.Jet_Array (1 .. 1);
            Got      : Real_Result;
            P, Q     : Real_Result;
         begin
            --  Given the end words, when mapped, then ends are exact.
            Assert (S.Uniform_Open (0) = Unit / 2.0, "lowest word");
            Assert
              (S.Uniform_Open (Interfaces.Unsigned_64'Last)
               = 1.0 - Unit / 2.0,
               "highest word");
            --  Given a seed twice, when sampled, then the draws agree.
            State := 42;
            P := S.Sample ((Normal, 1.0, 2.0), Next'Access);
            State := 42;
            Q := S.Sample ((Normal, 1.0, 2.0), Next'Access);
            Assert (P.Kind = Success and then P.Value = Q.Value, "seed");
            --  Given known points, when evaluated, then they agree.
            P := Nm.Normal_Cdf (1.0);
            Assert (abs (P.Value - 0.8413447460685429) <= 1.0E-6, "cdf 1");
            Assert (Nm.Normal_Cdf (0.0).Value = 0.5, "cdf 0");
            P := Nm.Normal_Quantile (0.975);
            Assert
              (abs (P.Value - 1.959963984540054) <= 1.0E-4, "q 0.975");
            Assert (Nm.Normal_Quantile (0.5).Value = 0.0, "median");
            Got := Nm.Normal_Quantile (1.0);
            Assert
              (Got.Kind = Invalid_Input and then Got.Failure.Name = "p",
               "p = 1");
            Got := Nm.Normal_Cdf (NaN);
            Assert
              (Got.Kind = Invalid_Input and then Got.Failure.Name = "z",
               "z NaN");
            --  Given y = x0 x1 at (0,0), u = (0.5,2), then u_c = 1.
            Model := Fixtures.Split ("product2", '/');
            Got :=
              So.Second_Order_Standard_Uncertainty
                (Eval'Access, [0.0, 0.0], [0.5, 2.0], Work);
            Assert
              (Got.Kind = Success
               and then abs (Got.Value - 1.0) <= 4.0 * Epsilon,
               "second order product");
            Got :=
              So.Second_Order_Standard_Uncertainty
                (Eval'Access, [1.0], [1.0], Work);
            Assert
              (Got.Kind = Invalid_Input and then Got.Failure.Name = "work",
               "work");
            Got :=
              So.Second_Order_Standard_Uncertainty
                (Eval'Access, [1.0], [-1.0], One_Work);
            Assert
              (Got.Kind = Invalid_Input and then Got.Failure.Name = "u",
               "u");
         end Properties;
      begin
         Report := F.Run (Path, "normal_cdf", Cdf'Access);
         Assert (Report.Rows > 0 and Report.Failures = 0, "cdf replay");
         Report := F.Run (Path, "normal_quantile", Quantile'Access);
         Assert
           (Report.Rows > 0 and Report.Failures = 0, "quantile replay");
         Report := F.Run (Path, "uniform_open", Uniform'Access);
         Assert
           (Report.Rows = 20 and Report.Failures = 0, "uniform replay");
         Report := F.Run (Path, "sample", Draws'Access);
         Assert
           (Report.Rows = 188
            and Report.Error_Rows = 8
            and Report.Failures = 0,
            "sample replay");
         Report :=
           F.Run
             (Path, "second_order_standard_uncertainty", Second'Access);
         Assert (Report.Rows > 0 and Report.Failures = 0, "second replay");
         Properties;
      end Check_Real;

      procedure Check (Object : in out Fixture) is
         pragma Unreferenced (Object);
         procedure Check_Double is new Check_Real (Long_Float);
         procedure Check_Single is new Check_Real (Float);
      begin
         Check_Double ("tests/fixtures/values.tsv");
         Check_Single ("tests/fixtures/values_f32.tsv");
      end Check;
   end Distributions;
   package Distribution_Caller is new
     AUnit.Test_Caller (Distributions.Fixture);
   package Comparison_Caller is new
     AUnit.Test_Caller (Comparison_Tests.Fixture);
   package Coverage_Caller is new
     AUnit.Test_Caller (Coverage_Tests.Fixture);
   package Summary_Caller is new AUnit.Test_Caller (Summary_Tests.Fixture);
   package Docs_Caller is new AUnit.Test_Caller (Docs_Tests.Fixture);
   package Engine_Caller is new AUnit.Test_Caller (Engine_Tests.Fixture);
   package Dual_Caller is new AUnit.Test_Caller (Dual_Tests.Fixture);
   package Jet_Caller is new AUnit.Test_Caller (Jet_Tests.Fixture);
   package Caller is new AUnit.Test_Caller (Foundation.Fixture);
   package Combine_Caller is new AUnit.Test_Caller (Combine_Tests.Fixture);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("version", Foundation.Check_Version'Access));
      Result.Add_Test
        (Caller.Create ("errors", Foundation.Check_Errors'Access));
      Result.Add_Test
        (Caller.Create ("both reals", Foundation.Check_Numerics'Access));
      Result.Add_Test
        (Combine_Caller.Create
           ("combine replay", Combine_Tests.Check_Replay'Access));
      Result.Add_Test
        (Combine_Caller.Create
           ("matrix replay", Combine_Tests.Check_Matrices'Access));
      Result.Add_Test
        (Combine_Caller.Create
           ("combine properties", Combine_Tests.Check_Properties'Access));
      Result.Add_Test
        (Dual_Caller.Create
           ("dual replay and properties", Dual_Tests.Check'Access));
      Result.Add_Test
        (Distribution_Caller.Create
           ("normal, sampling, second order", Distributions.Check'Access));
      Result.Add_Test
        (Comparison_Caller.Create
           ("conformity and comparison replay",
            Comparison_Tests.Check'Access));
      Result.Add_Test
        (Coverage_Caller.Create
           ("student t and coverage", Coverage_Tests.Check'Access));
      Result.Add_Test
        (Jet_Caller.Create
           ("jet replay and properties", Jet_Tests.Check'Access));
      Result.Add_Test
        (Summary_Caller.Create ("summary", Summary_Tests.Check'Access));
      Result.Add_Test
        (Docs_Caller.Create
           ("docs example", Docs_Tests.Check_Example'Access));
      Result.Add_Test
        (Docs_Caller.Create
           ("docs functions", Docs_Tests.Check_Functions'Access));
      Result.Add_Test
        (Docs_Caller.Create
           ("alire fields", Docs_Tests.Check_Alire'Access));
      Result.Add_Test
        (Engine_Caller.Create
           ("monte carlo, welch, budget", Engine_Tests.Check'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
