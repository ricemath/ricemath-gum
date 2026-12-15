with AUnit.Test_Fixtures;

package Combine_Tests is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Check_Replay (Object : in out Fixture);
   procedure Check_Small_Cases (Object : in out Fixture);
   procedure Check_Errors (Object : in out Fixture);
   procedure Check_Outputs (Object : in out Fixture);
end Combine_Tests;
