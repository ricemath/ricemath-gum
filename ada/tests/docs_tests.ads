with AUnit.Test_Fixtures;

--  Keeps docs/ada.md equal to the example and to the public functions.

package Docs_Tests is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Check_Example (Object : in out Fixture);
   procedure Check_Functions (Object : in out Fixture);
   procedure Check_Alire (Object : in out Fixture);
end Docs_Tests;
