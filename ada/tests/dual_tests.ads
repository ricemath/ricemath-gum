with AUnit.Test_Fixtures;
--  Float arithmetic in tests is outside SPARK proof.

package Dual_Tests
  with SPARK_Mode => Off
is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Check (Object : in out Fixture);
end Dual_Tests;
