with AUnit;
with AUnit.Test_Cases;

package Test_Docs is
   --  Tests of docs/ada.md: the example equals the document, every public
   --  function has a section, and ada/alire.toml has the fields of the index.

   type Docs_Tests is new AUnit.Test_Cases.Test_Case with null record;

   overriding procedure Register_Tests (T : in out Docs_Tests);

   overriding function Name (T : Docs_Tests) return AUnit.Message_String;
end Test_Docs;
