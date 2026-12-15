with AUnit.Assertions;
with Fixtures;
with Plain_Models;
with Ricemath_Gum.Jets;

package body Jet_Tests is
   use AUnit.Assertions;
   use Ricemath_Gum;
   generic
      type Real is digits <>;
   package Check_Real is
      procedure Run (Path : String);
   end Check_Real;
   package body Check_Real is
      package R is new Fixtures.Replay (Real);
      package D is new Ricemath_Gum.Jets (R.N);
      package Plain is new Plain_Models (R.N);
      package Reference is new Plain_Models (Ricemath_Gum.Double);
      use R.N;
      use D;
      Model : Fixtures.Strings.Vector;
      function Eval (X : Jet_Array) return Jet;
      function Eval (X : Jet_Array) return Jet is
         A : constant Natural := X'First;
         function K (V : Real) return Jet
         is (Constant_Jet (V));
      begin
         if Model (1) = "linear" then
            return X (A) + K (2.0) * X (A + 1) - K (3.0) * X (A + 2);
         elsif Model (1) = "product" then
            return X (A) * X (A + 1) / X (A + 2);
         elsif Model (1) = "power" then
            return
              Powi (X (A), 2) * Sqrt (X (A + 1)) / Powi (X (A + 2), 3);
         elsif Model (1) = "decay" then
            return X (A) * Exp (-(X (A + 1) * X (A + 2)));
         elsif Model (1) = "trig" then
            return X (A) * Sin (X (A + 1)) + Cos (X (A) * X (A + 1));
         elsif Model (1) = "log_ratio" then
            return X (A + 2) * Ln (X (A) / X (A + 1));
         elsif Model (1) = "gauge" then
            return
              (X (A) * (K (1.0) + X (A + 1) * X (A + 2)) + X (A + 3))
              / (K (1.0) + X (A + 4) * X (A + 2));
         elsif Model (1) = "product2" then
            return X (A) * X (A + 1);
         elsif Model (1) = "square" then
            return X (A) * X (A);
         end if;
         return X (A);
      end Eval;
      function Evaluate
        (Variant : String; Size : Natural; Args : Real_Array)
         return Real_Result;
      function Evaluate
        (Variant : String; Size : Natural; Args : Real_Array)
         return Real_Result
      is
         Work  : Jet_Array (1 .. Size);
         Parts : constant Fixtures.Strings.Vector :=
           Fixtures.Split (Variant, '/');
         function Index (Text : String) return Natural
         is (Natural'Value (Text (Text'First + 1 .. Text'Last)));
         Got   : Derivatives_Result;
      begin
         Model := Parts;
         Got :=
           Mixed_Derivatives
             (Eval'Access,
              Args,
              Index (Parts (2)),
              Index (Parts (3)),
              Work);
         if Got.Kind /= Success then
            if Got.Kind = Invalid_Input then
               return
                 (Invalid_Input,
                  Got.Name_Length,
                  Got.Reason_Length,
                  Got.Failure);
            end if;
            return (No_Value, 0, Got.Reason_Length, Got.Failure);
         end if;
         declare
            F : constant String := Parts (4);
            G : constant Derivatives := Got.Data;
         begin
            return
              (Success,
               0,
               0,
               (if F = "value"
                then G.Value
                elsif F = "d_i"
                then G.D_I
                elsif F = "d_j"
                then G.D_J
                elsif F = "d_ii"
                then G.D_II
                elsif F = "d_ij"
                then G.D_IJ
                elsif F = "d_jj"
                then G.D_JJ
                elsif F = "d_iii"
                then G.D_III
                elsif F = "d_iij"
                then G.D_IIJ
                elsif F = "d_ijj"
                then G.D_IJJ
                else G.D_JJJ));
         end;
      end Evaluate;
      procedure Bad
        (X : Real_Array; W : Natural; I, J : Natural; Name : String);
      procedure Bad
        (X : Real_Array; W : Natural; I, J : Natural; Name : String)
      is
         Buffer : Jet_Array (1 .. W);
         Got    : constant Derivatives_Result :=
           Mixed_Derivatives (Eval'Access, X, I, J, Buffer);
      begin
         Assert
           (Got.Kind = Invalid_Input and then Got.Failure.Name = Name,
            "validation order " & Name);
      end Bad;
      procedure Properties;
      procedure Properties is
         Work     : Jet_Array (1 .. 2);
         One_Work : Jet_Array (1 .. 1);
         Got      : Derivatives_Result;
         A, B     : Jet := Constant_Jet (1.0);
         P        : Jet;
         Z        : Jet := Constant_Jet (0.0);
         Slots    : constant array (0 .. 3) of Natural := [0, 1, 3, 6];
         Want     : constant Real_Array (0 .. 9) :=
           [1.0, 1.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0];
      begin
         --  Given product2 at (2,3), when differentiated, then exact.
         Model := Fixtures.Split ("product2", '/');
         Got := Mixed_Derivatives (Eval'Access, [2.0, 3.0], 0, 1, Work);
         Assert
           (Got.Kind = Success
            and then Got.Data.D_I = 3.0
            and then Got.Data.D_J = 2.0
            and then Got.Data.D_IJ = 1.0
            and then Got.Data.D_II = 0.0
            and then Got.Data.D_JJ = 0.0
            and then Got.Data.D_III = 0.0
            and then Got.Data.D_IIJ = 0.0
            and then Got.Data.D_IJJ = 0.0
            and then Got.Data.D_JJJ = 0.0,
            "product2");
         Model := Fixtures.Split ("square", '/');
         Got := Mixed_Derivatives (Eval'Access, [1.5], 0, 0, One_Work);
         Assert
           (Got.Kind = Success
            and then Got.Data.D_I = 3.0
            and then Got.Data.D_II = 2.0
            and then Got.Data.D_III = 0.0,
            "square");
         A.Coefficients (1) := 1.0;
         B.Coefficients (2) := 1.0;
         P := A * B;
         Assert (P.Coefficients = Want, "jet product");
         Z.Coefficients (1) := 1.0;
         for N in 0 .. 3 loop
            for Slot in 0 .. 3 loop
               Assert
                 (Powi (Z, N).Coefficients (Slots (Slot))
                  = (if N = Slot then 1.0 else 0.0),
                  "zero base powers");
            end loop;
         end loop;
         Bad ([], 0, 0, 0, "x");
         Bad ([1.0], 1, 1, 0, "i");
         Bad ([1.0, 2.0], 2, 0, 2, "j");
         Bad ([1.0, 2.0], 1, 0, 1, "work");
         Model := Fixtures.Split ("square", '/');
         Got :=
           Mixed_Derivatives (Eval'Access, [Real'Last], 0, 0, One_Work);
         Assert (Got.Kind = No_Value, "overflow");
      end Properties;
      function Model_Value
        (Variant : String; Size : Natural; Args : Real_Array)
         return Real_Result;
      function Model_Value
        (Variant : String; Size : Natural; Args : Real_Array)
         return Real_Result
      is
         Work        : Jet_Array (1 .. Size);
         Got         : Derivatives_Result;
         Want        : Real;
         Plus, Minus : Ricemath_Gum.Double.Real_Array (Args'Range);
         H, Estimate : Long_Float;
      begin
         Model := Fixtures.Split (Variant, '/');
         Got := Mixed_Derivatives (Eval'Access, Args, 0, 0, Work);
         Assert (Got.Kind = Success, "model value result");
         Want := Plain.Eval (Model (1), Args);
         Assert
           (abs (Got.Data.Value - Want) <= 8.0 * Epsilon * abs Want,
            "plain value " & Variant);
         for I in Args'Range loop
            Plus (I) := Long_Float (Args (I));
         end loop;
         Minus := Plus;
         H := 1.0E-5 * Long_Float'Max (abs Plus (Plus'First), 1.0);
         Plus (Plus'First) := Plus (Plus'First) + H;
         Minus (Minus'First) := Minus (Minus'First) - H;
         Estimate :=
           (Reference.Eval (Model (1), Plus)
            - Reference.Eval (Model (1), Minus))
           / (2.0 * H);
         Assert
           (abs (Long_Float (Got.Data.D_I) - Estimate)
            <= 1.0E-3 * (1.0 + abs Estimate),
            "central difference " & Variant);
         return (Success, 0, 0, Got.Data.Value);
      end Model_Value;
      procedure Symmetry;
      procedure Symmetry is
         Work : Jet_Array (4 .. 6);
         A, B : Derivatives_Result;
      begin
         --  Given decay, when directions swap, then mixed partials agree.
         Model := Fixtures.Split ("decay", '/');
         A :=
           Mixed_Derivatives (Eval'Access, [100.0, 0.5, 2.0], 1, 2, Work);
         B :=
           Mixed_Derivatives (Eval'Access, [100.0, 0.5, 2.0], 2, 1, Work);
         Assert (A.Kind = Success and B.Kind = Success, "symmetry result");
         Assert
           (abs (A.Data.D_IIJ - B.Data.D_IJJ)
            <= 8.0 * Epsilon * abs A.Data.D_IIJ
            and abs (A.Data.D_IJ - B.Data.D_IJ)
                <= 8.0 * Epsilon * abs A.Data.D_IJ,
            "mixed partial symmetry");
      end Symmetry;
      procedure Run (Path : String) is
         Report : R.Report;
      begin
         --  Given jet fixtures, when replayed, then every row agrees.
         Report := R.Run (Path, "mixed_derivatives", Evaluate'Access);
         Assert
           (Report.Rows = 344
            and Report.Error_Rows = 4
            and Report.X_Rows = 0
            and Report.Failures = 0,
            "jet replay");
         --  Given model fixtures, when evaluated, then plain values and
         --  independent central differences agree in both precisions.
         Report := R.Run (Path, "model_value", Model_Value'Access);
         Assert
           (Report.Rows = 29
            and Report.Error_Rows = 0
            and Report.X_Rows = 0
            and Report.Failures = 0,
            "model value replay");
         Properties;
         Symmetry;
      end Run;
   end Check_Real;
   procedure Check (Object : in out Fixture) is
      pragma Unreferenced (Object);
      package Double is new Check_Real (Long_Float);
      package Single is new Check_Real (Float);
   begin
      Double.Run ("tests/fixtures/values.tsv");
      Single.Run ("tests/fixtures/values_f32.tsv");
   end Check;
end Jet_Tests;
