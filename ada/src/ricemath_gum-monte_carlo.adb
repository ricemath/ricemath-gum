with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Gum.Results;
with Ricemath_Gum.Sampling;
with Ricemath_Gum.Summary;

package body Ricemath_Gum.Monte_Carlo is
   use N;
   package R_Of is new Ricemath_Gum.Results (N);
   package H is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package S is new Ricemath_Gum.Sampling (N);
   package Sm is new Ricemath_Gum.Summary (N);

   None : constant Ricemath_Gum.Error := (Success, 0, 0, "");

   function Check
     (Count : Natural; X_Length : Natural; P : Real) return Real_Result;
   function Check
     (Count : Natural; X_Length : Natural; P : Real) return Real_Result is
   begin
      if Count = 0 then
         return R_Of.Fail ("inputs", "must hold at least one value");
      elsif X_Length /= Count then
         return R_Of.Fail ("x", "has the wrong length");
      elsif not R_Of.Finite (P) or else P <= 0.0 or else P >= 1.0 then
         return R_Of.Fail ("p", "must be finite and in (0, 1)");
      end if;
      return R_Of.Success_Of (0.0);
   end Check;

   procedure Run_Trials
     (Model   : not null access function (X : Real_Array) return Real;
      Inputs  : Distribution_Array;
      Next    : not null access function return Interfaces.Unsigned_64;
      X       : in out Real_Array;
      Values  : in out Real_Array;
      Failure : out Ricemath_Gum.Error);
   procedure Run_Trials
     (Model   : not null access function (X : Real_Array) return Real;
      Inputs  : Distribution_Array;
      Next    : not null access function return Interfaces.Unsigned_64;
      X       : in out Real_Array;
      Values  : in out Real_Array;
      Failure : out Ricemath_Gum.Error)
   is
      Draw : Real_Result;
   begin
      Failure := None;
      for Y in Values'Range loop
         for I in Inputs'Range loop
            Draw := S.Sample (Inputs (I), Next);
            if Draw.Kind /= Success then
               Failure := Draw.Failure;
               return;
            end if;
            X (X'First + I - Inputs'First) := Draw.Value;
         end loop;
         Draw := R_Of.Value_Of (Model (X));
         if Draw.Kind /= Success then
            Failure := Draw.Failure;
            return;
         end if;
         Values (Y) := Draw.Value;
      end loop;
   end Run_Trials;

   procedure Monte_Carlo_Fixed
     (Model   : not null access function (X : N.Real_Array) return N.Real;
      Inputs  : Distribution_Array;
      Next    : not null access function return Interfaces.Unsigned_64;
      P       : N.Real;
      X       : in out N.Real_Array;
      Values  : in out N.Real_Array;
      Result  : out N.Mc_Summary;
      Failure : out Ricemath_Gum.Error)
   is
      Valid : constant Real_Result := Check (Inputs'Length, X'Length, P);
   begin
      Result := (others => 0.0);
      if Valid.Kind /= Success then
         Failure := Valid.Failure;
         return;
      end if;
      Run_Trials (Model, Inputs, Next, X, Values, Failure);
      if Failure.Kind = Success then
         Sm.Mc_Summary (Values, P, Result, Failure);
      end if;
   end Monte_Carlo_Fixed;

   --  Cholesky factor of V (n by n) into L, from Work offset Base.
   procedure Cholesky
     (V       : Real_Array;
      Dim     : Natural;
      L       : in out Real_Array;
      Failure : out Ricemath_Gum.Error);
   procedure Cholesky
     (V       : Real_Array;
      Dim     : Natural;
      L       : in out Real_Array;
      Failure : out Ricemath_Gum.Error)
   is
      function At_V (I, J : Natural) return Real
      is (V (V'First + I * Dim + J));
      function At_L (I, J : Natural) return Real
      is (L (L'First + I * Dim + J));
      Top                   : Real := 0.0;
      Tol, Pivot, Root, Sum : Real;
      Zero                  : Boolean;
   begin
      Failure := None;
      for I in 0 .. Dim - 1 loop
         Top := Real'Max (Top, At_V (I, I));
      end loop;
      Tol := Real (Dim) * Epsilon * Top;
      for J in 0 .. Dim - 1 loop
         Pivot := At_V (J, J);
         for K in 0 .. J - 1 loop
            Pivot := Pivot - At_L (J, K) * At_L (J, K);
         end loop;
         if Pivot < -Tol then
            Failure :=
              No_Value_Error
                ("the covariance matrix is not positive semidefinite");
            return;
         end if;
         Zero := Pivot <= Tol;
         Root := (if Zero then 0.0 else H.Sqrt (Pivot));
         L (L'First + J * Dim + J) := Root;
         for I in J + 1 .. Dim - 1 loop
            Sum := At_V (I, J);
            for K in 0 .. J - 1 loop
               Sum := Sum - At_L (I, K) * At_L (J, K);
            end loop;
            L (L'First + I * Dim + J) :=
              (if Zero then 0.0 else Sum / Root);
         end loop;
         for I in 0 .. J - 1 loop
            L (L'First + I * Dim + J) := 0.0;
         end loop;
      end loop;
   end Cholesky;

   function Check_Covariance (Mean, V : Real_Array) return Real_Result;
   function Check_Covariance (Mean, V : Real_Array) return Real_Result is
      Dim : constant Natural := Mean'Length;
   begin
      if Dim = 0 then
         return R_Of.Fail ("mean", "must hold at least one value");
      elsif not (for all X of Mean => R_Of.Finite (X)) then
         return R_Of.Fail ("mean", "each value must be finite");
      elsif Dim > Natural'Last / Dim or else V'Length /= Dim * Dim then
         return R_Of.Fail ("v", "has the wrong length");
      elsif not (for all X of V => R_Of.Finite (X)) then
         return R_Of.Fail ("v", "each value must be finite");
      end if;
      for I in 0 .. Dim - 1 loop
         for J in 0 .. I - 1 loop
            if V (V'First + I * Dim + J) /= V (V'First + J * Dim + I) then
               return R_Of.Fail ("v", "must be symmetric");
            end if;
         end loop;
      end loop;
      for I in 0 .. Dim - 1 loop
         if V (V'First + I * Dim + I) < 0.0 then
            return R_Of.Fail ("v", "the diagonal must be at least 0");
         end if;
      end loop;
      return R_Of.Success_Of (0.0);
   end Check_Covariance;

   procedure Monte_Carlo_Fixed_Correlated
     (Model   : not null access function (X : N.Real_Array) return N.Real;
      Mean, V : N.Real_Array;
      Next    : not null access function return Interfaces.Unsigned_64;
      P       : N.Real;
      Work    : in out N.Real_Array;
      Values  : in out N.Real_Array;
      Result  : out N.Mc_Summary;
      Failure : out Ricemath_Gum.Error)
   is
      Dim   : constant Natural := Mean'Length;
      Valid : Real_Result := Check_Covariance (Mean, V);
      Draw  : Real_Result;
      Sum   : Real;
   begin
      Result := (others => 0.0);
      if Valid.Kind /= Success then
         Failure := Valid.Failure;
         return;
      end if;
      Valid :=
        (if not R_Of.Finite (P) or else P <= 0.0 or else P >= 1.0
         then R_Of.Fail ("p", "must be finite and in (0, 1)")
         elsif Work'Length < Dim * Dim + 2 * Dim
         then R_Of.Fail ("work", "must hold n * n + 2 n values")
         else R_Of.Success_Of (0.0));
      if Valid.Kind /= Success then
         Failure := Valid.Failure;
         return;
      end if;
      declare
         W  : constant Natural := Work'First;
         Zs : constant Natural := W + Dim * Dim;
         Xs : constant Natural := Zs + Dim;
      begin
         Cholesky (V, Dim, Work (W .. Zs - 1), Failure);
         if Failure.Kind /= Success then
            return;
         end if;
         for Y in Values'Range loop
            for I in 0 .. Dim - 1 loop
               Draw := S.Sample ((Normal, 0.0, 1.0), Next);
               if Draw.Kind /= Success then
                  Failure := Draw.Failure;
                  return;
               end if;
               Work (Zs + I) := Draw.Value;
            end loop;
            for I in 0 .. Dim - 1 loop
               Sum := Mean (Mean'First + I);
               for K in 0 .. I loop
                  Sum := Sum + Work (W + I * Dim + K) * Work (Zs + K);
               end loop;
               Work (Xs + I) := Sum;
            end loop;
            Draw := R_Of.Value_Of (Model (Work (Xs .. Xs + Dim - 1)));
            if Draw.Kind /= Success then
               Failure := Draw.Failure;
               return;
            end if;
            Values (Y) := Draw.Value;
         end loop;
      end;
      Sm.Mc_Summary (Values, P, Result, Failure);
   end Monte_Carlo_Fixed_Correlated;

   function Compensated_Sum (Items : Real_Array) return Real;
   function Compensated_Sum (Items : Real_Array) return Real is
      Total, Correction, Next_Sum : Real := 0.0;
   begin
      for V of Items loop
         Next_Sum := Total + V;
         Correction :=
           Correction
           + (if abs Total >= abs V
              then (Total - Next_Sum) + V
              else (V - Next_Sum) + Total);
         Total := Next_Sum;
      end loop;
      return Total + Correction;
   end Compensated_Sum;

   --  Tolerance 0.5 * 10^(e - digits + 1); zero for zero spread.
   function Tolerance
     (Values : Real_Array; Digits_Count : Natural) return Real_Result;
   function Tolerance
     (Values : Real_Array; Digits_Count : Natural) return Real_Result
   is
      Count   : constant Real := Real (Values'Length);
      Mean    : Real_Result;
      Squares : Real_Array (Values'Range);
      U       : Real_Result;
      E       : Integer := 0;
      Ten     : constant Long_Float := 10.0;
   begin
      Mean := R_Of.Value_Of (Compensated_Sum (Values) / Count);
      if Mean.Kind /= Success then
         return Mean;
      end if;
      for I in Values'Range loop
         Squares (I) :=
           (Values (I) - Mean.Value) * (Values (I) - Mean.Value);
      end loop;
      U :=
        R_Of.Value_Of (H.Sqrt (Compensated_Sum (Squares) / (Count - 1.0)));
      if U.Kind /= Success or else U.Value <= 0.0 then
         return (if U.Kind /= Success then U else R_Of.Success_Of (0.0));
      end if;
      while Ten**E > Long_Float (U.Value) loop
         E := E - 1;
      end loop;
      while Ten**(E + 1) <= Long_Float (U.Value) loop
         E := E + 1;
      end loop;
      return R_Of.Success_Of (Real (0.5 * Ten**(E - Digits_Count + 1)));
   end Tolerance;

   procedure Monte_Carlo_Adaptive
     (Model              :
        not null access function (X : N.Real_Array) return N.Real;
      Inputs             : Distribution_Array;
      Next               :
        not null access function return Interfaces.Unsigned_64;
      P                  : N.Real;
      Significant_Digits : Natural;
      X                  : in out N.Real_Array;
      Values             : in out N.Real_Array;
      Result             : out N.Mc_Result;
      Failure            : out Ricemath_Gum.Error)
   is
      Full           : constant Ricemath_Gum.Error :=
        No_Convergence_Error ("buffer cannot hold another complete batch");
      Valid          : constant Real_Result :=
        Check (Inputs'Length, X'Length, P);
      M              : Long_Long_Integer := 10_000;
      Means, Squares : Real_Array (0 .. 3) := [others => 0.0];
      H_Count, Stop  : Natural := 0;
      Summary        : Mc_Summary;
      Delta_Tol      : Real_Result;
      Stats          : Real_Array (0 .. 3);
      Divisor, D     : Real;
   begin
      Result :=
        (Summary             => (others => 0.0),
         Trials              => 0,
         Batches             => 0,
         Numerical_Tolerance => 0.0);
      if Valid.Kind /= Success then
         Failure := Valid.Failure;
         return;
      elsif Significant_Digits not in 1 .. 15 then
         Failure := Invalid ("significant_digits", "must be from 1 to 15");
         return;
      end if;
      while Real (M) * (1.0 - P) < 100.0 loop
         M := M + 10_000;
         if M > 2**32 - 1 or else M > Long_Long_Integer (Values'Length)
         then
            Failure := Full;
            return;
         end if;
      end loop;
      loop
         if Long_Long_Integer (Stop) + M
           > Long_Long_Integer (Values'Length)
         then
            Failure := Full;
            return;
         end if;
         declare
            Last  : constant Natural :=
              Values'First + Stop + Natural (M) - 1;
            Batch : Real_Array renames
              Values (Values'First + Stop .. Last);
         begin
            Run_Trials (Model, Inputs, Next, X, Batch, Failure);
            if Failure.Kind /= Success then
               return;
            end if;
            Sm.Mc_Summary (Batch, P, Summary, Failure);
            if Failure.Kind /= Success then
               return;
            end if;
            Stop := Stop + Natural (M);
         end;
         H_Count := H_Count + 1;
         Stats :=
           [Summary.Mean,
            Summary.Standard_Uncertainty,
            Summary.Symmetric_Low,
            Summary.Symmetric_High];
         for I in 0 .. 3 loop
            D := Stats (I) - Means (I);
            Means (I) := Means (I) + D / Real (H_Count);
            Squares (I) := Squares (I) + D * (Stats (I) - Means (I));
         end loop;
         if H_Count >= 2 then
            Delta_Tol :=
              Tolerance
                (Values (Values'First .. Values'First + Stop - 1),
                 Significant_Digits);
            if Delta_Tol.Kind /= Success then
               Failure := Delta_Tol.Failure;
               return;
            end if;
            Divisor := Real (H_Count - 1) * Real (H_Count);
            if (for all I in 0 .. 3 =>
                  2.0 * H.Sqrt (Squares (I) / Divisor) <= Delta_Tol.Value)
            then
               Sm.Mc_Summary
                 (Values (Values'First .. Values'First + Stop - 1),
                  P,
                  Summary,
                  Failure);
               if Failure.Kind = Success then
                  Result := (Summary, Stop, H_Count, Delta_Tol.Value);
               end if;
               return;
            end if;
         end if;
      end loop;
   end Monte_Carlo_Adaptive;
end Ricemath_Gum.Monte_Carlo;
