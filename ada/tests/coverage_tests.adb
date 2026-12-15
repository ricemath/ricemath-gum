with AUnit.Assertions;
with Fixtures;
with Ricemath_Gum.Coverage;
with Ricemath_Gum.Student_T;

package body Coverage_Tests is
   use AUnit.Assertions;
   use all type Ricemath_Gum.Status_Kind;

   generic
      type Real is digits <>;
   procedure Check_Real (Path : String);

   procedure Check_Real (Path : String) is
      package F is new Fixtures.Replay (Real);
      package S is new Ricemath_Gum.Student_T (F.N);
      package C is new Ricemath_Gum.Coverage (F.N);
      use F.N;
      Report : F.Report;
      Got    : Real_Result;

      function Cdf
        (V : String; Size : Natural; A : Real_Array) return Real_Result;
      function Quantile
        (V : String; Size : Natural; A : Real_Array) return Real_Result;
      function Factor
        (V : String; Size : Natural; A : Real_Array) return Real_Result;
      function Probability
        (V : String; Size : Natural; A : Real_Array) return Real_Result;
      function Expanded
        (V : String; Size : Natural; A : Real_Array) return Real_Result;
      function Cdf
        (V : String; Size : Natural; A : Real_Array) return Real_Result
      is
         pragma Unreferenced (V, Size);
      begin
         return S.Student_T_Cdf (A (A'First), A (A'First + 1));
      end Cdf;
      function Quantile
        (V : String; Size : Natural; A : Real_Array) return Real_Result
      is
         pragma Unreferenced (V, Size);
      begin
         return S.Student_T_Quantile (A (A'First), A (A'First + 1));
      end Quantile;
      function Factor
        (V : String; Size : Natural; A : Real_Array) return Real_Result
      is
         pragma Unreferenced (V, Size);
      begin
         return C.Coverage_Factor (A (A'First), A (A'First + 1));
      end Factor;
      function Probability
        (V : String; Size : Natural; A : Real_Array) return Real_Result
      is
         pragma Unreferenced (V, Size);
      begin
         return C.Coverage_Probability (A (A'First), A (A'First + 1));
      end Probability;
      function Expanded
        (V : String; Size : Natural; A : Real_Array) return Real_Result
      is
         pragma Unreferenced (V, Size);
      begin
         return
           C.Expanded_Uncertainty
             (A (A'First), A (A'First + 1), A (A'First + 2));
      end Expanded;
   begin
      Report := F.Run (Path, "student_t_cdf", Cdf'Access);
      Assert (Report.Rows > 0 and Report.Failures = 0, "t cdf replay");
      Report := F.Run (Path, "student_t_quantile", Quantile'Access);
      Assert
        (Report.Rows > 0 and Report.Failures = 0, "t quantile replay");
      Report := F.Run (Path, "coverage_factor", Factor'Access);
      Assert (Report.Rows > 0 and Report.Failures = 0, "factor replay");
      Report := F.Run (Path, "coverage_probability", Probability'Access);
      Assert
        (Report.Rows > 0 and Report.Failures = 0, "probability replay");
      Report := F.Run (Path, "expanded_uncertainty", Expanded'Access);
      Assert (Report.Rows > 0 and Report.Failures = 0, "expanded replay");
      --  Given nu = 1 (Cauchy), when t = 1, then the cdf is 3/4.
      Got := S.Student_T_Cdf (1.0, 1.0);
      Assert
        (Got.Kind = Success and then abs (Got.Value - 0.75) <= 1.0E-5,
         "cauchy");
      Got := S.Student_T_Cdf (NaN, 1.0);
      Assert
        (Got.Kind = Invalid_Input and then Got.Failure.Name = "t",
         "t NaN");
      Got := S.Student_T_Quantile (0.5, 0.0);
      Assert
        (Got.Kind = Invalid_Input and then Got.Failure.Name = "nu",
         "nu 0");
      Got := C.Coverage_Factor (0.9544997361036416, Infinity);
      Assert
        (Got.Kind = Success and then abs (Got.Value - 2.0) <= 1.0E-4,
         "k for infinite nu");
      Got := C.Coverage_Probability (NaN, 5.0);
      Assert
        (Got.Kind = Invalid_Input and then Got.Failure.Name = "k",
         "k NaN");
      Got := C.Expanded_Uncertainty (-1.0, 0.95, 5.0);
      Assert
        (Got.Kind = Invalid_Input and then Got.Failure.Name = "u_c",
         "u_c");
      Got := C.Coverage_Factor_Arcsine (1.0);
      Assert
        (Got.Kind = Invalid_Input and then Got.Failure.Name = "p",
         "arcsine");
      Got := C.Coverage_Factor_Trapezoidal (0.5, 2.0);
      Assert
        (Got.Kind = Invalid_Input and then Got.Failure.Name = "beta",
         "beta");
      --  Given beta = 1 (rectangular), then k = sqrt 3 p.
      Got := C.Coverage_Factor_Trapezoidal (0.5, 1.0);
      Assert
        (Got.Kind = Success
         and then abs (Got.Value - 0.5 * 1.7320508075688772) <= 1.0E-5,
         "rectangular k");
   end Check_Real;

   procedure Check (Object : in out Fixture) is
      pragma Unreferenced (Object);
      procedure Check_Double is new Check_Real (Long_Float);
      procedure Check_Single is new Check_Real (Float);
   begin
      Check_Double ("tests/fixtures/values.tsv");
      Check_Single ("tests/fixtures/values_f32.tsv");
   end Check;
end Coverage_Tests;
