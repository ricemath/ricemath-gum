with Ricemath_Gum.Float_Helpers;

package body Ricemath_Gum.Combine is
   use N;
   package H is new Ricemath_Gum.Float_Helpers (Real);

   type Diagonal_Rule is (Is_One, Non_Negative, Any);

   function Check_All_Finite
     (Name : String; S : Real_Array) return Real_Result;
   function Check_C_U (C, U : Real_Array) return Real_Result;
   function Check_Matrix
     (Name   : String;
      M      : Real_Array;
      Dim    : Natural;
      Rule   : Diagonal_Rule;
      Reason : String) return Real_Result;
   function Quadratic_Form
     (W   : not null access function (I : Natural) return Real;
      E   : not null access function (I, J : Natural) return Real;
      Dim : Natural) return Real_Result;
   function Max_Abs (S : Real_Array) return Real;
   function Covariance_Product
     (Factors : Real_Array) return Real_Result;
   function Row_Sum
     (C, V       : Real_Array;
      Row_I      : Natural;
      Row_J      : Natural;
      Dim        : Natural;
      Mi, Mj, Mv : Real) return Real_Result;

   function Ok return Real_Result
   is (Kind          => Success,
       Name_Length   => 0,
       Reason_Length => 0,
       Value         => 0.0);

   function Fail (Name, Reason : String) return Real_Result
   is (Kind          => Invalid_Input,
       Name_Length   => Name'Length,
       Reason_Length => Reason'Length,
       Failure       => Invalid (Name, Reason));

   function No_Value_Failure (Reason : String) return Real_Result
   is (Kind          => No_Value,
       Name_Length   => 0,
       Reason_Length => Reason'Length,
       Failure       => No_Value_Error (Reason));

   function Success_Of (X : Real) return Real_Result
   is (Kind          => Success,
       Name_Length   => 0,
       Reason_Length => 0,
       Value         => X);

   --  The result must be a finite value of the type.
   function Value_Of (X : Real) return Real_Result
   is (if H.Is_Finite (X)
       then Success_Of (X)
       else
         No_Value_Failure
           ("the result is not a finite value of the type"));

   function Check_Not_Empty
     (Name : String; S : Real_Array) return Real_Result
   is (if S'Length = 0
       then Fail (Name, "must hold at least one value")
       else Ok);

   function Check_All_Finite
     (Name : String; S : Real_Array) return Real_Result is
   begin
      for X of S loop
         if not H.Is_Finite (X) then
            return Fail (Name, "each value must be finite");
         end if;
      end loop;
      return Ok;
   end Check_All_Finite;

   function Check_Len
     (Name : String; S : Real_Array; Len : Natural) return Real_Result
   is (if S'Length = Len then Ok else Fail (Name, "has the wrong length"));

   function Check_C_U (C, U : Real_Array) return Real_Result is
      Check : Real_Result := Check_Not_Empty ("c", C);
   begin
      if Check.Kind = Success then
         Check := Check_All_Finite ("c", C);
      end if;
      if Check.Kind = Success then
         Check := Check_Len ("u", U, C'Length);
      end if;
      if Check.Kind /= Success then
         return Check;
      end if;
      for X of U loop
         if not (H.Is_Finite (X) and then X >= 0.0) then
            return
              Fail ("u", "each value must be finite and at least 0");
         end if;
      end loop;
      return Ok;
   end Check_C_U;

   --  The matrix is Dim x Dim, finite, symmetric, with a diagonal that
   --  Rule accepts.
   function Check_Matrix
     (Name   : String;
      M      : Real_Array;
      Dim    : Natural;
      Rule   : Diagonal_Rule;
      Reason : String) return Real_Result
   is
      Check : Real_Result;
      First : constant Integer := M'First;
   begin
      if Dim > 0 and then Dim > Natural'Last / Dim then
         return Fail (Name, "the matrix is too large");
      end if;
      Check := Check_Len (Name, M, Dim * Dim);
      if Check.Kind = Success then
         Check := Check_All_Finite (Name, M);
      end if;
      if Check.Kind /= Success then
         return Check;
      end if;
      for I in 0 .. Dim - 1 loop
         declare
            D       : constant Real := M (First + I * Dim + I);
            Allowed : constant Boolean :=
              (case Rule is
                 when Is_One       => D = 1.0,
                 when Non_Negative => D >= 0.0,
                 when Any          => True);
         begin
            if not Allowed then
               return Fail (Name, Reason);
            end if;
         end;
         for J in I + 1 .. Dim - 1 loop
            if M (First + J * Dim + I) /= M (First + I * Dim + J) then
               return Fail (Name, "the matrix must be symmetric");
            end if;
         end loop;
      end loop;
      return Ok;
   end Check_Matrix;

   --  s = sum_i sum_(j >= i) g_ij, g_ij = (w_i w_j) e_ij, doubled for
   --  j > i. A negative s with |s| <= n^2 eps sum |g_ij| is 0
   --  (rounding); a larger negative s is No_Value.
   function Quadratic_Form
     (W   : not null access function (I : Natural) return Real;
      E   : not null access function (I, J : Natural) return Real;
      Dim : Natural) return Real_Result
   is
      S, A : Real := 0.0;
      G    : Real;
      Nn   : Real;
   begin
      for I in 0 .. Dim - 1 loop
         declare
            Wi : constant Real := W (I);
         begin
            for J in I .. Dim - 1 loop
               G := (Wi * W (J)) * E (I, J);
               if J > I then
                  G := 2.0 * G;
               end if;
               S := S + G;
               A := A + H.Absolute (G);
            end loop;
         end;
      end loop;
      if S >= 0.0 then
         return Success_Of (S);
      end if;
      Nn := Real (Dim);
      if -S <= Nn * Nn * Epsilon * A then
         return Success_Of (0.0);
      end if;
      return
        No_Value_Failure
          ("the matrix gives a negative variance "
           & "(it is not positive semidefinite)");
   end Quadratic_Form;

   function Max_Abs (S : Real_Array) return Real is
      M : Real := 0.0;
   begin
      for X of S loop
         M := H.Maximum (M, H.Absolute (X));
      end loop;
      return M;
   end Max_Abs;

   function Combined_Standard_Uncertainty
     (C, U : Real_Array) return Real_Result
   is
      Check : constant Real_Result := Check_C_U (C, U);
      M, S  : Real := 0.0;
      T     : Real;
      Shift : constant Integer := U'First - C'First;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      for I in C'Range loop
         M := H.Maximum (M, H.Absolute (C (I)) * U (I + Shift));
      end loop;
      declare
         Finite : constant Real_Result := Value_Of (M);
      begin
         if Finite.Kind /= Success then
            return Finite;
         elsif M <= 0.0 then
            return Success_Of (0.0);
         end if;
      end;
      for I in C'Range loop
         T := (H.Absolute (C (I)) * U (I + Shift)) / M;
         S := S + T * T;
      end loop;
      return Value_Of (M * H.Sqrt (S));
   end Combined_Standard_Uncertainty;

   function Combined_Standard_Uncertainty_Correlated
     (C, U, R : Real_Array) return Real_Result
   is
      Dim   : constant Natural := C'Length;
      Check : Real_Result := Check_C_U (C, U);
      M     : Real := 0.0;

      function T (I : Natural) return Real
      is (C (C'First + I) * U (U'First + I));
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      Check :=
        Check_Matrix
          ("r", R, Dim, Is_One, "each diagonal entry must be 1");
      if Check.Kind /= Success then
         return Check;
      end if;
      for X of R loop
         if not (H.Absolute (X) <= 1.0) then
            return
              Fail ("r", "each entry must be at least -1 and at most 1");
         end if;
      end loop;
      for I in 0 .. Dim - 1 loop
         M := H.Maximum (M, H.Absolute (T (I)));
      end loop;
      Check := Value_Of (M);
      if Check.Kind /= Success then
         return Check;
      elsif M <= 0.0 then
         return Success_Of (0.0);
      end if;
      declare
         function W (I : Natural) return Real
         is (T (I) / M);
         function E (I, J : Natural) return Real
         is (R (R'First + I * Dim + J));
         S : constant Real_Result :=
           Quadratic_Form (W'Access, E'Access, Dim);
      begin
         if S.Kind /= Success then
            return S;
         end if;
         return Value_Of (M * H.Sqrt (S.Value));
      end;
   end Combined_Standard_Uncertainty_Correlated;

   function Combined_Standard_Uncertainty_Covariance
     (C, V : Real_Array) return Real_Result
   is
      Dim    : constant Natural := C'Length;
      Check  : Real_Result := Check_Not_Empty ("c", C);
      MC, MV : Real;
   begin
      if Check.Kind = Success then
         Check := Check_All_Finite ("c", C);
      end if;
      if Check.Kind = Success then
         Check :=
           Check_Matrix
             ("v",
              V,
              Dim,
              Non_Negative,
              "each diagonal entry must be at least 0");
      end if;
      if Check.Kind /= Success then
         return Check;
      end if;
      MC := Max_Abs (C);
      MV := Max_Abs (V);
      if MC <= 0.0 or else MV <= 0.0 then
         return Success_Of (0.0);
      end if;
      declare
         function W (I : Natural) return Real
         is (C (C'First + I) / MC);
         function E (I, J : Natural) return Real
         is (V (V'First + I * Dim + J) / MV);
         S : constant Real_Result :=
           Quadratic_Form (W'Access, E'Access, Dim);
      begin
         if S.Kind /= Success then
            return S;
         end if;
         return Value_Of (MC * (H.Sqrt (MV) * H.Sqrt (S.Value)));
      end;
   end Combined_Standard_Uncertainty_Covariance;

   --  The product of four finite factors, without overflow of the
   --  partial products: mantissas multiply, exponents add.
   function Covariance_Product
     (Factors : Real_Array) return Real_Result
   is
      Mantissa : Long_Float := 1.0;
      Exponent : Integer := 0;
      Scaled   : Long_Float;
   begin
      for F of Factors loop
         Mantissa := Mantissa * Long_Float'Fraction (Long_Float (F));
         Exponent := Exponent + Long_Float'Exponent (Long_Float (F));
      end loop;
      Exponent := Integer'Max (-5000, Integer'Min (5000, Exponent));
      Scaled := Long_Float'Scaling (Mantissa, Exponent);
      if abs Scaled > Long_Float (Real'Last) then
         return Value_Of (if Scaled > 0.0 then Infinity else -Infinity);
      end if;
      return Value_Of (Real (Scaled));
   end Covariance_Product;

   --  The scaled quadratic form of rows I and J of C against V.
   function Row_Sum
     (C, V       : Real_Array;
      Row_I      : Natural;
      Row_J      : Natural;
      Dim        : Natural;
      Mi, Mj, Mv : Real) return Real_Result
   is
      function Ci (P : Natural) return Real
      is (C (C'First + Row_I * Dim + P));
      function Cj (Q : Natural) return Real
      is (C (C'First + Row_J * Dim + Q));
      function E (P, Q : Natural) return Real
      is (V (V'First + P * Dim + Q) / Mv);
      function W (P : Natural) return Real
      is (Ci (P) / Mi);
      S, Inner : Real := 0.0;
   begin
      if not (Mi > 0.0 and then Mj > 0.0 and then Mv > 0.0) then
         return Success_Of (0.0);
      elsif Row_I = Row_J then
         return Quadratic_Form (W'Access, E'Access, Dim);
      end if;
      for P in 0 .. Dim - 1 loop
         Inner := 0.0;
         for Q in 0 .. Dim - 1 loop
            Inner := Inner + E (P, Q) * (Cj (Q) / Mj);
         end loop;
         S := S + (Ci (P) / Mi) * Inner;
      end loop;
      return Success_Of (S);
   end Row_Sum;

   function Row_Max (C : Real_Array; Row, Dim : Natural) return Real
   is (Max_Abs (C (C'First + Row * Dim .. C'First + Row * Dim + Dim - 1)));

   procedure Output_Covariance
     (C       : Real_Array;
      M       : Natural;
      V       : Real_Array;
      Output  : in out Real_Array;
      Failure : out Ricemath_Gum.Error)
   is
      Check : Real_Result := Ok;
      Dim   : Natural := 0;
      Mv    : Real;
   begin
      Failure := (Kind => Success, others => <>);
      if M = 0 then
         Check := Fail ("m", "must be at least 1");
      else
         Check := Check_Not_Empty ("c", C);
      end if;
      if Check.Kind = Success and then C'Length mod M /= 0 then
         Check := Fail ("c", "must have m complete rows");
      end if;
      if Check.Kind = Success then
         Check := Check_All_Finite ("c", C);
      end if;
      if Check.Kind = Success then
         Dim := C'Length / M;
         Check :=
           Check_Matrix
             ("v", V, Dim, Non_Negative, "diagonal must be nonnegative");
      end if;
      if Check.Kind = Success then
         if M > Natural'Last / M then
            Check := Fail ("out", "matrix too large");
         else
            Check := Check_Len ("out", Output, M * M);
         end if;
      end if;
      if Check.Kind /= Success then
         Failure := Check.Failure;
         return;
      end if;
      Mv := Max_Abs (V);
      for I in 0 .. M - 1 loop
         for J in I .. M - 1 loop
            declare
               Mi : constant Real := Row_Max (C, I, Dim);
               Mj : constant Real := Row_Max (C, J, Dim);
               S  : constant Real_Result :=
                 Row_Sum (C, V, I, J, Dim, Mi, Mj, Mv);
            begin
               Check :=
                 (if S.Kind = Success
                  then Covariance_Product ([S.Value, Mi, Mj, Mv])
                  else S);
               if Check.Kind /= Success then
                  Failure := Check.Failure;
                  return;
               end if;
               Output (Output'First + I * M + J) := Check.Value;
               Output (Output'First + J * M + I) := Check.Value;
            end;
         end loop;
      end loop;
   end Output_Covariance;

   procedure Output_Correlation
     (U_Y     : Real_Array;
      M       : Natural;
      Output  : in out Real_Array;
      Failure : out Ricemath_Gum.Error)
   is
      Check : Real_Result := Ok;
      First : constant Integer := U_Y'First;
   begin
      Failure := (Kind => Success, others => <>);
      if M = 0 then
         Check := Fail ("m", "must be at least 1");
      else
         Check :=
           Check_Matrix ("u_y", U_Y, M, Any, "finite diagonal required");
      end if;
      if Check.Kind = Success then
         Check := Check_Len ("out", Output, U_Y'Length);
      end if;
      if Check.Kind = Success then
         for I in 0 .. M - 1 loop
            if U_Y (First + I * M + I) <= 0.0 then
               Check :=
                 No_Value_Failure
                   ("correlation requires positive variances");
            end if;
         end loop;
      end if;
      if Check.Kind /= Success then
         Failure := Check.Failure;
         return;
      end if;
      for I in 0 .. M - 1 loop
         declare
            Si : constant Real := H.Sqrt (U_Y (First + I * M + I));
         begin
            for J in I .. M - 1 loop
               declare
                  Sj    : constant Real := H.Sqrt (U_Y (First + J * M + J));
                  Entry_Value : constant Real_Result :=
                    (if I = J
                     then Success_Of (1.0)
                     else
                       Value_Of
                         ((U_Y (First + I * M + J) / H.Maximum (Si, Sj))
                          / H.Minimum (Si, Sj)));
               begin
                  if Entry_Value.Kind /= Success then
                     Failure := Entry_Value.Failure;
                     return;
                  end if;
                  Output (Output'First + I * M + J) := Entry_Value.Value;
                  Output (Output'First + J * M + I) := Entry_Value.Value;
               end;
            end loop;
         end;
      end loop;
   end Output_Correlation;
end Ricemath_Gum.Combine;
