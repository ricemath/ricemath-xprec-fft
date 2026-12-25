with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture;
with Interfaces;
with Replay;
with Ricemath_Xprec_Fft; use Ricemath_Xprec_Fft;
with Ricemath_Xprec_Fft.Double_Doubles;
with Ricemath_Xprec_Fft.Products;
with Ricemath_Xprec_Fft.Turn;
with Ricemath_Xprec_Fft.Unfold;

package body Test_Products_Unfold is

   package Reg renames AUnit.Test_Cases.Registration;

   use type Interfaces.Unsigned_64;

   subtype U64 is Interfaces.Unsigned_64;

   Path : constant String := "tests/fixtures/values.tsv";
   --  The gate runs the tests from the root of the repository.

   type LF_Array is array (Positive range <>) of Long_Float;

   function Nums (S : Unbounded_String) return LF_Array;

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

   function Name_Is (E : Error; Name : String) return Boolean
   is (case E.Kind is
         when Invalid_Input => To_String (E.Input_Name) = Name,
         when Length        => To_String (E.Length_Name) = Name,
         when others        => False);
   --  True for an input or length error that names the argument.

   generic
      with package D is new Ricemath_Xprec_Fft.Double_Doubles (<>);
      with package Pr is new Ricemath_Xprec_Fft.Products (D);
      with package Un is new Ricemath_Xprec_Fft.Unfold (D, Pr);
      Single : Boolean;
      --  True for Float: the bounds are relative and wider (see Bound).
   package Checks is
      procedure Replay_All (T : Fixture.Table; R : in out Replay.Report);
      procedure Port_Products;
      procedure Port_Unfold;
   end Checks;

   package body Checks is
      use D;
      use type D.Double_Double;

      subtype Real is D.Real;

      Zero : constant D.Complex_Double := (others => D.Ty.Zero);
      package Tu is new Ricemath_Xprec_Fft.Turn (D);

      function Bound (Exact, Scale, Mag : Long_Float) return Long_Float
      is (if Single then 2.0 ** (-14) * (1.0 + Mag) else Exact * Scale);
      --  The f64 limit of the Rust test, or the f32 bound: 2**(-14) times
      --  (1 + the size of the values).

      function DDv (Hi, Lo : Long_Float) return D.Double_Double
      is (D.New_Double (Real (Hi), Real (Lo)));

      function Gap (A : D.Double_Double; Hi, Lo : Long_Float)
         return Long_Float
      is (Replay.Gap_Of (Long_Float (A.Hi), Long_Float (A.Lo), Hi, Lo));

      function Dbls (V : LF_Array) return D.Double_Array;

      function Dbls (V : LF_Array) return D.Double_Array is
         R : D.Double_Array (0 .. V'Length / 2 - 1);
      begin
         for I in R'Range loop
            R (I) := DDv (V (V'First + 2 * I), V (V'First + 2 * I + 1));
         end loop;
         return R;
      end Dbls;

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

      function Sum_Abs (V : LF_Array; Stride : Positive) return Long_Float;

      function Sum_Abs (V : LF_Array; Stride : Positive) return Long_Float is
         S : Long_Float := 0.0;
      begin
         for I in 0 .. V'Length / Stride - 1 loop
            S := S + abs V (V'First + Stride * I);
         end loop;
         return S;
      end Sum_Abs;

      function Conv_Scratch (N, M : Natural) return D.Complex_Array
      is [for K in 0 .. Natural (Pr.Convolve_Scratch_Len (U64 (N), U64 (M)).Length) - 1 => Zero];

      function Czt_Scratch (N, C : Natural) return D.Complex_Array
      is [for K in 0 .. Natural (Pr.Czt_Scratch_Len (U64 (N), U64 (C)).Length) - 1 => Zero];

      function Dec_Scratch (N : Natural) return D.Complex_Array
      is [for K in 0 .. Natural (Un.Deconvolve_Scratch_Len (U64 (N)).Length) - 1 => Zero];

      procedure Replay_Convolve (T : Fixture.Table; R : in out Replay.Report);

      procedure Replay_Convolve (T : Fixture.Table; R : in out Replay.Report) is
         Rows : constant Replay.Rows_Result := Replay.Rows (T, "convolve");
      begin
         Assert (not Rows.Failed, "convolve rows");
         for Row of Rows.Items loop
            declare
               VA  : constant LF_Array := Nums (Row.Args (1));
               VB  : constant LF_Array := Nums (Row.Args (2));
               A   : constant D.Double_Array := Dbls (VA);
               B   : constant D.Double_Array := Dbls (VB);
               E   : constant LF_Array := Nums (Row.Value);
               Out_A : D.Double_Array (0 .. A'Length + B'Length - 2) :=
                 [others => D.Ty.Zero];
               Sc  : D.Complex_Array := Conv_Scratch (A'Length, B'Length);
               St  : Pr.Status;
               L   : constant Long_Float :=
                 Bound (2.0 ** (-100), Replay.To_Number (To_String (Row.Scale)),
                        Sum_Abs (VA, 2) * Sum_Abs (VB, 2));
            begin
               Assert (Row.Error = "", "convolve has no error row");
               Pr.Convolve (A, B, Out_A, Sc, St);
               Assert (not St.Failed, "convolve gives a value");
               Assert (E'Length = 2 * Out_A'Length, "convolve length");
               for K in Out_A'Range loop
                  Replay.Add_Value_Row
                    (R, Gap (Out_A (K), E (2 * K + 1), E (2 * K + 2)), L,
                     "convolve");
               end loop;
            end;
         end loop;
      end Replay_Convolve;

      procedure Replay_Czt (T : Fixture.Table; R : in out Replay.Report);

      procedure Replay_Czt (T : Fixture.Table; R : in out Replay.Report) is
         Rows : constant Replay.Rows_Result := Replay.Rows (T, "czt");
      begin
         Assert (not Rows.Failed, "czt rows");
         for Row of Rows.Items loop
            declare
               Start : constant Real :=
                 Real (Replay.To_Number (To_String (Row.Args (1))));
               Step  : constant Real :=
                 Real (Replay.To_Number (To_String (Row.Args (2))));
               Count : constant Natural :=
                 Natural'Value (To_String (Row.Args (3)));
               VX    : constant LF_Array := Nums (Row.Args (4));
               X     : constant D.Complex_Array := Cplx (VX);
               E     : constant LF_Array := Nums (Row.Value);
               Out_A : D.Complex_Array (0 .. Count - 1) := [others => Zero];
               Sc    : D.Complex_Array := Czt_Scratch (X'Length, Count);
               St    : Pr.Status;
               L     : constant Long_Float :=
                 Bound (2.0 ** (-100), Replay.To_Number (To_String (Row.Scale)),
                        Sum_Abs (VX, 2));
            begin
               Assert (Row.Error = "", "czt has no error row");
               Pr.Czt (X, Start, Step, Out_A, Sc, St);
               Assert (not St.Failed, "czt gives a value");
               for K in Out_A'Range loop
                  Replay.Add_Value_Row
                    (R, Gap (Out_A (K).Re, E (4 * K + 1), E (4 * K + 2)), L,
                     "czt re");
                  Replay.Add_Value_Row
                    (R, Gap (Out_A (K).Im, E (4 * K + 3), E (4 * K + 4)), L,
                     "czt im");
               end loop;
            end;
         end loop;
      end Replay_Czt;

      procedure Replay_Deconvolve
        (T : Fixture.Table; R : in out Replay.Report);

      procedure Replay_Deconvolve
        (T : Fixture.Table; R : in out Replay.Report)
      is
         Rows : constant Replay.Rows_Result := Replay.Rows (T, "deconvolve");
      begin
         Assert (not Rows.Failed, "deconvolve rows");
         for Row of Rows.Items loop
            declare
               Y     : constant D.Double_Array := Dbls (Nums (Row.Args (1)));
               H     : constant D.Double_Array := Dbls (Nums (Row.Args (2)));
               E     : constant LF_Array := Nums (Row.Value);
               Scale : constant Long_Float :=
                 Replay.To_Number (To_String (Row.Scale));
               Out_A : D.Double_Array (0 .. Y'Length - 1) :=
                 [others => D.Ty.Zero];
               Sc    : D.Complex_Array := Dec_Scratch (Y'Length);
               F     : Un.Factor_Result;
               Big   : Long_Float := 0.0;
            begin
               Assert (Row.Error = "", "deconvolve has no error row");
               Un.Deconvolve (Y, H, Out_A, Sc, F);
               if Single and then F.Failed then
                  --  The f32 spectrum of a badly conditioned h can have an
                  --  exact zero: the error must name h.
                  Assert (Name_Is (F.Err, "h"), "f32 deconvolve error");
               else
                  Assert (not F.Failed, "deconvolve gives a value");
                  if not Single then
                     Assert (abs (Long_Float (F.Factor) / Scale - 1.0) < 1.0E-6,
                             "deconvolve factor");
                  end if;
                  for V of E loop
                     Big := Long_Float'Max (Big, abs V);
                  end loop;
                  for K in Out_A'Range loop
                     Replay.Add_Value_Row
                       (R, Gap (Out_A (K), E (K + 1), 0.0),
                        (if Single then 2.0 ** (-14) * Scale * (1.0 + Big)
                         else Scale * 2.0 ** (-100)),
                        "deconvolve");
                  end loop;
               end if;
            end;
         end loop;
      end Replay_Deconvolve;

      procedure Replay_All (T : Fixture.Table; R : in out Replay.Report) is
      begin
         Replay_Convolve (T, R);
         Replay_Czt (T, R);
         Replay_Deconvolve (T, R);
      end Replay_All;

      State : U64 := 1;

      function Random return Real;

      function Random return Real is
         S : constant U64 := (State * 6_364_136_223_846_793_005
                              + 1_442_695_040_888_963_407);
      begin
         State := S;
         return Real (S / 2**32) / 4_294_967_296.0 - 0.5;
      end Random;

      function Reals (N : Natural; Seed : U64) return D.Double_Array;

      function Reals (N : Natural; Seed : U64) return D.Double_Array is
         R : D.Double_Array (0 .. N - 1);
      begin
         State := Seed;
         for I in R'Range loop
            declare
               A : constant Real := Random;
               B : constant Real := Random * 1.0E-17;
            begin
               R (I) := D.New_Double (A, B);
            end;
         end loop;
         return R;
      end Reals;

      function Positive_List (N : Natural; Seed : U64) return Pr.Real_Array;

      function Positive_List (N : Natural; Seed : U64) return Pr.Real_Array is
         R : Pr.Real_Array (0 .. N - 1);
      begin
         State := Seed;
         for I in R'Range loop
            R (I) := abs Random + 0.01;
         end loop;
         return R;
      end Positive_List;

      function Complexes (N : Natural; Seed : U64) return D.Complex_Array;

      function Complexes (N : Natural; Seed : U64) return D.Complex_Array is
         V : constant D.Double_Array := Reals (2 * N, Seed);
         R : D.Complex_Array (0 .. N - 1);
      begin
         for I in R'Range loop
            R (I) := (Re => V (2 * I), Im => V (2 * I + 1));
         end loop;
         return R;
      end Complexes;

      function Lim (Exp : Integer; Size : Real) return Real
      is (if Single then Size * 2.0 ** (-14) else Size * 2.0 ** Exp);
      --  Limit for a port: the Rust bound, or 2**(-14) of the size in f32.

      procedure Port_Convolve;

      procedure Port_Convolve is
         Bad : Boolean := False;
      begin
         --  convolve_agrees_with_the_direct_sum_for_lengths_1_to_40
         for N in 1 .. 40 loop
            for M in 1 .. 40 loop
               declare
                  A : constant D.Double_Array := Reals (N, 1000 + U64 (N));
                  B : constant D.Double_Array := Reals (M, 2000 + U64 (M));
                  O : D.Double_Array (0 .. N + M - 2) := [others => D.Ty.Zero];
                  E : D.Double_Array (0 .. N + M - 2) := [others => D.Ty.Zero];
                  Sc : D.Complex_Array := Conv_Scratch (N, M);
                  St : Pr.Status;
                  SA, SB : Real := 0.0;
               begin
                  Pr.Convolve (A, B, O, Sc, St);
                  Bad := Bad or else St.Failed;
                  for I in A'Range loop
                     SA := SA + abs A (I).Hi;
                     for J in B'Range loop
                        E (I + J) := E (I + J) + A (I) * B (J);
                     end loop;
                  end loop;
                  for J in B'Range loop
                     SB := SB + abs B (J).Hi;
                  end loop;
                  for K in O'Range loop
                     Bad := Bad or else not
                       (Gap (O (K), Long_Float (E (K).Hi), Long_Float (E (K).Lo))
                        <= Long_Float (Lim (-100, SA * SB)));
                  end loop;
               end;
            end loop;
         end loop;
         Assert (not Bad, "convolve agrees with the direct sum");
      end Port_Convolve;

      function Direct_Czt (X : D.Complex_Array; K : U64) return D.Complex_Double;

      --  The sum with the kernel e**(-2 pi i j k / 64).
      function Direct_Czt (X : D.Complex_Array; K : U64) return D.Complex_Double
      is
         Acc : D.Complex_Double := Zero;
      begin
         for J in X'Range loop
            declare
               Q : constant U64 := 64;
               W : constant D.Complex_Double :=
                 Tu.Unit ((Q * Q - (U64 (J) * K) mod Q) mod Q, Q).Value;
            begin
               Acc := (Re => Acc.Re + X (J).Re * W.Re - X (J).Im * W.Im,
                       Im => Acc.Im + X (J).Re * W.Im + X (J).Im * W.Re);
            end;
         end loop;
         return Acc;
      end Direct_Czt;

      procedure Port_Czt;

      procedure Port_Czt is
         Cases : constant array (1 .. 6, 1 .. 2) of Natural :=
           [[1, 1], [5, 9], [30, 64], [37, 64], [64, 20], [100, 70]];
         Bad : Boolean := False;
      begin
         --  czt_with_the_fourier_kernel_agrees_with_the_direct_sum
         for C in Cases'Range (1) loop
            declare
               N : constant Natural := Cases (C, 1);
               Count : constant Natural := Cases (C, 2);
               X : constant D.Complex_Array := Complexes (N, 7 + U64 (N));
               O : D.Complex_Array (0 .. Count - 1) := [others => Zero];
               Sc : D.Complex_Array := Czt_Scratch (N, Count);
               St : Pr.Status;
               Size : Real := 0.0;
            begin
               Pr.Czt (X, 0.0, 1.0 / 64.0, O, Sc, St);
               Bad := Bad or else St.Failed;
               for V of X loop
                  Size := Size + abs V.Re.Hi + abs V.Im.Hi;
               end loop;
               for K in O'Range loop
                  declare
                     W : constant D.Complex_Double := Direct_Czt (X, U64 (K));
                     L : constant Long_Float := Long_Float (Lim (-98, Size));
                  begin
                     Bad := Bad or else not
                       (Gap (O (K).Re, Long_Float (W.Re.Hi), Long_Float (W.Re.Lo)) <= L
                        and then
                        Gap (O (K).Im, Long_Float (W.Im.Hi), Long_Float (W.Im.Lo)) <= L);
                  end;
               end loop;
            end;
         end loop;
         Assert (not Bad, "czt agrees with the direct sum");
      end Port_Czt;

      procedure Port_Product_Errors;

      procedure Port_Product_Errors is
         A  : constant D.Double_Array := Reals (3, 1);
         B  : constant D.Double_Array := Reals (4, 2);
         Empty_D : constant D.Double_Array (1 .. 0) := [others => D.Ty.Zero];
         Bad_D : constant D.Double_Array (0 .. 0) :=
           [0 => D.From (Real'Last * Real'Value ("2.0"))];
         O  : D.Double_Array (0 .. 5) := [others => D.Ty.Zero];
         Sc : D.Complex_Array := Conv_Scratch (3, 4);
         St : Pr.Status;
         X  : D.Complex_Array := Complexes (4, 3);
         Y  : D.Complex_Array (0 .. 3) := [others => Zero];
         Zs : D.Complex_Array := Czt_Scratch (4, 4);
         Inf : constant Real := Real'Last * Real'Value ("2.0");
         Empty_C : D.Complex_Array (1 .. 0);
      begin
         --  errors_name_the_argument_and_nothing_panics
         Pr.Convolve (Empty_D, B, O, Sc, St);
         Assert (St.Failed and then Name_Is (St.Err, "a"), "a empty");
         Pr.Convolve (A, Empty_D, O, Sc, St);
         Assert (St.Failed and then Name_Is (St.Err, "b"), "b empty");
         Pr.Convolve (Bad_D, B, O, Sc, St);
         Assert (St.Failed and then Name_Is (St.Err, "a"), "a not finite");
         Pr.Convolve (A, Bad_D, O, Sc, St);
         Assert (St.Failed and then Name_Is (St.Err, "b"), "b not finite");
         Pr.Convolve (A, B, O (0 .. 4), Sc, St);
         Assert (St.Failed and then Name_Is (St.Err, "out"), "out length");
         Pr.Convolve (A, B, O, Sc (Sc'First .. Sc'Last - 1), St);
         Assert (St.Failed and then Name_Is (St.Err, "scratch"),
                 "scratch length");
         Pr.Czt (Empty_C, 0.0, 0.1, Y, Zs, St);
         Assert (St.Failed and then Name_Is (St.Err, "x"), "x empty");
         Pr.Czt (X, Inf, 0.1, Y, Zs, St);
         Assert (St.Failed and then Name_Is (St.Err, "start"), "start");
         Pr.Czt (X, 0.0, Inf - Inf, Y, Zs, St);
         Assert (St.Failed and then Name_Is (St.Err, "step"), "step");
         Pr.Czt (X, 0.0, 0.1, Empty_C, Zs, St);
         Assert (St.Failed and then Name_Is (St.Err, "out"), "czt out");
         Pr.Czt (X, 0.0, 0.1, Y, Zs (Zs'First .. Zs'First + 2), St);
         Assert (St.Failed and then Name_Is (St.Err, "scratch"),
                 "czt scratch");
         X (1).Im := D.From (Inf);
         Pr.Czt (X, 0.0, 0.1, Y, Zs, St);
         Assert (St.Failed and then Name_Is (St.Err, "x"), "x not finite");
         --  Extreme values give no exception.
         X := [others => (Re => D.From (Real'Last / 4.0), Im => D.Ty.Zero)];
         Pr.Czt (X, Real'Last / 4.0, Real'Last / 4.0, Y, Zs, St);
         Pr.Convolve ([0 => D.From (Real'Last / 4.0)],
                      [0 => D.From (Real'Last / 4.0)],
                      O (0 .. 0), Sc, St);
         Assert (Pr.Convolve_Scratch_Len (U64'Last, 2).Failed,
                 "convolve scratch overflow");
         Assert (Pr.Czt_Scratch_Len (U64'Last, U64'Last).Failed,
                 "czt scratch overflow");
         Assert (Pr.Czt_Scratch_Len (0, 3).Failed
                 and then Pr.Convolve_Scratch_Len (2, 0).Failed,
                 "empty scratch length");
      end Port_Product_Errors;

      procedure Port_Convolve_U;

      procedure Port_Convolve_U is
         Bad : Boolean := False;
         Cases : constant array (1 .. 5, 1 .. 2) of Natural :=
           [[1, 1], [3, 5], [16, 9], [20, 7], [33, 40]];
      begin
         --  convolve_u_matches_the_direct_sum_of_squares
         for C in Cases'Range (1) loop
            declare
               N : constant Natural := Cases (C, 1);
               M : constant Natural := Cases (C, 2);
               A : constant D.Double_Array := Reals (N, 11 + U64 (N));
               B : constant D.Double_Array := Reals (M, 12 + U64 (M));
               Sa : constant Pr.Real_Array := Positive_List (N, 13);
               Sb : constant Pr.Real_Array := Positive_List (M, 14);
               O, Plain : D.Double_Array (0 .. N + M - 2) :=
                 [others => D.Ty.Zero];
               Var : Pr.Real_Array (0 .. N + M - 2) := [others => 0.0];
               Sc : D.Complex_Array := Conv_Scratch (N, M);
               St : Pr.Status;
            begin
               Pr.Convolve_U (A, B, Sa, Sb, O, Var, Sc, St);
               Bad := Bad or else St.Failed;
               Pr.Convolve (A, B, Plain, Sc, St);
               Bad := Bad or else St.Failed or else O /= Plain;
               for K in Var'Range loop
                  declare
                     E : Real := 0.0;
                  begin
                     for I in 0 .. N - 1 loop
                        if K >= I and then K - I < M then
                           declare
                              J : constant Natural := K - I;
                              Xv : constant Real := A (I).Hi;
                              Yv : constant Real := B (J).Hi;
                           begin
                              E := E + Sa (I) * Sa (I) * Yv * Yv
                                + Xv * Xv * Sb (J) * Sb (J)
                                + Sa (I) * Sa (I) * Sb (J) * Sb (J);
                           end;
                        end if;
                     end loop;
                     Bad := Bad or else not
                       (abs (Var (K) - E) <=
                          (if Single then 1.0E-3 else 1.0E-12) * E);
                  end;
               end loop;
               --  One value for all samples, and zeros.
               Pr.Convolve_U (A, B, [0.0], [0.0], O, Var, Sc, St);
               Bad := Bad or else St.Failed;
               for V of Var loop
                  Bad := Bad or else V /= 0.0;
               end loop;
               Pr.Convolve_U (A, B, [0.25], Sb, O, Var, Sc, St);
               Bad := Bad or else St.Failed;
            end;
         end loop;
         Assert (not Bad, "convolve_u matches the direct sum of squares");
      end Port_Convolve_U;

      procedure Port_Czt_U;

      procedure Port_Czt_U is
         N     : constant := 13;
         Count : constant := 20;
         X     : constant D.Complex_Array := Complexes (N, 5);
         Pos   : constant D.Double_Array := Reals (2 * N, 6);
         Sd    : D.Pair_Array (0 .. N - 1);
         Start : constant Real := 0.125;
         Step  : constant Real := 1.0 / 64.0;
         O, Plain : D.Complex_Array (0 .. Count - 1) := [others => Zero];
         Var   : D.Variance_Array (0 .. Count - 1);
         Sc    : D.Complex_Array := Czt_Scratch (N, Count);
         St    : Pr.Status;
         Bad   : Boolean := False;
         Tol   : constant Real := (if Single then 1.0E-3 else 1.0E-12);
      begin
         --  czt_u_matches_the_direct_sum_of_squares
         for J in Sd'Range loop
            Sd (J) := [abs Pos (2 * J).Hi + 0.01, abs Pos (2 * J + 1).Hi + 0.01];
         end loop;
         Pr.Czt_U (X, Start, Step, Sd, O, Var, Sc, St);
         Assert (not St.Failed, "czt_u");
         Pr.Czt (X, Start, Step, Plain, Sc, St);
         Assert (not St.Failed and then O = Plain, "czt_u has the bits of czt");
         for K in Var'Range loop
            declare
               Re, Im, Cov : Real := 0.0;
            begin
               for J in Sd'Range loop
                  declare
                     --  The kernel e**(-2 pi i (8 j + j k) / 64).
                     W : constant D.Complex_Double :=
                       Tu.Unit (64 * 64 - (U64 (8 * J + J * K)) mod 64, 64).Value;
                     C : constant Real := W.Re.Hi;
                     S : constant Real := W.Im.Hi;
                     P : constant Real := Sd (J) (0) * Sd (J) (0);
                     Q : constant Real := Sd (J) (1) * Sd (J) (1);
                  begin
                     Re := Re + C * C * P + S * S * Q;
                     Im := Im + S * S * P + C * C * Q;
                     Cov := Cov + C * S * (P - Q);
                  end;
               end loop;
               Bad := Bad or else not
                 (abs (Var (K).Re - Re) <= Tol * Re
                  and then abs (Var (K).Im - Im) <= Tol * Im
                  and then abs (Var (K).Cov - Cov) <= Tol * (Re + Im));
            end;
         end loop;
         Assert (not Bad, "czt_u variances");
         Pr.Czt_U (X, Start, Step, [[0.0, 0.0]], O, Var, Sc, St);
         Assert (not St.Failed, "czt_u zeros");
         for V of Var loop
            Assert (V.Re = 0.0 and V.Im = 0.0 and V.Cov = 0.0, "zero variance");
         end loop;
      end Port_Czt_U;

      procedure Port_Bad_Std;

      procedure Port_Bad_Std is
         A  : constant D.Double_Array := Reals (3, 1);
         B  : constant D.Double_Array := Reals (4, 2);
         O  : D.Double_Array (0 .. 5) := [others => D.Ty.Zero];
         Var : Pr.Real_Array (0 .. 5) := [others => 0.0];
         Sc : D.Complex_Array := Conv_Scratch (3, 4);
         St : Pr.Status;
         Ok : constant Pr.Real_Array := [0.1];
         Inf : constant Real := Real'Last * Real'Value ("2.0");
         Bads : constant array (1 .. 4) of Pr.Real_Array (0 .. 1) :=
           [[-1.0, -1.0], [Inf - Inf, 0.0], [Inf, 0.0], [0.1, 0.2]];
         X  : constant D.Complex_Array := Complexes (4, 3);
         Y  : D.Complex_Array (0 .. 3) := [others => Zero];
         V  : D.Variance_Array (0 .. 3);
         Zs : D.Complex_Array := Czt_Scratch (4, 4);
      begin
         --  bad_std_dev_names_std_dev
         for I in 1 .. 4 loop
            declare
               Bad : constant Pr.Real_Array :=
                 (if I = 4 then Bads (I) else Bads (I) (0 .. 0));
            begin
               Pr.Convolve_U (A, B, Bad, Ok, O, Var, Sc, St);
               Assert (St.Failed and then Name_Is (St.Err, "std_dev_a"),
                       "bad std_dev_a");
               Pr.Convolve_U (A, B, Ok, Bad, O, Var, Sc, St);
               Assert (St.Failed and then Name_Is (St.Err, "std_dev_b"),
                       "bad std_dev_b");
            end;
         end loop;
         Pr.Convolve_U (A, B, Ok, Ok, O (0 .. 4), Var, Sc, St);
         Assert (St.Failed and then Name_Is (St.Err, "out"), "out first");
         Pr.Convolve_U (A, B, Ok, Ok, O, Var (0 .. 4), Sc, St);
         Assert (St.Failed and then Name_Is (St.Err, "variance"), "variance");
         for I in 1 .. 4 loop
            declare
               Bad : constant D.Pair_Array :=
                 (case I is
                    when 1 => [[-1.0, 0.0]],
                    when 2 => [[0.0, Inf - Inf]],
                    when 3 => [[Inf, 0.0]],
                    when others => [[0.1, 0.1], [0.1, 0.1], [0.1, 0.1]]);
            begin
               Pr.Czt_U (X, 0.0, 0.1, Bad, Y, V, Zs, St);
               Assert (St.Failed and then Name_Is (St.Err, "std_dev"),
                       "czt_u bad std_dev");
            end;
         end loop;
      end Port_Bad_Std;

      procedure Port_Products is
      begin
         Port_Convolve;
         Port_Czt;
         Port_Product_Errors;
         Port_Convolve_U;
         Port_Czt_U;
         Port_Bad_Std;
      end Port_Products;

      --  A kernel that is large at the centre, so its spectrum has no zero.
      function Kernel (N : Natural; Seed : U64) return D.Double_Array;

      function Kernel (N : Natural; Seed : U64) return D.Double_Array is
         R : D.Double_Array (0 .. N - 1);
      begin
         State := Seed;
         for I in R'Range loop
            declare
               V : constant Real := (if I = 0 then 3.0 * Real (N) else 0.0);
               A : constant Real := Random;
               B : constant Real := Random * 1.0E-17;
            begin
               R (I) := D.New_Double (V + A, B);
            end;
         end loop;
         return R;
      end Kernel;

      procedure Port_Unfold_Values;

      procedure Port_Unfold_Values is
         Lengths : constant array (1 .. 10) of Positive :=
           [1, 2, 3, 5, 7, 12, 17, 30, 33, 50];
         Bad : Boolean := False;
      begin
         --  convolution_of_the_result_with_h_gives_y_back
         for N of Lengths loop
            declare
               H : constant D.Double_Array := Kernel (N, 11 + U64 (N));
               Y : constant D.Double_Array := Reals (N, 99 + U64 (N));
               O : D.Double_Array (0 .. N - 1) := [others => D.Ty.Zero];
               Sc : D.Complex_Array := Dec_Scratch (N);
               F : Un.Factor_Result;
            begin
               Un.Deconvolve (Y, H, O, Sc, F);
               Bad := Bad or else F.Failed;
               if not F.Failed then
                  for K in 0 .. N - 1 loop
                     declare
                        Acc : D.Double_Double := D.Ty.Zero;
                        L : constant Long_Float :=
                          (if Single then 2.0 ** (-10) * Long_Float (F.Factor)
                             * Long_Float (N)
                           else Long_Float (F.Factor) * 2.0 ** (-95) * 4.0
                             * Long_Float (N * N));
                     begin
                        for I in 0 .. N - 1 loop
                           Acc := Acc + H ((K + N - I) mod N) * O (I);
                        end loop;
                        Bad := Bad or else not
                          (Gap (Acc, Long_Float (Y (K).Hi), Long_Float (Y (K).Lo)) <= L);
                     end;
                  end loop;
               end if;
            end;
         end loop;
         Assert (not Bad, "deconvolve then circular convolution gives y");
      end Port_Unfold_Values;

      procedure Port_Linear_Circular;

      procedure Port_Linear_Circular is
         N : constant := 8;
         H : constant D.Double_Array := Kernel (N, 5);
         X : constant D.Double_Array := Kernel (N, 6);
         Lin : D.Double_Array (0 .. 2 * N - 2) := [others => D.Ty.Zero];
         Sc : D.Complex_Array := Conv_Scratch (N, N);
         Wrapped, O : D.Double_Array (0 .. N - 1) := [others => D.Ty.Zero];
         St : Pr.Status;
         F : Un.Factor_Result;
         Dc : D.Complex_Array := Dec_Scratch (N);
      begin
         --  linear_convolve_agrees_with_the_circular_form
         Pr.Convolve (H, X, Lin, Sc, St);
         Assert (not St.Failed, "convolve");
         for K in Wrapped'Range loop
            Wrapped (K) := Lin (K) + (if K + N <= Lin'Last then Lin (K + N)
                                      else D.Ty.Zero);
         end loop;
         Un.Deconvolve (Wrapped, H, O, Dc, F);
         Assert (not F.Failed, "deconvolve");
         for K in O'Range loop
            Assert (Gap (O (K), Long_Float (X (K).Hi), Long_Float (X (K).Lo))
                    < (if Single then 1.0E-3 else 1.0E-25),
                    "linear equals circular");
         end loop;
      end Port_Linear_Circular;

      procedure Port_Unfold_Errors;

      procedure Port_Unfold_Errors is
         H  : constant D.Double_Array := Kernel (4, 1);
         Y  : constant D.Double_Array := Kernel (4, 2);
         O  : D.Double_Array (0 .. 3) := [others => D.From (7.0)];
         Sc : D.Complex_Array := Dec_Scratch (4);
         F  : Un.Factor_Result;
         Inf : constant Real := Real'Last * Real'Value ("2.0");
         Empty_D : constant D.Double_Array (1 .. 0) := [others => D.Ty.Zero];
         Zero4 : constant D.Double_Array (0 .. 3) := [others => D.Ty.Zero];
         Ones  : constant D.Double_Array (0 .. 3) := [others => D.Ty.One];
         Bad : D.Double_Array := Y;
         Bad_H : D.Double_Array := H;
         Var : Pr.Real_Array (0 .. 3) := [others => 0.0];
         Bad_Std : constant array (1 .. 5) of Pr.Real_Array (0 .. 3) :=
           [[-1.0, 0.0, 0.0, 0.0], [Inf - Inf, 0.0, 0.0, 0.0],
            [Inf, Inf, Inf, Inf], [1.0, 1.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0]];
         Lens : constant array (1 .. 5) of Natural := [1, 1, 4, 2, 0];
      begin
         --  errors_name_the_argument_and_nothing_panics
         Un.Deconvolve (Empty_D, H, O, Sc, F);
         Assert (F.Failed and then Name_Is (F.Err, "y"), "y empty");
         Un.Deconvolve (Y, Empty_D, O, Sc, F);
         Assert (F.Failed and then Name_Is (F.Err, "h"), "h empty");
         Un.Deconvolve (Y, H (0 .. 2), O, Sc, F);
         Assert (F.Failed and then Name_Is (F.Err, "h"), "h length");
         Un.Deconvolve (Y, H, O (0 .. 2), Sc, F);
         Assert (F.Failed and then Name_Is (F.Err, "out"), "out length");
         Un.Deconvolve (Y, H, O, Sc (Sc'First .. Sc'First + 3), F);
         Assert (F.Failed and then Name_Is (F.Err, "scratch"), "scratch");
         Bad (1) := D.From (Inf - Inf);
         Un.Deconvolve (Bad, H, O, Sc, F);
         Assert (F.Failed and then Name_Is (F.Err, "y"), "y not finite");
         Bad_H (2) := D.From (Inf);
         Un.Deconvolve (Y, Bad_H, O, Sc, F);
         Assert (F.Failed and then Name_Is (F.Err, "h"), "h not finite");
         Assert (Un.Deconvolve_Scratch_Len (0).Failed, "scratch len 0");
         --  a_zero_in_the_spectrum_of_h_names_h
         Un.Deconvolve (Y, Zero4, O, Sc, F);
         Assert (F.Failed and then Name_Is (F.Err, "h"), "zero spectrum");
         for V of O loop
            Assert (V.Hi = 7.0, "out unchanged");
         end loop;
         Un.Deconvolve (Y, Ones, O, Sc, F);
         Assert (F.Failed and then Name_Is (F.Err, "h"), "ones spectrum");
         --  a_bad_std_dev_names_std_dev
         for I in Bad_Std'Range loop
            Un.Deconvolve_U
              (Y, H, Bad_Std (I) (0 .. Lens (I) - 1), O, Var, Sc, F);
            Assert (F.Failed and then Name_Is (F.Err, "std_dev"),
                    "bad std_dev" & Integer'Image (I));
         end loop;
         Un.Deconvolve_U (Y, H, [1.0], O, Var (0 .. 2), Sc, F);
         Assert (F.Failed and then Name_Is (F.Err, "variance"), "variance");
      end Port_Unfold_Errors;

      procedure Port_Unfold_Variance;

      procedure Port_Unfold_Variance is
         Lengths : constant array (1 .. 6) of Positive := [1, 2, 5, 8, 13, 24];
      begin
         --  variances_agree_with_the_direct_sum_and_values_have_the_same_bits
         for N of Lengths loop
            declare
               H  : constant D.Double_Array := Kernel (N, 40 + U64 (N));
               Y  : constant D.Double_Array := Kernel (N, 80 + U64 (N));
               Sd : constant Pr.Real_Array := Positive_List (N, 7 + U64 (N));
               Plain, With_U : D.Double_Array (0 .. N - 1) :=
                 [others => D.Ty.Zero];
               Var : Pr.Real_Array (0 .. N - 1) := [others => 0.0];
               Sc : D.Complex_Array := Dec_Scratch (N);
               F1, F2 : Un.Factor_Result;
               G : array (0 .. N - 1, 0 .. N - 1) of Real;
            begin
               Un.Deconvolve (Y, H, Plain, Sc, F1);
               Un.Deconvolve_U (Y, H, Sd, With_U, Var, Sc, F2);
               Assert (not F1.Failed and then not F2.Failed
                       and then F1.Factor = F2.Factor, "same factor");
               Assert (Plain = With_U, "same bits");
               --  The kernel g of the map y -> x: the response to a unit sample.
               for J in 0 .. N - 1 loop
                  declare
                     U : D.Double_Array (0 .. N - 1) := [others => D.Ty.Zero];
                     R : D.Double_Array (0 .. N - 1) := [others => D.Ty.Zero];
                  begin
                     U (J) := D.Ty.One;
                     Un.Deconvolve (U, H, R, Sc, F1);
                     for K in 0 .. N - 1 loop
                        G (J, K) := R (K).Hi;
                     end loop;
                  end;
               end loop;
               for K in 0 .. N - 1 loop
                  declare
                     Direct : Real := 0.0;
                  begin
                     for J in 0 .. N - 1 loop
                        Direct := Direct + (G (J, K) * Sd (J)) ** 2;
                     end loop;
                     Assert (abs (Var (K) - Direct) <=
                               (if Single then 1.0E-2 else 1.0E-9) * Direct
                                 + 1.0E-30,
                             "deconvolve_u variance");
                  end;
               end loop;
               Un.Deconvolve_U (Y, H, [0.0], With_U, Var, Sc, F2);
               for V of Var loop
                  Assert (V = 0.0, "zero std_dev");
               end loop;
            end;
         end loop;
      end Port_Unfold_Variance;

      procedure Port_Unfold is
      begin
         Port_Unfold_Values;
         Port_Linear_Circular;
         Port_Unfold_Errors;
         Port_Unfold_Variance;
      end Port_Unfold;
   end Checks;

   package DL is new Ricemath_Xprec_Fft.Double_Doubles (Long_Float);
   package PL is new Ricemath_Xprec_Fft.Products (DL);
   package UL is new Ricemath_Xprec_Fft.Unfold (DL, PL);
   package CL is new Checks (DL, PL, UL, False);

   package DF is new Ricemath_Xprec_Fft.Double_Doubles (Float);
   package PF is new Ricemath_Xprec_Fft.Products (DF);
   package UF is new Ricemath_Xprec_Fft.Unfold (DF, PF);
   package CF is new Checks (DF, PF, UF, True);

   overriding function Name (T : Products_Unfold_Tests)
      return AUnit.Message_String
   is (AUnit.Format ("Products and Unfold"));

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
      CL.Port_Products;
      CL.Port_Unfold;
      CF.Port_Products;
      CF.Port_Unfold;
   end Test_Ports;

   overriding procedure Register_Tests (T : in out Products_Unfold_Tests) is
   begin
      Reg.Register_Routine (T, Test_Replay_F64'Unrestricted_Access, "Replay f64");
      Reg.Register_Routine (T, Test_Replay_F32'Unrestricted_Access, "Replay f32");
      Reg.Register_Routine (T, Test_Ports'Unrestricted_Access, "Ports of the Rust tests");
   end Register_Tests;

end Test_Products_Unfold;
