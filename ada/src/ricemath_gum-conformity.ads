--  Float arithmetic and special values are outside SPARK proof.

with Ricemath_Gum.Typed_Results;

--  Conformity decisions from a measured value Y with standard
--  uncertainty U against the tolerance limits Lower and Upper. All values
--  have the unit of the measurand; probabilities and indices have no unit.
--  An absent limit is -Infinity (Lower) or +Infinity (Upper). Nu =
--  Infinity is the normal distribution. Same functions as the Rust module
--  conformity.

generic
   with package N is new Ricemath_Gum.Numerics (<>);
package Ricemath_Gum.Conformity with SPARK_Mode => Off is
   type Limits is record
      Lower, Upper : N.Real;
   end record;
   package Limit_Results is new Ricemath_Gum.Typed_Results (N, Limits);

   type Decision_Kind is (Accept_Item, Reject_Item);
   type Rule_Kind is (Simple_Acceptance, Guard_Band, Min_Probability);
   --  Value is the guard band w, or the minimum probability; it is not
   --  used by Simple_Acceptance.
   type Decision_Rule is record
      Kind  : Rule_Kind := Simple_Acceptance;
      Value : N.Real := 0.0;
   end record;
   type Decision_Value is record
      Decision    : Decision_Kind;
      Probability : N.Real;
   end record;
   package Decision_Results is new
     Ricemath_Gum.Typed_Results (N, Decision_Value);

   --  P = F ((Upper - Y) / U) - F ((Lower - Y) / U), F the Student t
   --  distribution function with Nu degrees of freedom. Errors in order:
   --  Invalid_Input "y" (not finite), "u" (not finite or not above 0),
   --  "nu" (NaN or not above 0), "lower" (NaN, or Lower >= Upper).
   function Conformity_Probability
     (Y, U, Nu, Lower, Upper : N.Real) return N.Real_Result;

   --  The probability outside the tolerance, from the two tails. Errors:
   --  as Conformity_Probability.
   function Nonconformance_Probability
     (Y, U, Nu, Lower, Upper : N.Real) return N.Real_Result;

   --  The interval of measured values with a normal conformity
   --  probability of at least Min_Probability (in 0 .. 1, not
   --  inclusive). Errors: Invalid_Input "lower", "u",
   --  "min_probability"; No_Value when no value reaches the probability.
   function Acceptance_Limits
     (Lower, Upper, U, Min_Probability : N.Real)
      return Limit_Results.Result;

   --  W = Multiplier * Expanded_Uncertainty. Errors: Invalid_Input
   --  "expanded_uncertainty" (not finite, negative), "multiplier" (not
   --  finite).
   function Guard_Band_Simple
     (Expanded_Uncertainty, Multiplier : N.Real) return N.Real_Result;

   --  (Lower + W, Upper - W). Errors: Invalid_Input "lower", "w" (not
   --  finite, or no acceptance interval is left).
   function Acceptance_Limits_Guarded
     (Lower, Upper, W : N.Real) return Limit_Results.Result;

   --  Accept or reject by Rule, with the normal conformity probability.
   --  Errors: those of Conformity_Probability, then Invalid_Input "w"
   --  (not finite) or "p" (not in 0 .. 1, not inclusive).
   function Decision
     (Y, U, Lower, Upper : N.Real; Rule : Decision_Rule)
      return Decision_Results.Result;

   --  (Upper - Lower) / (4 U). Errors: Invalid_Input "lower" (limits not
   --  finite or not ordered), "u".
   function Measurement_Capability_Index
     (Lower, Upper, U : N.Real) return N.Real_Result;

   --  (Upper - Lower) / (2 U_Expanded). Errors: Invalid_Input "lower",
   --  "expanded_uncertainty".
   function Test_Uncertainty_Ratio
     (Lower, Upper, Expanded_Uncertainty : N.Real) return N.Real_Result;

   --  The probability that an accepted item is out of tolerance, for the
   --  prior N (Y0, U0^2) and the measurement uncertainty U_M. Errors:
   --  Invalid_Input "y0", "u0", "lower", "a_lower", "u_m"; No_Value when
   --  the integral needs more than two million panels.
   function Consumer_Risk
     (Y0, U0, Lower, Upper, A_Lower, A_Upper, U_M : N.Real)
      return N.Real_Result;

   --  The probability that a conforming item is rejected. Errors: as
   --  Consumer_Risk.
   function Producer_Risk
     (Y0, U0, Lower, Upper, A_Lower, A_Upper, U_M : N.Real)
      return N.Real_Result;
end Ricemath_Gum.Conformity;
