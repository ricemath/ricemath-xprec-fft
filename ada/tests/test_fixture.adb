with Ada.Containers; use type Ada.Containers.Count_Type;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture;
with Replay;
with Ricemath_Xprec_Fft; use Ricemath_Xprec_Fft;
with Ricemath_Xprec_Fft.Floats;

package body Test_Fixture is

   package Reg renames AUnit.Test_Cases.Registration;

   Path : constant String := "tests/fixtures/values.tsv";
   --  The gate runs the tests from the root of the repository.

   overriding function Name (T : Fixture_Tests) return AUnit.Message_String
   is (AUnit.Format ("Fixture"));

   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table : constant Fixture.Table := Fixture.Read (Path);

      procedure Count (Function_Name : String; Expected : Natural);

      procedure Count (Function_Name : String; Expected : Natural) is
         R : constant Replay.Rows_Result := Replay.Rows (Table, Function_Name);
      begin
         Assert (not R.Failed and then R.Count = Expected,
                 "row count of " & Function_Name);
      end Count;
   begin
      Assert (not Table.Failed, To_String (Table.Message));
      --  The counts of the Go reader.
      Assert (Natural (Table.Rows.Length) = 515, "all rows");
      Assert (Natural (Table.Columns.Length) = 5, "columns");
      Count ("add", 108);
      Count ("sub", 108);
      Count ("mul", 108);
      Count ("div", 108);
      Count ("convolve", 4);
      Count ("czt", 2);
      Count ("deconvolve", 3);
      Count ("dft", 24);
      Count ("rfft", 12);
      Count ("sqrt", 8);
      Count ("unit", 30);
      Assert (Replay.Rows (Table, "nothing").Failed, "no rows is a failure");
   end Test_Row_Counts;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      LF   : constant Character := ASCII.LF;
      HT   : constant Character := ASCII.HT;
      Bad  : constant Fixture.Table :=
        Fixture.Parse_Text
          ("t.tsv", "# c" & LF & "a" & HT & "b" & LF & "1" & HT & "2" & LF
                    & "3" & LF);
      Good : constant Fixture.Table :=
        Fixture.Parse_Text
          ("t.tsv", "# c" & LF & "a" & HT & "b" & LF & "1" & HT & "2" & LF);
      Missing : constant Fixture.Table := Fixture.Read ("no/such/file.tsv");
   begin
      Assert (Bad.Failed, "bad row fails");
      Assert (Ada.Strings.Fixed.Index (To_String (Bad.Message), "line 4") > 0
              and then Ada.Strings.Fixed.Index
                (To_String (Bad.Message), "t.tsv") > 0,
              "message names the line: " & To_String (Bad.Message));
      Assert (not Good.Failed and then Good.Rows.Length = 1, "good table");
      Assert (Fixture.Col (Good, "b") = 2 and Fixture.Col (Good, "z") = 0,
              "columns");
      Assert (Missing.Failed, "missing file");
   end Test_Bad_Row;

   procedure Test_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      V : Long_Float;
      P, Ok : Boolean;
   begin
      Fixture.Parse_Float ("-0.7312715117751976", V, P, Ok);
      Assert (Ok and P and V = -0.7312715117751976, "plain");
      Fixture.Parse_Float ("3.857289342792754e-17", V, P, Ok);
      Assert (Ok and P and V = 3.857289342792754e-17, "exponent");
      Fixture.Parse_Float ("inf", V, P, Ok);
      Assert (Ok and V > Long_Float'Last, "inf");
      Fixture.Parse_Float ("-inf", V, P, Ok);
      Assert (Ok and V < -Long_Float'Last, "-inf");
      Fixture.Parse_Float ("nan", V, P, Ok);
      Assert (Ok and V /= V, "nan");
      Fixture.Parse_Float ("-", V, P, Ok);
      Assert (Ok and not P, "dash");
      Fixture.Parse_Float ("x1", V, P, Ok);
      Assert (not Ok, "not a number");
      Assert (Replay.Number_List ("1.5,2.5").Length = 2
              and Replay.Number_List ("").Length = 0, "list");
   end Test_Numbers;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table : constant Fixture.Table := Fixture.Read (Path);
      Add   : constant Replay.Rows_Result := Replay.Rows (Table, "add");
      Rep   : Replay.Report;
      Not_A_Number : Long_Float;
      Present, Ok  : Boolean;
      Err   : constant Error :=
        (Kind => Invalid_Input, Input_Name => To_Text ("x"),
         Input_Reason => To_Text ("r"));
   begin
      --  Each value against itself: the gap is zero, so no row fails.
      for Row of Add.Items loop
         declare
            E : constant Fixture.Field_Vectors.Vector :=
              Replay.Number_List (To_String (Row.Value));
            Hi : constant Long_Float := Replay.To_Number (To_String (E (1)));
            Lo : constant Long_Float := Replay.To_Number (To_String (E (2)));
         begin
            Replay.Add_Value_Row
              (Rep, Replay.Gap_Of (Hi, Lo, Hi, Lo), Replay.Binary_Limit (Hi),
               "add");
         end;
      end loop;
      Assert (Rep.Rows = 108 and Rep.Failed = 0, "replay passes");
      --  A gap above the limit is a failed row; a NaN gap is too.
      Replay.Add_Value_Row (Rep, 1.0, Replay.Binary_Limit (1.0), "big");
      Fixture.Parse_Float ("nan", Not_A_Number, Present, Ok);
      Replay.Add_Value_Row
        (Rep, Not_A_Number, Replay.Binary_Limit (1.0), "nan");
      Assert (Rep.Failed = 2, "two failed rows");
      Assert (Replay.Unary_Limit (2.0, -1.0) = 2.0 * 2.0 ** (-100), "unary");
      Assert (Replay.Unit_Limit (4.0) = 4.0 * 2.0 ** (-100), "unit");
      Assert (Replay.Error_Matches (Err, "invalid_input:x"), "kind and name");
      Assert (Replay.Error_Matches (Err, "invalid_input"), "kind");
      Assert (not Replay.Error_Matches (Err, "invalid_input:y"), "other name");
      Assert (not Replay.Error_Matches (Err, "overflow"), "other kind");
   end Test_Replay;

   generic
      type Real is digits <>;
   procedure Check_Floats (Label : String);

   procedure Check_Floats (Label : String) is
      package H is new Ricemath_Xprec_Fft.Floats (Real);
      Tol : constant Real := 4.0 * Real'Epsilon;

      function Near (A, B : Real) return Boolean
      is (abs (A - B) <= Tol * abs B);

      A : constant Real := 1.0 + Real'Epsilon;
      P : constant Real := A * A;
   begin
      --  The error of a product, as the Go helper gives it with math.FMA.
      Assert (H.Fma (A, A, -P) = Real'Epsilon * Real'Epsilon, Label & " fma");
      Assert (H.Fma (2.0, 3.0, 1.0) = 7.0, Label & " fma exact");
      Assert (H.Floor (-1.5) = -2.0 and H.Floor (2.5) = 2.0
              and H.Floor (3.0) = 3.0, Label & " floor");
      Assert (H.Sqrt (0.0) = 0.0 and H.Sqrt (4.0) = 2.0, Label & " sqrt");
      Assert (Near (H.Sqrt (2.0), Real (1.4142135623730951)),
              Label & " sqrt 2");
      Assert (Near (H.Hypot (3.0, -4.0), 5.0), Label & " hypot");
      Assert (H.Hypot (0.0, 0.0) = 0.0, Label & " hypot zero");
      Assert (Near (H.Hypot (Real'Last / 2.0, Real'Last / 2.0),
                    Real'Last / 2.0 * Real (1.4142135623730951)),
              Label & " hypot large");
   end Check_Floats;

   procedure Check_Single is new Check_Floats (Float);
   procedure Check_Double is new Check_Floats (Long_Float);

   procedure Test_Floats (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Floats (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Single ("Float");
      Check_Double ("Long_Float");
   end Test_Floats;

   overriding procedure Register_Tests (T : in out Fixture_Tests) is
   begin
      Reg.Register_Routine
        (T, Test_Row_Counts'Access, "Row counts equal the Go reader");
      Reg.Register_Routine (T, Test_Bad_Row'Access, "Bad row names the line");
      Reg.Register_Routine (T, Test_Numbers'Access, "Numbers");
      Reg.Register_Routine (T, Test_Replay'Access, "Replay rules");
      Reg.Register_Routine (T, Test_Floats'Access, "Float helpers");
   end Register_Tests;

end Test_Fixture;
