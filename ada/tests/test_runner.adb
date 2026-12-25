with AUnit;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ricemath_Xprec_Fft; use Ricemath_Xprec_Fft;
with Ricemath_Xprec_Fft.Types;
with Test_Docs;
with Test_Fixture;
with Test_Products_Unfold;
with Test_Turn_Fourier;

procedure Test_Runner is
   use AUnit.Assertions;
   package Reg renames AUnit.Test_Cases.Registration;

   package F is new Ricemath_Xprec_Fft.Types (Float);
   package L is new Ricemath_Xprec_Fft.Types (Long_Float);

   Cargo_Version : constant String := "0.1.0";
   --  The version of Cargo.toml.

   function Equal (A, B : String) return Boolean is (A = B);

   type Basics is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Basics);
   overriding function Name (T : Basics) return AUnit.Message_String
   is (AUnit.Format ("Basics"));

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Equal (Cargo_Version, Version), "Version equals Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Message ((Kind => Invalid_Input,
                        Input_Name => To_Text ("x"),
                        Input_Reason => To_Text ("must be finite")))
              = "x: must be finite", "invalid input");
      Assert (Message ((Kind => Length, Length_Name => To_Text ("re"),
                        Expected => 8, Found => 3))
              = "re: length 3, expected 8", "length");
      Assert (Message ((Kind => Overflow, Function_Name => To_Text ("fft")))
              = "fft: the value does not fit", "overflow");
      Assert (Message ((Kind => Write)) = "the writer reported an error",
              "write");
   end Test_Texts;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (F.Zero.Hi = 0.0 and F.Zero.Lo = 0.0, "Float ZERO");
      Assert (F.One.Hi = 1.0 and F.One.Lo = 0.0, "Float ONE");
      Assert (L.Zero.Hi = 0.0 and L.Zero.Lo = 0.0, "Long_Float ZERO");
      Assert (L.One.Hi = 1.0 and L.One.Lo = 0.0, "Long_Float ONE");
   end Test_Constants;

   overriding procedure Register_Tests (T : in out Basics) is
   begin
      Reg.Register_Routine (T, Test_Version'Unrestricted_Access, "Version");
      Reg.Register_Routine (T, Test_Texts'Unrestricted_Access, "Error texts");
      Reg.Register_Routine (T, Test_Constants'Unrestricted_Access, "Constants");
   end Register_Tests;

   Case_1 : aliased Basics;
   Case_2 : aliased Test_Fixture.Fixture_Tests;
   Case_3 : aliased Test_Turn_Fourier.Turn_Fourier_Tests;
   Case_4 : aliased Test_Products_Unfold.Products_Unfold_Tests;
   Case_5 : aliased Test_Docs.Docs_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Case_1'Unrestricted_Access);
      S.Add_Test (Case_2'Unrestricted_Access);
      S.Add_Test (Case_3'Unrestricted_Access);
      S.Add_Test (Case_4'Unrestricted_Access);
      S.Add_Test (Case_5'Unrestricted_Access);
      return S;
   end Suite;

   procedure Run is new AUnit.Run.Test_Runner (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Test_Runner;
