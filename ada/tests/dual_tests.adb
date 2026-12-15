with AUnit.Assertions;
with Fixtures;
with Plain_Models;
with Ricemath_Gum.Dual_Numbers;

package body Dual_Tests is
   use AUnit.Assertions;
   use Ricemath_Gum;
   generic
      type Real is digits <>;
   package Check_Real is
      procedure Run (Path : String);
   end Check_Real;
   package body Check_Real is
      package R is new Fixtures.Replay (Real);
      package D is new Ricemath_Gum.Dual_Numbers (R.N);
      package Plain is new Plain_Models (R.N);
      use R.N;
      use D;
      Model : Fixtures.Strings.Vector;
      function Eval (X : Dual_Array) return Dual;
      function Eval (X : Dual_Array) return Dual is
         A : constant Natural := X'First;
         function K (V : Real) return Dual
         is (From_Value (V));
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
         elsif Model (1) = "root" then
            return Sqrt (X (A));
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
         Work : Dual_Array (1 .. Size);
         C    : Real_Array (1 .. Size);
         Y    : Real_Result;
      begin
         Model := Fixtures.Split (Variant, '/');
         Y := Sensitivity_Coefficients (Eval'Access, Args, Work, C);
         if Y.Kind /= Success then
            return Y;
         elsif Model (3) = "y" then
            --  Given a model, when evaluated in duals, then value is exact.
            declare
               Want : constant Real := Plain.Eval (Model (1), Args);
            begin
               Assert
                 (Y.Value = Want
                  and then Real'Copy_Sign (1.0, Y.Value)
                           = Real'Copy_Sign (1.0, Want),
                  "dual plain value " & Variant);
            end;
            return Y;
         end if;
         declare
            Field : constant String := Model (3);
         begin
            return
              (Success,
               0,
               0,
               C
                 (1
                  + Natural'Value
                      (Field (Field'First + 1 .. Field'Last))));
         end;
      end Evaluate;
      A     : constant Dual := (2.0, 1.0);
      B     : constant Dual := From_Value (3.0);
      Work  : Dual_Array (4 .. 4);
      C     : Real_Array (8 .. 8);
      Y     : Real_Result;
      procedure Bad (X : Real_Array; W, L : Natural; Name : String);
      procedure Bad (X : Real_Array; W, L : Natural; Name : String) is
         Buffer : Dual_Array (1 .. W);
         Coeff  : Real_Array (1 .. L);
         Got    : constant Real_Result :=
           Sensitivity_Coefficients (Eval'Access, X, Buffer, Coeff);
      begin
         Assert
           (Got.Kind = Invalid_Input and then Got.Failure.Name = Name,
            "validation order " & Name);
      end Bad;
      procedure Algebra;
      procedure Algebra is
      begin
         --  Given exact operands, when differentiated, then algebra agrees.
         Assert (Value (A * B) = 6.0 and Slope (A * B) = 3.0, "product");
         Assert (Slope (From_Value (1.0) / A) = -0.25, "reciprocal");
         Assert
           (Slope (A + B) = 1.0
            and Slope (A - B) = 1.0
            and Slope (-A) = -1.0,
            "sum and signs");
         Assert
           (Powi (A, 0).Value = 1.0 and Powi (A, 0).Derivative = 0.0,
            "zero power");
         Assert (Powi (A, -2).Derivative = -0.25, "negative power");
         Assert
           (Powi ((1.0, 1.0), Integer'First).Derivative
            = Real (Long_Float (Integer'First)),
            "minimum exponent");
         Assert
           (Powi ((-2.0, 1.0), 3).Value = -8.0
            and Powi ((-2.0, 1.0), -2).Derivative = 0.25,
            "negative base");
         Assert
           (Real'Copy_Sign (1.0, Powi ((-0.0, 1.0), 3).Value) = -1.0,
            "signed zero power");
         Assert (Exp ((10000.0, 1.0)).Value > Real'Last, "exp overflow");
         for I in 0 .. 31 loop
            declare
               X : constant Real := Real (I) / 8.0;
               Z : constant Real := Real (31 - I) / 4.0;
            begin
               Assert
                 (Slope (Dual'(X, 2.0) * Dual'(Z, -3.0))
                  = 2.0 * Z - 3.0 * X,
                  "active seeds");
            end;
         end loop;
      end Algebra;
      procedure Coefficients;
      procedure Coefficients is
         Work : Dual_Array (3 .. 5);
         C    : Real_Array (8 .. 10);
         Got  : Real_Result;
      begin
         --  Given linear inputs, when seeded, then all coefficients agree.
         Model := Fixtures.Split ("linear", '/');
         Got :=
           Sensitivity_Coefficients
             (Eval'Access, [1.0, 2.0, 3.0], Work, C);
         Assert
           (Got.Kind = Success
            and then Got.Value = -4.0
            and then C = Real_Array'[1.0, 2.0, -3.0],
            "linear seeds");
         Model := Fixtures.Split ("product2", '/');
         Got :=
           Sensitivity_Coefficients
             (Eval'Access, [2.0, -3.0], Work (3 .. 4), C (8 .. 9));
         Assert
           (Got.Kind = Success
            and then Got.Value = -6.0
            and then C (8) = -3.0
            and then C (9) = 2.0,
            "product seeds");
      end Coefficients;
      procedure Boundaries;
      procedure Boundaries is
      begin
         --  Given invalid inputs, when called, then argument order is kept.
         Bad ([], 0, 0, "x");
         for X of Real_Array'[NaN, Infinity, -Infinity] loop
            Bad ([X], 0, 0, "x");
         end loop;
         for L in 0 .. 2 loop
            if L /= 1 then
               Bad ([1.0], L, 0, "work");
               Bad ([1.0], 1, L, "c");
            end if;
         end loop;
         Model := Fixtures.Split ("first", '/');
         Y := Sensitivity_Coefficients (Eval'Access, [3.0], Work, C);
         Assert
           (Y.Kind = Success and then Y.Value = 3.0 and then C (8) = 1.0,
            "nonzero buffer bounds");
         Model := Fixtures.Split ("square", '/');
         Y := Sensitivity_Coefficients (Eval'Access, [Real'Last], Work, C);
         Assert (Y.Kind = No_Value, "overflow");
         Model := Fixtures.Split ("root", '/');
         Y := Sensitivity_Coefficients (Eval'Access, [0.0], Work, C);
         Assert (Y.Kind = No_Value, "finite value, infinite derivative");
      end Boundaries;
      procedure Run (Path : String) is
         Report : R.Report;
      begin
         --  Given dual fixtures, when replayed, then O/X and errors agree.
         Report :=
           R.Run (Path, "sensitivity_coefficients", Evaluate'Access);
         Assert
           (Report.Rows = 109
            and Report.Error_Rows = 3
            and Report.X_Rows = 77
            and Report.Failures = 0,
            "dual replay");
         Algebra;
         Coefficients;
         Boundaries;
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
end Dual_Tests;
