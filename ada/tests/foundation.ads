with AUnit.Test_Fixtures;

package Foundation is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Check_Version (Object : in out Fixture);
   procedure Check_Errors (Object : in out Fixture);
   procedure Check_Numerics (Object : in out Fixture);
end Foundation;
