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

   generic
      type Real is digits <>;
   procedure Check_Region (Path : String);

   procedure Check_Region (Path : String) is
      package F is new Fixtures.Replay (Real);
      package C is new Ricemath_Gum.Coverage (F.N);
      use F.N;
      Report : F.Report;
      Got    : Real_Result;

      function Region
        (V : String; Size : Natural; A : Real_Array) return Real_Result;
      function Region
        (V : String; Size : Natural; A : Real_Array) return Real_Result
      is
         pragma Unreferenced (V, Size);
      begin
         return
           C.Coverage_Region_Probability
             (A (A'First), Natural (A (A'First + 1)));
      end Region;
   begin
      --  Given the reference rows, when replayed, then the values agree
      --  within the bound of the row and the error rows name the input.
      Report :=
        F.Run
          (Path,
           "coverage_region_probability",
           Region'Access,
           Region => True);
      Assert
        (Report.Rows > 0 and Report.Failures = 0 and Report.Error_Rows = 4,
         "region replay");
      --  Given m = 2, when k = 1, then p = 1 - exp (-1/2).
      Got := C.Coverage_Region_Probability (1.0, 2);
      Assert
        (Got.Kind = Success and then abs (Got.Value - 0.3934693) <= 1.0E-5,
         "region m 2");
      Got := C.Coverage_Region_Probability (0.0, 3);
      Assert (Got.Kind = Success and then Got.Value = 0.0, "region k 0");
      Got := C.Coverage_Region_Probability (Infinity, 3);
      Assert (Got.Kind = Success and then Got.Value = 1.0, "region k inf");
      Got := C.Coverage_Region_Probability (NaN, 2);
      Assert
        (Got.Kind = Invalid_Input and then Got.Failure.Name = "k",
         "region k NaN");
      Got := C.Coverage_Region_Probability (1.0, 101);
      Assert
        (Got.Kind = Invalid_Input and then Got.Failure.Name = "m",
         "region m 101");
   end Check_Region;

   procedure Check (Object : in out Fixture) is
      pragma Unreferenced (Object);
      procedure Check_Double is new Check_Real (Long_Float);
      procedure Check_Single is new Check_Real (Float);
      procedure Region_Double is new Check_Region (Long_Float);
      procedure Region_Single is new Check_Region (Float);
   begin
      Check_Double ("tests/fixtures/values.tsv");
      Check_Single ("tests/fixtures/values_f32.tsv");
      Region_Double ("tests/data/coverage_region.tsv");
      Region_Single ("tests/data/coverage_region_f32.tsv");
   end Check;
end Coverage_Tests;
