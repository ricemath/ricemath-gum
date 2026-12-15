with AUnit.Test_Fixtures;

package Fixture_Tests is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Check_Reader (Object : in out Fixture);
   procedure Check_Helpers (Object : in out Fixture);
   procedure Check_Replay (Object : in out Fixture);
end Fixture_Tests;
