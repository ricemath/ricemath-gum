with AUnit.Test_Fixtures;

package Foundation_Tests
  with SPARK_Mode => Off
is
   --  AUnit owns the test fixture and assertions.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Errors (Test : in out Fixture);
   procedure Constants (Test : in out Fixture);
end Foundation_Tests;
