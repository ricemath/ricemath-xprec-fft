with Ricemath_Xprec_Fft.Turn;

package body Ricemath_Xprec_Fft.Fourier
  with SPARK_Mode => Off
is
   use D;
   use type U64;

   package Tn is new Ricemath_Xprec_Fft.Turn (D);

   subtype Real is D.Real;
   subtype DD is D.Double_Double;
   subtype CD is D.Complex_Double;
   subtype CA is D.Complex_Array;

   Zero : constant CD := (others => D.Ty.Zero);

   function Rd (S : CA; I : Natural) return CD
   is (if I < S'Length then S (S'First + I) else Zero);

   procedure Wr (S : in out CA; I : Natural; V : CD);

   procedure Wr (S : in out CA; I : Natural; V : CD) is
   begin
      if I < S'Length then
         S (S'First + I) := V;
      end if;
   end Wr;

   function Cadd (A, B : CD) return CD
   is (Re => A.Re + B.Re, Im => A.Im + B.Im);

   function Cmul (A, B : CD) return CD
   is (Re => A.Re * B.Re - A.Im * B.Im, Im => A.Re * B.Im + A.Im * B.Re);

   function Conj (A : CD) return CD
   is (Re => A.Re, Im => -A.Im);

   function Real_Of (V : DD) return CD
   is (Re => V, Im => D.Ty.Zero);

   function From_Natural (V : Natural) return DD
   is (D.From (Real (U64 (V) / 4_294_967_296))
       * D.From (4_294_967_296.0)
       + D.From (Real (U64 (V) mod 4_294_967_296)));

   function Is_Smooth (N0 : Natural) return Boolean;

   function Is_Smooth (N0 : Natural) return Boolean is
      N : Natural := N0;
   begin
      for R in reverse 2 .. 5 loop
         if R /= 4 then
            while N mod R = 0 loop
               N := N / R;
            end loop;
         end if;
      end loop;
      return N = 1;
   end Is_Smooth;

   procedure Mul_Checked (A, B : U64; R : out U64; Ok : out Boolean);

   procedure Mul_Checked (A, B : U64; R : out U64; Ok : out Boolean) is
   begin
      Ok := B = 0 or else A <= U64'Last / B;
      R := (if Ok then A * B else 0);
   end Mul_Checked;

   procedure Bluestein_Size (N : U64; M : out U64; Ok : out Boolean);
   --  The power of 2 that is at least 2 N - 1 (Bluestein's method).

   procedure Bluestein_Size (N : U64; M : out U64; Ok : out Boolean) is
      V : U64;
   begin
      M := 1;
      Ok := N <= U64'Last / 2 and then N >= 1;
      if not Ok then
         return;
      end if;
      V := 2 * N - 1;
      while M < V loop
         if M > U64'Last / 2 then
            Ok := False;
            return;
         end if;
         M := M * 2;
      end loop;
   end Bluestein_Size;

   procedure Base_Len (N : U64; L : out U64; Ok : out Boolean);
   --  The length of the transform part of the scratch.

   procedure Base_Len (N : U64; L : out U64; Ok : out Boolean) is
      M : U64;
   begin
      if Is_Smooth (Natural (N mod 2**31)) and then N < 2**31 then
         Mul_Checked (N, 2, L, Ok);
      else
         Bluestein_Size (N, M, Ok);
         if Ok then
            Mul_Checked (M, 4, L, Ok);
         else
            L := 0;
         end if;
      end if;
   end Base_Len;

   function Overflow_Error return Error
   is (Kind => Overflow, Function_Name => To_Text ("fft_scratch_len"));

   function Fft_Scratch_Len (N : U64) return Length_Result is
      Base, Twice, Sum : U64;
      Ok               : Boolean;
   begin
      if N = 0 then
         return (Failed => False, Length => 0);
      end if;
      Base_Len (N, Base, Ok);
      if not Ok then
         return (Failed => True, Err => Overflow_Error);
      end if;
      Mul_Checked (N, 2, Twice, Ok);
      if not Ok or else Base > U64'Last - Twice then
         return (Failed => True, Err => Overflow_Error);
      end if;
      Sum := Base + Twice;
      return (Failed => False, Length => Sum);
   end Fft_Scratch_Len;

   procedure Stockham (Data, Work : in out CA; Tw : CA; Inverse : Boolean);
   --  The in-place Stockham transform of Data, with a table Tw of the same
   --  length.

   procedure Stockham (Data, Work : in out CA; Tw : CA; Inverse : Boolean) is
      Big : constant Natural := Data'Length;

      function At_Root (K0 : Natural) return CD;

      function At_Root (K0 : Natural) return CD is
         K : constant Natural := K0 mod Big;
      begin
         return (if Inverse then Rd (Tw, K) else Rd (Tw, (Big - K) mod Big));
      end At_Root;

      procedure Pass (Src : CA; Dst : in out CA; N, S, R, M : Natural);

      procedure Pass (Src : CA; Dst : in out CA; N, S, R, M : Natural) is
         V   : array (0 .. 4) of CD := [others => Zero];
         Acc : CD;
      begin
         for P in 0 .. M - 1 loop
            for Q in 0 .. S - 1 loop
               for I in 0 .. R - 1 loop
                  V (I) := Rd (Src, Q + S * (P + M * I));
               end loop;
               for J in 0 .. R - 1 loop
                  Acc := Zero;
                  for I in 0 .. R - 1 loop
                     Acc :=
                       Cadd
                         (Acc,
                          Cmul (V (I), At_Root (Big / R * (I * J mod R))));
                  end loop;
                  Wr
                    (Dst,
                     Q + S * (R * P + J),
                     Cmul (Acc, At_Root (Big / N * P * J)));
               end loop;
            end loop;
         end loop;
      end Pass;

      N       : Natural := Big;
      S       : Natural := 1;
      In_Data : Boolean := True;
      R, M    : Natural;
   begin
      while N > 1 loop
         R :=
           (if N mod 5 = 0
            then 5
            elsif N mod 3 = 0
            then 3
            elsif N mod 2 = 0
            then 2
            else Natural'Min (N, 5));
         M := N / R;
         if In_Data then
            Pass (Data, Work, N, S, R, M);
         else
            Pass (Work, Data, N, S, R, M);
         end if;
         N := M;
         S := S * R;
         In_Data := not In_Data;
      end loop;
      if not In_Data then
         for K in 0 .. Big - 1 loop
            Data (Data'First + K) := Work (Work'First + K);
         end loop;
      end if;
   end Stockham;

   procedure Transform
     (X : CA; Inverse : Boolean; Output : in out CA; Scratch : in out CA);
   --  The transform of X into Output; Scratch holds the work areas.

   procedure Transform
     (X : CA; Inverse : Boolean; Output : in out CA; Scratch : in out CA)
   is
      N  : constant Natural := X'Length;
      S0 : constant Integer := Scratch'First;
      M  : U64;
      Ok : Boolean;
   begin
      if Is_Smooth (N) then
         for K in 0 .. N - 1 loop
            Output (Output'First + K) := X (X'First + K);
         end loop;
         Tn.Fill_Roots (Scratch (S0 + N .. S0 + 2 * N - 1));
         Stockham
           (Output,
            Scratch (S0 .. S0 + N - 1),
            Scratch (S0 + N .. S0 + 2 * N - 1),
            Inverse);
         return;
      end if;
      Bluestein_Size (U64 (N), M, Ok);
      declare
         Mi : constant Natural := Natural (M);
         A  : CA renames Scratch (S0 .. S0 + Mi - 1);
         B  : CA renames Scratch (S0 + Mi .. S0 + 2 * Mi - 1);
         W  : CA renames Scratch (S0 + 2 * Mi .. S0 + 3 * Mi - 1);
         Tw : CA renames Scratch (S0 + 3 * Mi .. S0 + 4 * Mi - 1);
         N2 : constant U64 := 2 * U64 (N);
         K2 : U64 := 0;
         Cv : Tn.Unit_Result;
         C  : CD;
      begin
         Tn.Fill_Roots (Tw);
         --  The chirp c_k = e^(sign pi i k^2 / n) goes in Output. K2 is
         --  k**2 mod 2 n, kept by the step (k + 1)**2 = k**2 + 2 k + 1.
         for K in 0 .. N - 1 loop
            Cv := Tn.Unit (K2, N2);
            C := (if Cv.Failed then Zero else Cv.Value);
            Output (Output'First + K) := (if Inverse then C else Conj (C));
            K2 := (K2 + U64 (2 * K + 1)) mod N2;
         end loop;
         A := [others => Zero];
         B := [others => Zero];
         for J in 0 .. N - 1 loop
            C := Output (Output'First + J);
            Wr (A, J, Cmul (X (X'First + J), C));
            Wr (B, J, Conj (C));
            if J > 0 then
               Wr (B, Mi - J, Conj (C));
            end if;
         end loop;
         Stockham (A, W, Tw, False);
         Stockham (B, W, Tw, False);
         for K in 0 .. Mi - 1 loop
            A (A'First + K) := Cmul (A (A'First + K), B (B'First + K));
         end loop;
         Stockham (A, W, Tw, True);
         declare
            Scale : constant DD := D.Ty.One / From_Natural (Mi);
         begin
            for K in 0 .. N - 1 loop
               declare
                  V : constant CD :=
                    Cmul (Rd (A, K), Output (Output'First + K));
               begin
                  Output (Output'First + K) :=
                    (Re => V.Re * Scale, Im => V.Im * Scale);
               end;
            end loop;
         end;
      end;
   end Transform;

   function Fail_Length
     (Name : String; Found, Expected : Natural) return Status
   is (Failed => True,
       Err    =>
         (Kind        => Length,
          Length_Name => To_Text (Name),
          Expected    => Expected,
          Found       => Found));

   function Fail_Input (Name, Reason : String) return Status
   is (Failed => True,
       Err    =>
         (Kind         => Invalid_Input,
          Input_Name   => To_Text (Name),
          Input_Reason => To_Text (Reason)));

   function Check_Len (Name : String; Found, Expected : Natural) return Status
   is (if Found = Expected
       then (Failed => False)
       else Fail_Length (Name, Found, Expected));

   function Check_Scratch (N : Natural; Scratch : CA) return Status;

   function Check_Scratch (N : Natural; Scratch : CA) return Status is
      Need : constant Length_Result := Fft_Scratch_Len (U64 (N));
   begin
      if Need.Failed then
         return (Failed => True, Err => Need.Err);
      end if;
      if U64 (Scratch'Length) < Need.Length then
         return
           Fail_Length
             ("scratch",
              Scratch'Length,
              Natural (U64'Min (Need.Length, U64 (Natural'Last))));
      end if;
      return (Failed => False);
   end Check_Scratch;

   function Check_Finite (Name : String; X : CA) return Status;

   function Check_Finite (Name : String; X : CA) return Status is
   begin
      if X'Length = 0 then
         return Fail_Input (Name, "must not be empty");
      end if;
      for V of X loop
         if not (D.Is_Finite (V.Re) and then D.Is_Finite (V.Im)) then
            return Fail_Input (Name, "must be finite");
         end if;
      end loop;
      return (Failed => False);
   end Check_Finite;

   function Check_Real (Name : String; X : D.Double_Array) return Status;

   function Check_Real (Name : String; X : D.Double_Array) return Status is
   begin
      if X'Length = 0 then
         return Fail_Input (Name, "must not be empty");
      end if;
      for V of X loop
         if not D.Is_Finite (V) then
            return Fail_Input (Name, "must be finite");
         end if;
      end loop;
      return (Failed => False);
   end Check_Real;

   procedure Scale_All (Output : in out CA; N : Natural);

   procedure Scale_All (Output : in out CA; N : Natural) is
      F : constant DD := D.Ty.One / From_Natural (N);
   begin
      for V of Output loop
         V := (Re => V.Re * F, Im => V.Im * F);
      end loop;
   end Scale_All;

   procedure Fft
     (X       : D.Complex_Array;
      Dir     : Direction;
      Output  : in out D.Complex_Array;
      Scratch : in out D.Complex_Array;
      Result  : out Status) is
   begin
      Result := Check_Finite ("x", X);
      if Result.Failed then
         return;
      end if;
      Result := Check_Len ("out", Output'Length, X'Length);
      if Result.Failed then
         return;
      end if;
      Result := Check_Scratch (X'Length, Scratch);
      if Result.Failed then
         return;
      end if;
      Transform (X, Dir = Inverse, Output, Scratch);
      if Dir = Inverse then
         Scale_All (Output, X'Length);
      end if;
   end Fft;

   procedure Real_Spectrum
     (X : D.Double_Array; Output : in out CA; Scratch : in out CA);
   --  The first outputs of the forward transform of the real samples X.

   procedure Real_Spectrum
     (X : D.Double_Array; Output : in out CA; Scratch : in out CA)
   is
      N  : constant Natural := X'Length;
      S0 : constant Integer := Scratch'First;
   begin
      for K in 0 .. N - 1 loop
         Scratch (S0 + K) := Real_Of (X (X'First + K));
      end loop;
      Transform
        (Scratch (S0 .. S0 + N - 1),
         False,
         Scratch (S0 + N .. S0 + 2 * N - 1),
         Scratch (S0 + 2 * N .. Scratch'Last));
      for K in 0 .. Output'Length - 1 loop
         Output (Output'First + K) := Scratch (S0 + N + K);
      end loop;
   end Real_Spectrum;

   procedure Rfft
     (X       : D.Double_Array;
      Output  : in out D.Complex_Array;
      Scratch : in out D.Complex_Array;
      Result  : out Status) is
   begin
      Result := Check_Real ("x", X);
      if Result.Failed then
         return;
      end if;
      Result := Check_Len ("out", Output'Length, X'Length / 2 + 1);
      if Result.Failed then
         return;
      end if;
      Result := Check_Scratch (X'Length, Scratch);
      if Result.Failed then
         return;
      end if;
      Real_Spectrum (X, Output, Scratch);
   end Rfft;

   procedure Irfft
     (X       : D.Complex_Array;
      Output  : in out D.Double_Array;
      Scratch : in out D.Complex_Array;
      Result  : out Status)
   is
      N  : constant Natural := Output'Length;
      S0 : constant Integer := Scratch'First;
   begin
      if N = 0 then
         Result := Fail_Input ("out", "must not be empty");
         return;
      end if;
      Result := Check_Len ("x", X'Length, N / 2 + 1);
      if Result.Failed then
         return;
      end if;
      Result := Check_Finite ("x", X);
      if Result.Failed then
         return;
      end if;
      Result := Check_Scratch (N, Scratch);
      if Result.Failed then
         return;
      end if;
      for K in 0 .. N - 1 loop
         declare
            V : constant CD :=
              (if K <= N / 2 then Rd (X, K) else Conj (Rd (X, N - K)));
         begin
            Scratch (S0 + K) :=
              (if K = 0 or else 2 * K = N then Real_Of (V.Re) else V);
         end;
      end loop;
      Transform
        (Scratch (S0 .. S0 + N - 1),
         True,
         Scratch (S0 + N .. S0 + 2 * N - 1),
         Scratch (S0 + 2 * N .. Scratch'Last));
      declare
         F : constant DD := D.Ty.One / From_Natural (N);
      begin
         for K in 0 .. N - 1 loop
            Output (Output'First + K) := Scratch (S0 + N + K).Re * F;
         end loop;
      end;
   end Irfft;

   function Check_Std (Std_Dev : D.Pair_Array; N : Natural) return Status;

   function Check_Std (Std_Dev : D.Pair_Array; N : Natural) return Status is
   begin
      if Std_Dev'Length /= 1 and then Std_Dev'Length /= N then
         return Fail_Length ("std_dev", Std_Dev'Length, N);
      end if;
      for P of Std_Dev loop
         for S of P loop
            if not (D.Is_Finite (S) and then S >= 0.0) then
               return
                 Fail_Input ("std_dev", "must be finite and not negative");
            end if;
         end loop;
      end loop;
      return (Failed => False);
   end Check_Std;

   function Std_At (Std_Dev : D.Pair_Array; J : Natural) return D.Pair
   is (if J < Std_Dev'Length
       then Std_Dev (Std_Dev'First + J)
       elsif Std_Dev'Length > 0
       then Std_Dev (Std_Dev'First)
       else [0.0, 0.0]);

   procedure Variances
     (Std_Dev   : D.Pair_Array;
      N         : Natural;
      Real_Only : Boolean;
      Inverse   : Boolean;
      Variance  : in out D.Variance_Array;
      Scratch   : in out CA);
   --  The variances of the outputs, from the formulas of the unit comment.

   procedure Variances
     (Std_Dev   : D.Pair_Array;
      N         : Natural;
      Real_Only : Boolean;
      Inverse   : Boolean;
      Variance  : in out D.Variance_Array;
      Scratch   : in out CA)
   is
      S0   : constant Integer := Scratch'First;
      Sum  : DD := D.Ty.Zero;
      Half : constant DD := D.From (0.5);
      Norm : constant DD :=
        (if Inverse
         then D.Ty.One / (From_Natural (N) * From_Natural (N))
         else D.Ty.One);

      function Hi_Of (A : DD) return Real
      is (A.Hi);

      function F (V : DD) return Real
      is (Real'Max (Hi_Of (V * Half * Norm), 0.0));
   begin
      for J in 0 .. N - 1 loop
         declare
            SD : constant D.Pair := Std_At (Std_Dev, J);
            P  : constant DD := D.From (SD (0)) * D.From (SD (0));
            Q  : constant DD :=
              (if Real_Only
               then D.Ty.Zero
               else D.From (SD (1)) * D.From (SD (1)));
         begin
            Sum := Sum + P + Q;
            Scratch (S0 + J) := Real_Of (P - Q);
         end;
      end loop;
      Transform
        (Scratch (S0 .. S0 + N - 1),
         Inverse,
         Scratch (S0 + N .. S0 + 2 * N - 1),
         Scratch (S0 + 2 * N .. Scratch'Last));
      for K in 0 .. Variance'Length - 1 loop
         declare
            Pk : constant CD := Scratch (S0 + N + 2 * K mod N);
         begin
            Variance (Variance'First + K) :=
              (Re  => F (Sum + Pk.Re),
               Im  => F (Sum - Pk.Re),
               Cov => Hi_Of (Pk.Im * Half * Norm));
         end;
      end loop;
   end Variances;

   procedure Fft_U
     (X        : D.Complex_Array;
      Dir      : Direction;
      Std_Dev  : D.Pair_Array;
      Output   : in out D.Complex_Array;
      Variance : in out D.Variance_Array;
      Scratch  : in out D.Complex_Array;
      Result   : out Status) is
   begin
      Result := Check_Finite ("x", X);
      if Result.Failed then
         return;
      end if;
      Result := Check_Len ("out", Output'Length, X'Length);
      if Result.Failed then
         return;
      end if;
      Result := Check_Len ("variance", Variance'Length, X'Length);
      if Result.Failed then
         return;
      end if;
      Result := Check_Std (Std_Dev, X'Length);
      if Result.Failed then
         return;
      end if;
      Result := Check_Scratch (X'Length, Scratch);
      if Result.Failed then
         return;
      end if;
      Fft (X, Dir, Output, Scratch, Result);
      if Result.Failed then
         return;
      end if;
      Variances (Std_Dev, X'Length, False, Dir = Inverse, Variance, Scratch);
   end Fft_U;

   procedure Rfft_U
     (X        : D.Double_Array;
      Std_Dev  : D.Pair_Array;
      Output   : in out D.Complex_Array;
      Variance : in out D.Variance_Array;
      Scratch  : in out D.Complex_Array;
      Result   : out Status) is
   begin
      Result := Check_Real ("x", X);
      if Result.Failed then
         return;
      end if;
      Result := Check_Len ("out", Output'Length, X'Length / 2 + 1);
      if Result.Failed then
         return;
      end if;
      Result := Check_Len ("variance", Variance'Length, X'Length / 2 + 1);
      if Result.Failed then
         return;
      end if;
      Result := Check_Std (Std_Dev, X'Length);
      if Result.Failed then
         return;
      end if;
      Result := Check_Scratch (X'Length, Scratch);
      if Result.Failed then
         return;
      end if;
      Real_Spectrum (X, Output, Scratch);
      Variances (Std_Dev, X'Length, True, False, Variance, Scratch);
   end Rfft_U;

end Ricemath_Xprec_Fft.Fourier;
