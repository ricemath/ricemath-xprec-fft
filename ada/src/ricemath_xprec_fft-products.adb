with Ricemath_Xprec_Fft.Floats;
with Ricemath_Xprec_Fft.Fourier;
with Ricemath_Xprec_Fft.Turn;

package body Ricemath_Xprec_Fft.Products
  with SPARK_Mode => Off
is
   use D;
   use type U64;

   package Fo is new Ricemath_Xprec_Fft.Fourier (D);
   package Tn is new Ricemath_Xprec_Fft.Turn (D);
   package Fl is new Ricemath_Xprec_Fft.Floats (Real);

   subtype DD is D.Double_Double;
   subtype CD is D.Complex_Double;
   subtype CA is D.Complex_Array;

   Zero : constant CD := (others => D.Ty.Zero);

   Table : constant U64 := 2**30;
   --  The number of steps of the table of phases.

   Tau_Hi : constant Long_Float := 6.283_185_307_179_586_2;
   Tau_Lo : constant Long_Float := 2.449_293_598_294_706_4e-16;

   function Two_Pi return DD
   is (D.New_Double (Real (Tau_Hi), Real (Tau_Lo)));
   --  2 pi as a double-double.

   function Cmul (A, B : CD) return CD
   is (Re => A.Re * B.Re - A.Im * B.Im, Im => A.Re * B.Im + A.Im * B.Re);

   function Conj (A : CD) return CD
   is (Re => A.Re, Im => -A.Im);

   function Real_Of (V : DD) return CD
   is (Re => V, Im => D.Ty.Zero);

   function From_U64 (V : U64) return DD
   is (D.From (Real (V / 4_294_967_296))
       * D.From (4_294_967_296.0)
       + D.From (Real (V mod 4_294_967_296)));
   --  The double-double of an integer.

   function Empty (Name : String) return Error
   is (Kind         => Invalid_Input,
       Input_Name   => To_Text (Name),
       Input_Reason => To_Text ("must not be empty"));

   function Overflow_Of (Name : String) return Error
   is (Kind => Overflow, Function_Name => To_Text (Name));

   function Clamp (V : U64) return Natural
   is (if V > U64 (Natural'Last) then Natural'Last else Natural (V));

   function Length_Err (Name : String; Found, Expected : U64) return Error
   is (Kind        => Length,
       Length_Name => To_Text (Name),
       Expected    => Clamp (Expected),
       Found       => Clamp (Found));

   function Fail (E : Error) return Status
   is (Failed => True, Err => E);

   Ok : constant Status := (Failed => False);

   function Len_Fail (E : Error) return Length_Result
   is (Failed => True, Err => E);

   --  The size of the power of 2 for a convolution with Len outputs.
   function Pad_Len (Len : U64) return Length_Result;

   function Pad_Len (Len : U64) return Length_Result is
      P : U64 := 1;
   begin
      if Len > 2**63 then
         return Len_Fail (Overflow_Of ("pad_len"));
      end if;
      while P < Len loop
         P := P * 2;
      end loop;
      return (Failed => False, Length => P);
   end Pad_Len;

   function Core_Scratch (Len : U64; Name : String) return Length_Result;

   function Core_Scratch (Len : U64; Name : String) return Length_Result is
      L : constant Length_Result := Pad_Len (Len);
   begin
      if L.Failed or else L.Length > U64'Last / 4 then
         return Len_Fail (Overflow_Of (Name));
      end if;
      declare
         F : constant Fo.Length_Result := Fo.Fft_Scratch_Len (L.Length);
      begin
         if F.Failed or else F.Length > U64'Last - 3 * L.Length then
            return Len_Fail (Overflow_Of (Name));
         end if;
         return (Failed => False, Length => 3 * L.Length + F.Length);
      end;
   end Core_Scratch;

   --  Rule: 3 L + Fft_Scratch_Len (L), L the power of 2 above n + m - 1.
   function Convolve_Scratch_Len (N, M : U64) return Length_Result is
   begin
      if N = 0 then
         return Len_Fail (Empty ("n"));
      elsif M = 0 then
         return Len_Fail (Empty ("m"));
      elsif N > U64'Last - M then
         return Len_Fail (Overflow_Of ("convolve_scratch_len"));
      end if;
      return Core_Scratch (N + M - 1, "convolve_scratch_len");
   end Convolve_Scratch_Len;

   --  Rule: the same with L above n + count + n - 2.
   function Czt_Scratch_Len (N, Count : U64) return Length_Result is
   begin
      if N = 0 then
         return Len_Fail (Empty ("n"));
      elsif Count = 0 then
         return Len_Fail (Empty ("count"));
      elsif N > U64'Last / 4 or else Count > U64'Last / 4 then
         return Len_Fail (Overflow_Of ("czt_scratch_len"));
      end if;
      return Core_Scratch (N + Count + N - 2, "czt_scratch_len");
   end Czt_Scratch_Len;

   function Check_Scratch (Need : U64; Scratch : CA) return Status
   is (if U64 (Scratch'Length) < Need
       then Fail (Length_Err ("scratch", U64 (Scratch'Length), Need))
       else Ok);

   function Check_Real (Name : String; X : D.Double_Array) return Status;

   function Check_Real (Name : String; X : D.Double_Array) return Status is
   begin
      if X'Length = 0 then
         return Fail (Empty (Name));
      end if;
      for V of X loop
         if not D.Is_Finite (V) then
            return
              Fail
                ((Kind         => Invalid_Input,
                  Input_Name   => To_Text (Name),
                  Input_Reason => To_Text ("must be finite")));
         end if;
      end loop;
      return Ok;
   end Check_Real;

   function Check_Len (Name : String; Found, Expected : U64) return Status
   is (if Found = Expected
       then Ok
       else Fail (Length_Err (Name, Found, Expected)));

   --  Checks that Std_Dev has 1 or N items, each finite and not negative.
   function Check_Std_Real
     (Name : String; Std_Dev : Real_Array; N : Natural) return Status;

   function Check_Std_Real
     (Name : String; Std_Dev : Real_Array; N : Natural) return Status is
   begin
      if Std_Dev'Length /= 1 and then Std_Dev'Length /= N then
         return Fail (Length_Err (Name, U64 (Std_Dev'Length), U64 (N)));
      end if;
      for S of Std_Dev loop
         if not (D.Is_Finite (S) and then S >= 0.0) then
            return
              Fail
                ((Kind         => Invalid_Input,
                  Input_Name   => To_Text (Name),
                  Input_Reason =>
                    To_Text ("must be finite and not negative")));
         end if;
      end loop;
      return Ok;
   end Check_Std_Real;

   function Std_Real (Std_Dev : Real_Array; J : Natural) return Real
   is (if J < Std_Dev'Length
       then Std_Dev (Std_Dev'First + J)
       elsif Std_Dev'Length > 0
       then Std_Dev (Std_Dev'First)
       else 0.0);

   function Std_At (Std_Dev : D.Pair_Array; J : Natural) return D.Pair
   is (if J < Std_Dev'Length
       then Std_Dev (Std_Dev'First + J)
       elsif Std_Dev'Length > 0
       then Std_Dev (Std_Dev'First)
       else [0.0, 0.0]);

   function Pad (Len : Natural) return Natural
   is (Natural (Pad_Len (U64 (Len)).Length));
   --  Only called after the scratch length check, so it does not fail.

   --  The linear convolution of two sample lists. The caller wrote the La
   --  samples of the first list at Scratch (S0 ..) and the Lb samples of
   --  the second at Scratch (S0 + 2 L ..). The result is in
   --  Scratch (S0 .. S0 + La + Lb - 2).
   procedure Conv_Core
     (La, Lb        : Natural;
      Scratch       : in out CA;
      Function_Name : String;
      Result        : out Status);

   procedure Conv_Core
     (La, Lb        : Natural;
      Scratch       : in out CA;
      Function_Name : String;
      Result        : out Status)
   is
      L    : constant Natural := Pad (La + Lb - 1);
      S0   : constant Natural := Scratch'First;
      Pa   : CA renames Scratch (S0 .. S0 + L - 1);
      Tmp  : CA renames Scratch (S0 + L .. S0 + 2 * L - 1);
      Pb   : CA renames Scratch (S0 + 2 * L .. S0 + 3 * L - 1);
      Rest : CA renames Scratch (S0 + 3 * L .. Scratch'Last);
      St   : Fo.Status;
   begin
      for I in La .. L - 1 loop
         Pa (S0 + I) := Zero;
      end loop;
      for I in Lb .. L - 1 loop
         Pb (S0 + 2 * L + I) := Zero;
      end loop;
      Result := Fail (Overflow_Of (Function_Name));
      Fo.Fft (Pa, Fo.Forward, Tmp, Rest, St);
      if St.Failed then
         return;
      end if;
      Fo.Fft (Pb, Fo.Forward, Pa, Rest, St);
      if St.Failed then
         return;
      end if;
      for I in 0 .. L - 1 loop
         Pb (S0 + 2 * L + I) := Cmul (Tmp (S0 + L + I), Pa (S0 + I));
      end loop;
      Fo.Fft (Pb, Fo.Inverse, Pa, Rest, St);
      if not St.Failed then
         Result := Ok;
      end if;
   end Conv_Core;

   --  The result is Output = conv (a, b); Output holds Re of the first
   --  A'Length + B'Length - 1 items of the scratch.
   procedure Convolve
     (A       : D.Double_Array;
      B       : D.Double_Array;
      Output  : in out D.Double_Array;
      Scratch : in out D.Complex_Array;
      Result  : out Status)
   is
      N    : constant Natural := A'Length;
      M    : constant Natural := B'Length;
      S0   : constant Natural := Scratch'First;
      Need : Length_Result;
   begin
      Result := Check_Real ("a", A);
      if Result.Failed then
         return;
      end if;
      Result := Check_Real ("b", B);
      if Result.Failed then
         return;
      end if;
      Need := Convolve_Scratch_Len (U64 (N), U64 (M));
      if Need.Failed then
         Result := Fail (Need.Err);
         return;
      end if;
      Result := Check_Len ("out", U64 (Output'Length), U64 (N + M - 1));
      if Result.Failed then
         return;
      end if;
      Result := Check_Scratch (Need.Length, Scratch);
      if Result.Failed then
         return;
      end if;
      declare
         L : constant Natural := Pad (N + M - 1);
      begin
         for I in 0 .. N - 1 loop
            Scratch (S0 + I) := Real_Of (A (A'First + I));
         end loop;
         for I in 0 .. M - 1 loop
            Scratch (S0 + 2 * L + I) := Real_Of (B (B'First + I));
         end loop;
      end;
      Conv_Core (N, M, Scratch, "convolve", Result);
      if Result.Failed then
         return;
      end if;
      for K in 0 .. Output'Length - 1 loop
         Output (Output'First + K) := Scratch (S0 + K).Re;
      end loop;
   end Convolve;

   procedure Convolve_U
     (A         : D.Double_Array;
      B         : D.Double_Array;
      Std_Dev_A : Real_Array;
      Std_Dev_B : Real_Array;
      Output    : in out D.Double_Array;
      Variance  : in out Real_Array;
      Scratch   : in out D.Complex_Array;
      Result    : out Status)
   is
      N    : constant Natural := A'Length;
      M    : constant Natural := B'Length;
      S0   : constant Natural := Scratch'First;
      Need : Length_Result;

      function Sq (V : DD) return DD
      is (V * V);

      function Sa (I : Natural) return DD
      is (Sq (D.From (Std_Real (Std_Dev_A, I))));

      function Sb (I : Natural) return DD
      is (Sq (D.From (Std_Real (Std_Dev_B, I))));

      procedure Term (Which : Positive);
      --  Fills the two lists of one term of the variance and convolves.

      procedure Term (Which : Positive) is
         L : constant Natural := Pad (N + M - 1);
      begin
         for I in 0 .. N - 1 loop
            Scratch (S0 + I) :=
              Real_Of (if Which = 2 then Sq (A (A'First + I)) else Sa (I));
         end loop;
         for I in 0 .. M - 1 loop
            Scratch (S0 + 2 * L + I) :=
              Real_Of (if Which = 1 then Sq (B (B'First + I)) else Sb (I));
         end loop;
         Conv_Core (N, M, Scratch, "convolve_u", Result);
         if not Result.Failed then
            for K in 0 .. Variance'Length - 1 loop
               Variance (Variance'First + K) :=
                 Variance (Variance'First + K)
                 + Real'Max (Scratch (S0 + K).Re.Hi, 0.0);
            end loop;
         end if;
      end Term;
   begin
      Result := Check_Real ("a", A);
      if Result.Failed then
         return;
      end if;
      Result := Check_Real ("b", B);
      if Result.Failed then
         return;
      end if;
      Need := Convolve_Scratch_Len (U64 (N), U64 (M));
      if Need.Failed then
         Result := Fail (Need.Err);
         return;
      end if;
      Result := Check_Len ("out", U64 (Output'Length), U64 (N + M - 1));
      if not Result.Failed then
         Result :=
           Check_Len ("variance", U64 (Variance'Length), U64 (N + M - 1));
      end if;
      if not Result.Failed then
         Result := Check_Std_Real ("std_dev_a", Std_Dev_A, N);
      end if;
      if not Result.Failed then
         Result := Check_Std_Real ("std_dev_b", Std_Dev_B, M);
      end if;
      if not Result.Failed then
         Result := Check_Scratch (Need.Length, Scratch);
      end if;
      if Result.Failed then
         return;
      end if;
      Convolve (A, B, Output, Scratch, Result);
      if Result.Failed then
         return;
      end if;
      Variance := [others => 0.0];
      for Which in 1 .. 3 loop
         Term (Which);
         exit when Result.Failed;
      end loop;
   end Convolve_U;

   --  e**(2 pi i t) for a double-double t in cycles. The phase is cut to
   --  a table of 2**30 steps; the rest runs a Taylor series.
   function Expi (T : DD) return CD;

   function Expi (T : DD) return CD is
      Whole : constant Real := Fl.Floor (T.Hi);
      R     : DD := T - D.From (Whole);
      Bits  : Real;
      Index : U64 := 0;
   begin
      if R.Hi < 0.0 then
         R := R + D.Ty.One;
      end if;
      if R.Hi >= 1.0 then
         R := R - D.Ty.One;
      end if;
      --  The table index: the first 30 bits of R, read exactly.
      Bits := R.Hi;
      for Unused in 1 .. 30 loop
         Bits := Bits * 2.0;
         Index := Index * 2;
         if Bits >= 1.0 then
            Index := Index + 1;
            Bits := Bits - 1.0;
         end if;
      end loop;
      declare
         Rest     : constant DD := R - From_U64 (Index) / From_U64 (Table);
         Unit     : constant Tn.Unit_Result := Tn.Unit (Index, Table);
         Base     : constant CD := (if Unit.Failed then Zero else Unit.Value);
         Z        : constant DD := Rest * Two_Pi;
         Z2       : constant DD := Z * Z;
         Cos_V    : DD := D.Ty.One;
         Sin_V    : DD := Z;
         Cos_Term : DD := D.Ty.One;
         Sin_Term : DD := Z;
      begin
         --  Taylor series of e**(i z) with a small z.
         for I in 1 .. 8 loop
            declare
               C : constant Real := Real ((2 * I - 1) * (2 * I));
               S : constant Real := Real ((2 * I) * (2 * I + 1));
            begin
               Cos_Term := (-(Cos_Term * Z2)) / D.From (C);
               Sin_Term := (-(Sin_Term * Z2)) / D.From (S);
               Cos_V := Cos_V + Cos_Term;
               Sin_V := Sin_V + Sin_Term;
            end;
         end loop;
         return Cmul (Base, (Re => Cos_V, Im => Sin_V));
      end;
   end Expi;

   --  e**(-pi i step m**2), with m**2 step / 2 reduced modulo 1.
   function Chirp (Step : Real; M : Natural) return CD;

   function Chirp (Step : Real; M : Natural) return CD is
      Mv : constant DD := From_U64 (U64 (M));
      T  : constant DD := (Mv * Mv) * D.From (Step * 0.5);
   begin
      return Expi (-T);
   end Chirp;

   --  e**(-2 pi i j start).
   function Shift (Start : Real; J : Natural) return CD
   is (Expi (-(From_U64 (U64 (J)) * D.From (Start))));

   --  The chirp z-transform of the N samples that the caller wrote at
   --  Scratch (S0 ..). The Count results are in Scratch (S0 .. S0 + Count - 1).
   procedure Czt_Core
     (N, Count      : Natural;
      Start, Step   : Real;
      Scratch       : in out CA;
      Function_Name : String;
      Result        : out Status);

   procedure Czt_Core
     (N, Count      : Natural;
      Start, Step   : Real;
      Scratch       : in out CA;
      Function_Name : String;
      Result        : out Status)
   is
      Lb : constant Natural := N + Count - 1;
      L  : constant Natural := Pad (N + Lb - 1);
      S0 : constant Natural := Scratch'First;
   begin
      for J in 0 .. N - 1 loop
         Scratch (S0 + J) :=
           Cmul (Scratch (S0 + J), Cmul (Shift (Start, J), Chirp (Step, J)));
      end loop;
      for T in 0 .. Lb - 1 loop
         Scratch (S0 + 2 * L + T) := Conj (Chirp (Step, abs (T - (N - 1))));
      end loop;
      Conv_Core (N, Lb, Scratch, Function_Name, Result);
      if Result.Failed then
         return;
      end if;
      for K in 0 .. Count - 1 loop
         Scratch (S0 + K) := Cmul (Chirp (Step, K), Scratch (S0 + K + N - 1));
      end loop;
   end Czt_Core;

   function Hi_Of (V : DD) return Real
   is (V.Hi);

   function Check_Complex (X : CA) return Status;

   function Check_Complex (X : CA) return Status is
   begin
      if X'Length = 0 then
         return Fail (Empty ("x"));
      end if;
      for V of X loop
         if not (D.Is_Finite (V.Re) and then D.Is_Finite (V.Im)) then
            return
              Fail
                ((Kind         => Invalid_Input,
                  Input_Name   => To_Text ("x"),
                  Input_Reason => To_Text ("must be finite")));
         end if;
      end loop;
      return Ok;
   end Check_Complex;

   function Not_Finite (Name : String) return Status
   is (Fail
         ((Kind         => Invalid_Input,
           Input_Name   => To_Text (Name),
           Input_Reason => To_Text ("must be finite"))));

   function Check_Czt
     (X_Len : Natural; Start, Step : Real; Out_Len : Natural; Scratch : CA)
      return Status;

   function Check_Czt
     (X_Len : Natural; Start, Step : Real; Out_Len : Natural; Scratch : CA)
      return Status is
   begin
      if not D.Is_Finite (Start) then
         return Not_Finite ("start");
      elsif not D.Is_Finite (Step) then
         return Not_Finite ("step");
      elsif Out_Len = 0 then
         return Fail (Empty ("out"));
      end if;
      declare
         Need : constant Length_Result :=
           Czt_Scratch_Len (U64 (X_Len), U64 (Out_Len));
      begin
         if Need.Failed then
            return Fail (Need.Err);
         end if;
         return Check_Scratch (Need.Length, Scratch);
      end;
   end Check_Czt;

   procedure Czt
     (X       : D.Complex_Array;
      Start   : Real;
      Step    : Real;
      Output  : in out D.Complex_Array;
      Scratch : in out D.Complex_Array;
      Result  : out Status)
   is
      S0 : constant Natural := Scratch'First;
   begin
      Result := Check_Complex (X);
      if Result.Failed then
         return;
      end if;
      Result := Check_Czt (X'Length, Start, Step, Output'Length, Scratch);
      if Result.Failed then
         return;
      end if;
      for J in 0 .. X'Length - 1 loop
         Scratch (S0 + J) := X (X'First + J);
      end loop;
      Czt_Core (X'Length, Output'Length, Start, Step, Scratch, "czt", Result);
      if Result.Failed then
         return;
      end if;
      for K in 0 .. Output'Length - 1 loop
         Output (Output'First + K) := Scratch (S0 + K);
      end loop;
   end Czt;

   function Check_Std (Std_Dev : D.Pair_Array; N : Natural) return Status;

   function Check_Std (Std_Dev : D.Pair_Array; N : Natural) return Status is
   begin
      if Std_Dev'Length /= 1 and then Std_Dev'Length /= N then
         return Fail (Length_Err ("std_dev", U64 (Std_Dev'Length), U64 (N)));
      end if;
      for P of Std_Dev loop
         for S of P loop
            if not (D.Is_Finite (S) and then S >= 0.0) then
               return
                 Fail
                   ((Kind         => Invalid_Input,
                     Input_Name   => To_Text ("std_dev"),
                     Input_Reason =>
                       To_Text ("must be finite and not negative")));
            end if;
         end loop;
      end loop;
      return Ok;
   end Check_Std;

   procedure Czt_U
     (X        : D.Complex_Array;
      Start    : Real;
      Step     : Real;
      Std_Dev  : D.Pair_Array;
      Output   : in out D.Complex_Array;
      Variance : in out D.Variance_Array;
      Scratch  : in out D.Complex_Array;
      Result   : out Status)
   is
      N    : constant Natural := X'Length;
      S0   : constant Natural := Scratch'First;
      Sum  : DD := D.Ty.Zero;
      Half : constant DD := D.From (0.5);

      function Pos (V : DD) return Real
      is (Real'Max (Hi_Of (V * Half), 0.0));
   begin
      Result := Check_Complex (X);
      if Result.Failed then
         return;
      end if;
      Result := Check_Czt (N, Start, Step, Output'Length, Scratch);
      if Result.Failed then
         return;
      end if;
      Result :=
        Check_Len ("variance", U64 (Variance'Length), U64 (Output'Length));
      if Result.Failed then
         return;
      end if;
      Result := Check_Std (Std_Dev, N);
      if Result.Failed then
         return;
      end if;
      Czt (X, Start, Step, Output, Scratch, Result);
      if Result.Failed then
         return;
      end if;
      for J in 0 .. N - 1 loop
         declare
            P : constant D.Pair := Std_At (Std_Dev, J);
         begin
            Sum := Sum + D.From (P (0)) * D.From (P (0));
            Sum := Sum + D.From (P (1)) * D.From (P (1));
            Scratch (S0 + J) :=
              Real_Of
                (D.From (P (0))
                 * D.From (P (0))
                 - D.From (P (1)) * D.From (P (1)));
         end;
      end loop;
      Czt_Core
        (N, Output'Length, 2.0 * Start, 2.0 * Step, Scratch, "czt_u", Result);
      if Result.Failed then
         return;
      end if;
      for K in 0 .. Output'Length - 1 loop
         declare
            P : constant CD := Scratch (S0 + K);
         begin
            Variance (Variance'First + K) :=
              (Re  => Pos (Sum + P.Re),
               Im  => Pos (Sum - P.Re),
               Cov => Hi_Of (P.Im * Half));
         end;
      end loop;
   end Czt_U;
end Ricemath_Xprec_Fft.Products;
