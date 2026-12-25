with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture;
with Interfaces;
with Replay;
with Ricemath_Xprec_Fft; use Ricemath_Xprec_Fft;
with Ricemath_Xprec_Fft.Double_Doubles;
with Ricemath_Xprec_Fft.Fourier;
with Ricemath_Xprec_Fft.Turn;

package body Test_Turn_Fourier is

   package Reg renames AUnit.Test_Cases.Registration;

   use type Interfaces.Unsigned_64;

   subtype U64 is Interfaces.Unsigned_64;

   Path : constant String := "tests/fixtures/values.tsv";
   --  The gate runs the tests from the root of the repository.

   type LF_Array is array (Positive range <>) of Long_Float;

   function Nums (S : Unbounded_String) return LF_Array;
   --  The numbers of a fixture list with commas.

   function Nums (S : Unbounded_String) return LF_Array is
      V : constant Fixture.Field_Vectors.Vector :=
        Replay.Number_List (To_String (S));
      R : LF_Array (1 .. Natural (V.Length));
   begin
      for I in R'Range loop
         R (I) := Replay.To_Number (To_String (V (I)));
      end loop;
      return R;
   end Nums;

   generic
      with package D is new Ricemath_Xprec_Fft.Double_Doubles (<>);
      with package Tu is new Ricemath_Xprec_Fft.Turn (D);
      with package Fo is new Ricemath_Xprec_Fft.Fourier (D);
      Single : Boolean;
      --  True for Float: the bounds are relative and wider (see Bound).
   package Checks is
      procedure Replay_All (T : Fixture.Table; R : in out Replay.Report);
      procedure Port_Turn;
      procedure Port_Fourier;
   end Checks;

   package body Checks is
      use D;
      use type D.Double_Double;
      use type D.Complex_Double;

      subtype Real is D.Real;

      Zero : constant D.Complex_Double := (others => D.Ty.Zero);

      function Bound (Exact, Scale, Mag : Long_Float) return Long_Float
      is (if Single then 2.0 ** (-16) * (1.0 + Mag) else Exact * Scale);
      --  The f64 limit of the Rust test, or the f32 bound: 2**(-16) times
      --  (1 + the size of the values).

      function DDv (Hi, Lo : Long_Float) return D.Double_Double
      is (D.New_Double (Real (Hi), Real (Lo)));

      function Gap (A : D.Double_Double; Hi, Lo : Long_Float)
         return Long_Float
      is (Replay.Gap_Of (Long_Float (A.Hi), Long_Float (A.Lo), Hi, Lo));

      function Cplx (V : LF_Array) return D.Complex_Array;

      function Cplx (V : LF_Array) return D.Complex_Array is
         R : D.Complex_Array (0 .. V'Length / 4 - 1);
      begin
         for I in R'Range loop
            R (I) :=
              (Re => DDv (V (V'First + 4 * I), V (V'First + 4 * I + 1)),
               Im => DDv (V (V'First + 4 * I + 2), V (V'First + 4 * I + 3)));
         end loop;
         return R;
      end Cplx;

      function Scratch_For (N : Natural) return D.Complex_Array
      is [for K in 0 .. Natural (Fo.Fft_Scratch_Len (U64 (N)).Length) - 1 => Zero];

      procedure Replay_Sqrt (T : Fixture.Table; R : in out Replay.Report);

      procedure Replay_Sqrt (T : Fixture.Table; R : in out Replay.Report) is
         Rows : constant Replay.Rows_Result := Replay.Rows (T, "sqrt");
      begin
         Assert (not Rows.Failed, "sqrt rows");
         for Row of Rows.Items loop
            declare
               V : constant LF_Array := Nums (Row.Args (1));
               E : constant LF_Array := Nums (Row.Value);
               S : constant Tu.Sqrt_Result := Tu.Sqrt (DDv (V (1), V (2)));
            begin
               if Row.Error /= "" then
                  Replay.Add_Error_Row
                    (R, To_String (Row.Error), (if S.Failed then S.Err
                     else (Kind => Write)), S.Failed, "sqrt");
               else
                  Assert (not S.Failed, "sqrt gives a value");
                  Replay.Add_Value_Row
                    (R, Gap (S.Value, E (1), E (2)),
                     Bound (2.0 ** (-100),
                            Replay.To_Number (To_String (Row.Scale))
                            * abs E (1),
                            abs E (1)),
                     "sqrt");
               end if;
            end;
         end loop;
      end Replay_Sqrt;

      procedure Replay_Unit (T : Fixture.Table; R : in out Replay.Report);

      procedure Replay_Unit (T : Fixture.Table; R : in out Replay.Report) is
         Rows : constant Replay.Rows_Result := Replay.Rows (T, "unit");
      begin
         for Row of Rows.Items loop
            declare
               K : constant U64 := U64'Value (To_String (Row.Args (1)));
               N : constant U64 := U64'Value (To_String (Row.Args (2)));
               E : constant LF_Array := Nums (Row.Value);
               W : constant Tu.Unit_Result := Tu.Unit (K, N);
               L : constant Long_Float :=
                 Bound (2.0 ** (-100),
                        Replay.To_Number (To_String (Row.Scale)), 0.0);
            begin
               if Row.Error /= "" then
                  Replay.Add_Error_Row
                    (R, To_String (Row.Error),
                     (if W.Failed then W.Err else (Kind => Write)),
                     W.Failed, "unit");
               else
                  Assert (not W.Failed, "unit gives a value");
                  Replay.Add_Value_Row
                    (R, Gap (W.Value.Re, E (1), E (2)), L, "unit re");
                  Replay.Add_Value_Row
                    (R, Gap (W.Value.Im, E (3), E (4)), L, "unit im");
               end if;
            end;
         end loop;
      end Replay_Unit;

      procedure Replay_Dft (T : Fixture.Table; R : in out Replay.Report);

      procedure Replay_Dft (T : Fixture.Table; R : in out Replay.Report) is
         Rows : constant Replay.Rows_Result := Replay.Rows (T, "dft");
      begin
         for Row of Rows.Items loop
            declare
               Inv   : constant Boolean := To_String (Row.Args (1)) /= "-1";
               V     : constant LF_Array := Nums (Row.Args (2));
               X     : constant D.Complex_Array := Cplx (V);
               E     : constant LF_Array := Nums (Row.Value);
               N     : constant Natural := X'Length;
               Out_A : D.Complex_Array (0 .. N - 1) := [others => Zero];
               Sc    : D.Complex_Array := Scratch_For (N);
               St    : Fo.Status;
               F     : constant D.Double_Double := D.From (Real (N));
               Mag   : Long_Float := 0.0;
               Sca   : constant Long_Float :=
                 Replay.To_Number (To_String (Row.Scale));
            begin
               for I in V'Range loop
                  Mag := Mag + abs V (I);
               end loop;
               Fo.Fft (X, (if Inv then Fo.Inverse else Fo.Forward),
                       Out_A, Sc, St);
               if Row.Error /= "" then
                  Replay.Add_Error_Row
                    (R, To_String (Row.Error),
                     (if St.Failed then St.Err else (Kind => Write)),
                     St.Failed, "dft");
               else
                  Assert (not St.Failed, "dft gives a value");
                  --  The fixture has no factor: undo the 1 / n.
                  for K in 0 .. N - 1 loop
                     declare
                        Y  : constant D.Complex_Double :=
                          (if Inv then (Re => Out_A (K).Re * F,
                                        Im => Out_A (K).Im * F)
                           else Out_A (K));
                        L  : constant Long_Float :=
                          Bound (2.0 ** (-100), Sca, Mag);
                     begin
                        Replay.Add_Value_Row
                          (R, Gap (Y.Re, E (4 * K + 1), E (4 * K + 2)), L,
                           "dft re");
                        Replay.Add_Value_Row
                          (R, Gap (Y.Im, E (4 * K + 3), E (4 * K + 4)), L,
                           "dft im");
                     end;
                  end loop;
               end if;
            end;
         end loop;
      end Replay_Dft;

      procedure Replay_Rfft (T : Fixture.Table; R : in out Replay.Report);

      procedure Replay_Rfft (T : Fixture.Table; R : in out Replay.Report) is
         Rows : constant Replay.Rows_Result := Replay.Rows (T, "rfft");
      begin
         for Row of Rows.Items loop
            declare
               V   : constant LF_Array := Nums (Row.Args (1));
               X   : D.Double_Array (0 .. V'Length / 2 - 1);
               E   : constant D.Complex_Array := Cplx (Nums (Row.Value));
               EV  : constant LF_Array := Nums (Row.Value);
               Out_A : D.Complex_Array (0 .. X'Length / 2) :=
                 [others => Zero];
               Sc  : D.Complex_Array := Scratch_For (X'Length);
               St  : Fo.Status;
               Mag : Long_Float := 0.0;
               L   : Long_Float;
            begin
               for I in X'Range loop
                  X (I) := DDv (V (V'First + 2 * I), V (V'First + 2 * I + 1));
                  Mag := Mag + abs V (V'First + 2 * I);
               end loop;
               L := Bound (2.0 ** (-100),
                           Replay.To_Number (To_String (Row.Scale)), Mag);
               Fo.Rfft (X, Out_A, Sc, St);
               if Row.Error /= "" then
                  Replay.Add_Error_Row
                    (R, To_String (Row.Error),
                     (if St.Failed then St.Err else (Kind => Write)),
                     St.Failed, "rfft");
               else
                  Assert (not St.Failed, "rfft gives a value");
                  Assert (Out_A'Length = E'Length, "rfft length");
                  for K in Out_A'Range loop
                     Replay.Add_Value_Row
                       (R, Gap (Out_A (K).Re, EV (4 * K + 1), EV (4 * K + 2)),
                        L, "rfft re");
                     Replay.Add_Value_Row
                       (R, Gap (Out_A (K).Im, EV (4 * K + 3), EV (4 * K + 4)),
                        L, "rfft im");
                  end loop;
               end if;
            end;
         end loop;
      end Replay_Rfft;

      procedure Replay_All (T : Fixture.Table; R : in out Replay.Report) is
      begin
         Replay_Sqrt (T, R);
         Replay_Unit (T, R);
         Replay_Dft (T, R);
         Replay_Rfft (T, R);
      end Replay_All;

      State : U64 := 16#1234_5678_9abc_def0#;

      function Next return U64;

      function Next return U64 is
      begin
         State := State * 6_364_136_223_846_793_005 + 1_442_695_040_888_963_407;
         return State / 2**11;
      end Next;

      function Random return Real;

      function Random return Real is
         S : constant U64 := (State * 6_364_136_223_846_793_005
                              + 1_442_695_040_888_963_407);
      begin
         State := S;
         return Real (S / 2**32) / 4_294_967_296.0 - 0.5;
      end Random;

      function Samples (N : Natural; Seed : U64) return D.Complex_Array;

      function Samples (N : Natural; Seed : U64) return D.Complex_Array is
         R : D.Complex_Array (0 .. N - 1);
      begin
         State := Seed;
         for I in R'Range loop
            declare
               A : constant Real := Random;
               B : constant Real := Random * 1.0E-17;
               C : constant Real := Random;
               E : constant Real := Random * 1.0E-17;
            begin
               R (I) := (Re => D.New_Double (A, B), Im => D.New_Double (C, E));
            end;
         end loop;
         return R;
      end Samples;

      function Hi_Of (A : D.Double_Double) return Real
      is (A.Hi);

      Irfft_Tol : constant Real := (if Single then 1.0E-4 else 1.0E-29);

      Tol : constant Real := (if Single then 2.0 ** (-14) else 1.0E-29);
      --  The size of the round-trip error, relative to the largest sample.

      Two : constant Long_Float := Long_Float'Value ("2.0");
      --  A variable, so that Inf is made at run time.

      Long_Lengths : constant array (1 .. 6) of Positive :=
        [1000, 1024, 2048, 3000, 4096, 4104];
      Real_Lengths : constant array (1 .. 10) of Positive :=
        [1, 2, 3, 7, 8, 9, 30, 31, 64, 97];

      procedure Port_Turn is
         Table : constant array (0 .. 3) of D.Pair :=
           [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]];
         Max_Bad : constant Real := 2.0 ** (if Single then -20 else -100);
         Bad : Boolean := False;
         Inf     : constant Real := Real'Last * Real (Two);
         Bad_Sqrt : constant array (1 .. 3) of Real :=
           [-1.0, Inf - Inf, Inf];
      begin
         --  unit_circle_property_for_random_sizes
         State := 16#1234_5678_9abc_def0#;
         for I in 0 .. 1999 loop
            declare
               N : constant U64 :=
                 (if I mod 2 = 0 then Next mod (if Single then 1000 else 5000)
                    + 1
                  else Next mod (if Single then 100_000 else 2**40) + 1);
               K : constant U64 := Next;
               W : constant Tu.Unit_Result := Tu.Unit (K, N);
               S : constant D.Double_Double :=
                 W.Value.Re * W.Value.Re + W.Value.Im * W.Value.Im - D.Ty.One;
            begin
               Bad := Bad or else W.Failed or else not (abs S.Hi <= Max_Bad);
            end;
         end loop;
         Assert (not Bad, "the unit circle property");
         --  unit_symmetries_are_exact_at_quarter_turns
         for Q in 0 .. 3 loop
            declare
               W : constant Tu.Unit_Result := Tu.Unit (U64 (Q) * 5, 20);
            begin
               Assert (W.Value.Re.Hi = Table (Q) (0)
                       and then W.Value.Im.Hi = Table (Q) (1),
                       "quarter turn" & Integer'Image (Q));
            end;
         end loop;
         Assert (Tu.Unit (U64'Last, U64'Last).Value.Re.Hi = 1.0, "k = n = max");
         --  bad_input_gives_an_error_that_names_the_argument
         Assert (Tu.Unit (3, 0).Failed
                 and then Replay.Error_Matches (Tu.Unit (3, 0).Err,
                                                "invalid_input:n"),
                 "unit n = 0");
         for B of Bad_Sqrt loop
            Assert (Tu.Sqrt (D.From (B)).Failed
                    and then Replay.Error_Matches
                      (Tu.Sqrt (D.From (B)).Err, "invalid_input:self"),
                    "sqrt of a bad number");
         end loop;
         Assert (Tu.Sqrt (D.Ty.Zero).Value = D.Ty.Zero, "sqrt 0");
         declare
            Root : constant D.Double_Double := Tu.Sqrt (D.From (2.0)).Value;
            Diff : constant D.Double_Double := Root * Root - D.From (2.0);
         begin
            Assert (abs Diff.Hi < (if Single then 1.0E-6 else 1.0E-30),
                    "sqrt 2 squared");
         end;
         --  fill_roots has the bits of unit.
         for N in 1 .. 512 loop
            declare
               Tw : D.Complex_Array (0 .. N - 1) := [others => Zero];
               Same : Boolean := True;
            begin
               Tu.Fill_Roots (Tw);
               for K in Tw'Range loop
                  Same := Same and then Tw (K) = Tu.Unit (U64 (K), U64 (N)).Value;
               end loop;
               Assert (Same, "fill_roots bits, length" & Integer'Image (N));
            end;
         end loop;
         for N of Long_Lengths loop
            declare
               Tw : D.Complex_Array (0 .. N - 1) := [others => Zero];
               Same : Boolean := True;
            begin
               Tu.Fill_Roots (Tw);
               for K in Tw'Range loop
                  Same := Same and then Tw (K) = Tu.Unit (U64 (K), U64 (N)).Value;
               end loop;
               Assert (Same, "fill_roots bits, length" & Integer'Image (N));
            end;
         end loop;
      end Port_Turn;

      procedure Port_Fourier is
         Bad : Boolean := False;
      begin
         --  forward_then_inverse_returns_the_input_for_lengths_1_to_200
         for N in 1 .. 200 loop
            declare
               X : constant D.Complex_Array := Samples (N, U64 (N));
               Y, Z : D.Complex_Array (0 .. N - 1) := [others => Zero];
               Sc : D.Complex_Array := Scratch_For (N);
               St : Fo.Status;
               Diff, Size : Real := 0.0;
            begin
               Fo.Fft (X, Fo.Forward, Y, Sc, St);
               Bad := Bad or else St.Failed;
               Fo.Fft (Y, Fo.Inverse, Z, Sc, St);
               Bad := Bad or else St.Failed;
               for K in X'Range loop
                  Diff :=
                    Real'Max (Diff, abs (Hi_Of (X (K).Re - Z (K).Re)));
                  Diff :=
                    Real'Max (Diff, abs (Hi_Of (X (K).Im - Z (K).Im)));
                  Size := Real'Max (Size, abs X (K).Re.Hi);
                  Size := Real'Max (Size, abs X (K).Im.Hi);
               end loop;
               Bad := Bad or else not (Diff <= Tol * Size);
            end;
         end loop;
         Assert (not Bad, "round trip for lengths 1 to 200");
         --  real_transform_round_trips_and_matches_the_complex_one
         for N of Real_Lengths loop
            declare
               S : constant D.Complex_Array := Samples (N, 7 + U64 (N));
               X : D.Double_Array (0 .. N - 1);
               Xc, Full : D.Complex_Array (0 .. N - 1) := [others => Zero];
               Half : D.Complex_Array (0 .. N / 2) := [others => Zero];
               Back : D.Double_Array (0 .. N - 1) := [others => D.Ty.Zero];
               Sc : D.Complex_Array := Scratch_For (N);
               St : Fo.Status;
               Same : Boolean := True;
            begin
               for K in X'Range loop
                  X (K) := S (K).Re;
                  Xc (K) := (Re => X (K), Im => D.Ty.Zero);
               end loop;
               Fo.Fft (Xc, Fo.Forward, Full, Sc, St);
               Assert (not St.Failed, "fft");
               Fo.Rfft (X, Half, Sc, St);
               Assert (not St.Failed, "rfft");
               for K in Half'Range loop
                  Same := Same and then Full (K) = Half (K);
               end loop;
               Assert (Same, "rfft equals the first half of fft");
               Fo.Irfft (Half, Back, Sc, St);
               Assert (not St.Failed, "irfft");
               for K in X'Range loop
                  Assert (abs Hi_Of (X (K) - Back (K)) <= Irfft_Tol,
                          "irfft round trip");
               end loop;
            end;
         end loop;
      end Port_Fourier;
   end Checks;

   package DL is new Ricemath_Xprec_Fft.Double_Doubles (Long_Float);
   package TL is new Ricemath_Xprec_Fft.Turn (DL);
   package FL is new Ricemath_Xprec_Fft.Fourier (DL);
   package CL is new Checks (DL, TL, FL, False);

   package DF is new Ricemath_Xprec_Fft.Double_Doubles (Float);
   package TF is new Ricemath_Xprec_Fft.Turn (DF);
   package FF is new Ricemath_Xprec_Fft.Fourier (DF);
   package CF is new Checks (DF, TF, FF, True);

   overriding function Name (T : Turn_Fourier_Tests)
      return AUnit.Message_String
   is (AUnit.Format ("Turn and Fourier"));

   procedure Finish (R : Replay.Report; Label : String);

   procedure Finish (R : Replay.Report; Label : String) is
   begin
      Assert (R.Rows > 0, Label & ": no rows");
      Assert (R.Failed = 0, Label & ": " & To_String (R.Messages));
   end Finish;

   procedure Test_Replay_F64 (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Replay_F64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table : constant Fixture.Table := Fixture.Read (Path);
      R     : Replay.Report;
   begin
      Assert (not Table.Failed, To_String (Table.Message));
      CL.Replay_All (Table, R);
      Finish (R, "f64 replay");
   end Test_Replay_F64;

   procedure Test_Replay_F32 (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Replay_F32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table : constant Fixture.Table := Fixture.Read (Path);
      R     : Replay.Report;
   begin
      Assert (not Table.Failed, To_String (Table.Message));
      CF.Replay_All (Table, R);
      Finish (R, "f32 replay");
   end Test_Replay_F32;

   procedure Test_Ports (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Ports (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      CL.Port_Turn;
      CL.Port_Fourier;
      CF.Port_Turn;
      CF.Port_Fourier;
   end Test_Ports;

   overriding procedure Register_Tests (T : in out Turn_Fourier_Tests) is
   begin
      Reg.Register_Routine (T, Test_Replay_F64'Unrestricted_Access, "Replay f64");
      Reg.Register_Routine (T, Test_Replay_F32'Unrestricted_Access, "Replay f32");
      Reg.Register_Routine (T, Test_Ports'Unrestricted_Access, "Ports of the Rust tests");
   end Register_Tests;

end Test_Turn_Fourier;
