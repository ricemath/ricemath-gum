with AUnit.Test_Fixtures;

--  Replay and ports of the tests of summary.

package Summary_Tests is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Check (Object : in out Fixture);
end Summary_Tests;
