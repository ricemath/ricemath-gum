with AUnit.Test_Fixtures;

package Combine_Tests is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Check_Replay (Object : in out Fixture);
   procedure Check_Matrices (Object : in out Fixture);
   procedure Check_Properties (Object : in out Fixture);
end Combine_Tests;
