with AUnit;
with AUnit.Test_Cases;

package Test_Fixture is
   --  Tests of the fixture reader, the replay helper and the float helpers.

   type Fixture_Tests is new AUnit.Test_Cases.Test_Case with null record;

   overriding procedure Register_Tests (T : in out Fixture_Tests);

   overriding function Name (T : Fixture_Tests) return AUnit.Message_String;
end Test_Fixture;
