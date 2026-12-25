with AUnit;
with AUnit.Test_Cases;

package Test_Products_Unfold is
   --  Tests of the Ada ports of src/products.rs and src/unfold.rs: the
   --  replay of the fixture rows in Long_Float (f64) and Float (f32), and
   --  ports of the Rust tests of the two modules.

   type Products_Unfold_Tests is new AUnit.Test_Cases.Test_Case
     with null record;

   overriding procedure Register_Tests (T : in out Products_Unfold_Tests);

   overriding function Name (T : Products_Unfold_Tests)
      return AUnit.Message_String;
end Test_Products_Unfold;
