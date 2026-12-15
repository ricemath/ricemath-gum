with Ada.Numerics.Generic_Elementary_Functions;

package body Plain_Models is
   use N;
   package H is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Eval (Name : String; X : Real_Array) return Real is
      A : constant Natural := X'First;
   begin
      if Name = "linear" then
         return X (A) + 2.0 * X (A + 1) - 3.0 * X (A + 2);
      elsif Name = "product" then
         return X (A) * X (A + 1) / X (A + 2);
      elsif Name = "power" then
         return
           H."**" (abs X (A), 2.0)
           * H.Sqrt (X (A + 1))
           / Real'Copy_Sign (H."**" (abs X (A + 2), 3.0), X (A + 2));
      elsif Name = "decay" then
         return X (A) * H.Exp (-(X (A + 1) * X (A + 2)));
      elsif Name = "trig" then
         return X (A) * H.Sin (X (A + 1)) + H.Cos (X (A) * X (A + 1));
      elsif Name = "log_ratio" then
         return X (A + 2) * H.Log (X (A) / X (A + 1));
      elsif Name = "gauge" then
         return
           (X (A) * (1.0 + X (A + 1) * X (A + 2)) + X (A + 3))
           / (1.0 + X (A + 4) * X (A + 2));
      elsif Name = "product2" then
         return X (A) * X (A + 1);
      elsif Name = "square" then
         return X (A) * X (A);
      elsif Name = "first" then
         return X (A);
      end if;
      raise Constraint_Error with "unknown test model " & Name;
   end Eval;
end Plain_Models;
