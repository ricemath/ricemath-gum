with AUnit.Test_Fixtures;

--  Replay of tests/data/conformity.tsv and tests/data/comparison.tsv, and
--  invalid inputs, for the conformity and comparison packages.

package Comparison_Tests is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Check (Object : in out Fixture);
end Comparison_Tests;
