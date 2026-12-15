with AUnit.Test_Fixtures;

--  Test parsing and float arithmetic are outside SPARK proof.

package Combine_More_Tests
  with SPARK_Mode => Off
is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Check_Matrices (Object : in out Fixture);
   procedure Check_Properties (Object : in out Fixture);
end Combine_More_Tests;
