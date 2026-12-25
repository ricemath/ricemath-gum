--  Float arithmetic and special values are outside SPARK proof.

with Ricemath_Gum.Typed_Results;

--  Laboratory comparison scores, degrees of equivalence and consensus
--  values. Same functions as the Rust module comparison. Values and
--  uncertainties have one unit; scores have no unit.

generic
   with package N is new Ricemath_Gum.Numerics (<>);
package Ricemath_Gum.Comparison with SPARK_Mode => Off is
   En_Limit            : constant := 1.0;
   Score_Warning_Limit : constant := 2.0;
   Score_Action_Limit  : constant := 3.0;

   type Score_Kind is (En, Zeta, Z, Z_Prime);
   type Score_Class is (Satisfactory, Questionable, Unsatisfactory);

   --  D, its standard uncertainty and 2 u (D).
   type Equivalence is record
      D, U, Expanded : N.Real;
   end record;
   --  The mean, its standard uncertainty and tau squared.
   type Consensus is record
      Mean, U, Tau2 : N.Real;
   end record;
   --  Chi squared, the degrees of freedom and the upper-tail probability.
   type Chi_Square is record
      Chi2 : N.Real;
      Dof  : Natural;
      P    : N.Real;
   end record;

   package Class_Results is new
     Ricemath_Gum.Typed_Results (N, Score_Class);
   package Equivalence_Results is new
     Ricemath_Gum.Typed_Results (N, Equivalence);
   package Consensus_Results is new
     Ricemath_Gum.Typed_Results (N, Consensus);
   package Chi_Square_Results is new
     Ricemath_Gum.Typed_Results (N, Chi_Square);

   --  (X - X_Ref) / sqrt (U_X^2 + U_Ref^2) from expanded uncertainties.
   --  Errors: Invalid_Input "x", "expanded_u_x", "x_ref",
   --  "expanded_u_ref" (an uncertainty is not finite or is negative);
   --  No_Value when the denominator is 0.
   function En_Number
     (X, Expanded_U_X, X_Ref, Expanded_U_Ref : N.Real)
      return N.Real_Result;

   --  The same from standard uncertainties. Errors: as En_Number, with
   --  the names "u_x" and "u_ref".
   function Zeta_Score
     (X, U_X, X_Ref, U_Ref : N.Real) return N.Real_Result;

   --  (X - Assigned) / Sigma_Pt. Errors: Invalid_Input "x", "assigned",
   --  "sigma_pt" (not finite or not above 0).
   function Z_Score (X, Assigned, Sigma_Pt : N.Real) return N.Real_Result;

   --  (X - Assigned) / sqrt (Sigma_Pt^2 + U_Assigned^2). Errors: as
   --  Z_Score, then "u_assigned".
   function Z_Prime_Score
     (X, Assigned, Sigma_Pt, U_Assigned : N.Real) return N.Real_Result;

   --  Satisfactory up to the first limit, Questionable up to the second,
   --  else Unsatisfactory. Error: Invalid_Input "score" (not finite).
   function Classify_Score
     (Score : N.Real; Kind : Score_Kind) return Class_Results.Result;

   --  D = X - X_Ref, u (D) with the covariance of both, and 2 u (D).
   --  Errors: Invalid_Input "x", "u_x", "x_ref", "u_ref", "covariance";
   --  No_Value when the variance is negative.
   function Degree_Of_Equivalence
     (X, U_X, X_Ref, U_Ref, Covariance : N.Real)
      return Equivalence_Results.Result;

   --  The same with covariance 0.
   function Pairwise_Degree_Of_Equivalence
     (X_I, U_I, X_J, U_J : N.Real) return Equivalence_Results.Result;

   --  The degree of equivalence of Values (I) to the weighted mean of all
   --  values; I counts from 0. Errors: Invalid_Input "values" (fewer than
   --  two, not finite), "uncertainties", "i"; No_Value when the variance
   --  is not positive.
   function Degree_Of_Equivalence_To_Weighted_Mean
     (Values, Uncertainties : N.Real_Array; I : Natural)
      return Equivalence_Results.Result;

   --  Chi squared of the values around their weighted mean. Errors:
   --  Invalid_Input "values", "uncertainties".
   function Consistency_Chi_Square
     (Values, Uncertainties : N.Real_Array)
      return Chi_Square_Results.Result;

   --  The DerSimonian-Laird random-effects mean. Errors: as
   --  Consistency_Chi_Square.
   function Consensus_Dersimonian_Laird
     (Values, Uncertainties : N.Real_Array)
      return Consensus_Results.Result;

   --  The Mandel-Paule mean. Errors: as Consistency_Chi_Square;
   --  No_Convergence when no root is bracketed.
   function Consensus_Mandel_Paule
     (Values, Uncertainties : N.Real_Array)
      return Consensus_Results.Result;
end Ricemath_Gum.Comparison;
