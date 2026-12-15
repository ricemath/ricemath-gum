with AUnit.Test_Fixtures;

--  Replay and ports of the tests of monte_carlo, welch and budget.

package Engine_Tests
  with SPARK_Mode => Off
is
   --  Test code with float arithmetic is outside SPARK proof.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Check (Object : in out Fixture);
end Engine_Tests;
