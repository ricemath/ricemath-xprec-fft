with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Example_Run;

package body Test_Docs is

   package Reg renames AUnit.Test_Cases.Registration;

   package Lines is new Ada.Containers.Indefinite_Vectors (Positive, String);

   Doc_Path   : constant String := "docs/ada.md";
   Alire_Path : constant String := "ada/alire.toml";
   Out_Path   : constant String := "target/ada/example.out";
   --  The gate runs the tests from the root of the repository.

   function Read (Path : String) return Lines.Vector;

   function Read (Path : String) return Lines.Vector is
      F : Ada.Text_IO.File_Type;
      R : Lines.Vector;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (F) loop
         R.Append (Ada.Text_IO.Get_Line (F));
      end loop;
      Ada.Text_IO.Close (F);
      return R;
   end Read;

   function Block (Doc : Lines.Vector; Marker : String) return Lines.Vector;
   --  The lines of the code block that follows the marker comment.

   function Block (Doc : Lines.Vector; Marker : String) return Lines.Vector is
      R     : Lines.Vector;
      Found : Boolean := False;
      Open  : Boolean := False;
   begin
      for I in Doc.First_Index .. Doc.Last_Index loop
         declare
            L : constant String := Doc (I);
         begin
            if Open then
               exit when L = "```";
               R.Append (L);
            elsif Found and then L'Length >= 3 and then L (L'First .. L'First + 2) = "```" then
               Open := True;
            elsif L = "<!-- " & Marker & " -->" then
               Found := True;
            end if;
         end;
      end loop;
      Assert (Found and Open, "docs/ada.md has the block: " & Marker);
      return R;
   end Block;

   procedure Same (Want : Lines.Vector; Got : Lines.Vector; What : String);
   --  Fails with the number of the first line that differs.

   procedure Same (Want : Lines.Vector; Got : Lines.Vector; What : String) is
   begin
      for I in 1 .. Natural'Min (Natural (Want.Length), Natural (Got.Length)) loop
         Assert (Want (I) = Got (I), What & ": line" & I'Image & " differs: document '"
                 & Want (I) & "', actual '" & Got (I) & "'");
      end loop;
      Assert (Natural (Want.Length) = Natural (Got.Length),
              What & ": the line counts differ:" & Want.Length'Image & " and" & Got.Length'Image);
   end Same;

   procedure Test_Example_Code (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Example_Code (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Same (Block (Read (Doc_Path), "code of ada/examples/example_run.adb"),
            Read ("ada/examples/example_run.adb"), "example code");
   end Test_Example_Code;

   procedure Test_Example_Output (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Example_Output (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      F : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Create (F, Ada.Text_IO.Out_File, Out_Path);
      Ada.Text_IO.Set_Output (F);
      Example_Run.Run;
      Ada.Text_IO.Set_Output (Ada.Text_IO.Standard_Output);
      Ada.Text_IO.Close (F);
      Same (Block (Read (Doc_Path), "expected output of ada/examples/example.adb"),
            Read (Out_Path), "example output");
   end Test_Example_Output;

   procedure Test_Functions (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Functions (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc : constant Lines.Vector := Read (Doc_Path);

      function Has (Heading : String) return Boolean;

      function Has (Heading : String) return Boolean is
      begin
         for L of Doc loop
            if L = "### `" & Heading & "`" then
               return True;
            end if;
         end loop;
         return False;
      end Has;

      type Name_Access is access constant String;
      Names : constant array (Positive range <>) of Name_Access :=
        [new String'("Unit"), new String'("Sqrt"), new String'("Fill_Roots"),
         new String'("Fft"), new String'("Fft_Scratch_Len"), new String'("Rfft"),
         new String'("Rfft_U"), new String'("Irfft"), new String'("Fft_U"),
         new String'("Convolve"), new String'("Convolve_Scratch_Len"),
         new String'("Convolve_U"), new String'("Czt"), new String'("Czt_Scratch_Len"),
         new String'("Czt_U"), new String'("Deconvolve"),
         new String'("Deconvolve_Scratch_Len"), new String'("Deconvolve_U"),
         new String'("Message"), new String'("New_Double"), new String'("From"),
         new String'("Is_Finite"), new String'("Fma"), new String'("Floor"),
         new String'("Hypot")];
      Parts : constant array (Positive range <>) of Name_Access :=
        [new String'("**In plain words:**"), new String'("**Call:**"),
         new String'("**Inputs:**"), new String'("**Result:**"),
         new String'("**Errors:**"), new String'("**Example:**"),
         new String'("**Method:**")];
   begin
      for N of Names loop
         Assert (Has (N.all), "docs/ada.md has a section for " & N.all);
      end loop;
      Assert (Has ("""+"", ""-"", ""*"" and ""/"""), "operators section");
      for P of Parts loop
         declare
            Count : Natural := 0;
         begin
            for L of Doc loop
               if Ada.Strings.Fixed.Index (L, P.all) = L'First then
                  Count := Count + 1;
               end if;
            end loop;
            Assert (Count >= Names'Length, "each section has " & P.all);
         end;
      end loop;
   end Test_Functions;

   procedure Test_Alire (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Alire (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Toml : constant Lines.Vector := Read (Alire_Path);

      type Name_Access is access constant String;
      Keys : constant array (Positive range <>) of Name_Access :=
        [new String'("description"), new String'("long-description"),
         new String'("website"), new String'("authors"),
         new String'("maintainers"), new String'("maintainers-logins"),
         new String'("licenses"), new String'("tags")];

      function Value (Key : String) return String;
      --  The text after "Key = " on its line, or "" when there is none.

      function Value (Key : String) return String is
      begin
         for L of Toml loop
            if L'Length > Key'Length + 3
              and then L (L'First .. L'First + Key'Length + 2) = Key & " = "
            then
               return L (L'First + Key'Length + 3 .. L'Last);
            end if;
         end loop;
         return "";
      end Value;
   begin
      for Key of Keys loop
         Assert (Value (Key.all) /= "", "alire.toml has " & Key.all);
      end loop;
      Assert (Value ("description")'Length <= 72 + 2, "description has at most 72 characters");
      Assert (Value ("authors") = "[""Kevin J. Rice""]", "authors");
      Assert (Value ("maintainers") = "[""Kevin J. Rice <info@ricemath.com>""]", "maintainers");
      Assert (Value ("maintainers-logins") = "[""justanyone""]", "maintainers-logins");
   end Test_Alire;

   overriding procedure Register_Tests (T : in out Docs_Tests) is
   begin
      Reg.Register_Routine (T, Test_Example_Code'Unrestricted_Access, "Example code");
      Reg.Register_Routine (T, Test_Example_Output'Unrestricted_Access, "Example output");
      Reg.Register_Routine (T, Test_Functions'Unrestricted_Access, "Every function");
      Reg.Register_Routine (T, Test_Alire'Unrestricted_Access, "Alire fields");
   end Register_Tests;

   overriding function Name (T : Docs_Tests) return AUnit.Message_String
   is (AUnit.Format ("Docs"));

end Test_Docs;
