with AUnit.Test_Fixtures;

--  Replay and ports of the tests of student_t and coverage.

package Coverage_Tests is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Check (Object : in out Fixture);
end Coverage_Tests;
