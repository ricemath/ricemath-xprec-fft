with AUnit;
with AUnit.Test_Cases;

package Test_Turn_Fourier is
   --  Tests of the Ada ports of src/turn.rs and src/fourier.rs: the replay
   --  of the fixture rows in Long_Float (f64) and Float (f32), and ports of
   --  the Rust tests of the two modules.

   type Turn_Fourier_Tests is new AUnit.Test_Cases.Test_Case with null record;

   overriding procedure Register_Tests (T : in out Turn_Fourier_Tests);

   overriding function Name (T : Turn_Fourier_Tests)
      return AUnit.Message_String;
end Test_Turn_Fourier;
