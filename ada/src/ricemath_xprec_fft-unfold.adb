with Ricemath_Xprec_Fft.Floats;
with Ricemath_Xprec_Fft.Fourier;

package body Ricemath_Xprec_Fft.Unfold
  with SPARK_Mode => Off
is
   use D;
   use type P.U64;

   package Fo is new Ricemath_Xprec_Fft.Fourier (D);
   package Fl is new Ricemath_Xprec_Fft.Floats (Real);

   subtype DD is D.Double_Double;
   subtype CD is D.Complex_Double;
   subtype CA is D.Complex_Array;

   function Real_Of (V : DD) return CD
   is (Re => V, Im => D.Ty.Zero);

   function Fail (E : Error) return Factor_Result
   is (Failed => True, Err => E);

   function Overflow_Of (Name : String) return Error
   is (Kind => Overflow, Function_Name => To_Text (Name));

   function Invalid (Name, Reason : String) return Error
   is (Kind         => Invalid_Input,
       Input_Name   => To_Text (Name),
       Input_Reason => To_Text (Reason));

   function Length_Err (Name : String; Found, Expected : Natural) return Error
   is (Kind        => Length,
       Length_Name => To_Text (Name),
       Expected    => Expected,
       Found       => Found);

   --  The first failure of the argument checks, or a result without failure.
   function Check_Real
     (Name : String; X : D.Double_Array) return Factor_Result;

   function Check_Real (Name : String; X : D.Double_Array) return Factor_Result
   is
   begin
      if X'Length = 0 then
         return Fail (Invalid (Name, "must not be empty"));
      end if;
      for V of X loop
         if not D.Is_Finite (V) then
            return Fail (Invalid (Name, "must be finite"));
         end if;
      end loop;
      return (Failed => False, Factor => 0.0);
   end Check_Real;

   function Check_Len
     (Name : String; Found, Expected : Natural) return Factor_Result
   is (if Found = Expected
       then (Failed => False, Factor => 0.0)
       else Fail (Length_Err (Name, Found, Expected)));

   function Check_Std
     (Std_Dev : P.Real_Array; N : Natural) return Factor_Result;

   function Check_Std
     (Std_Dev : P.Real_Array; N : Natural) return Factor_Result is
   begin
      if Std_Dev'Length /= 1 and then Std_Dev'Length /= N then
         return Fail (Length_Err ("std_dev", Std_Dev'Length, N));
      end if;
      for S of Std_Dev loop
         if not (D.Is_Finite (S) and then S >= 0.0) then
            return
              Fail (Invalid ("std_dev", "must be finite and not negative"));
         end if;
      end loop;
      return (Failed => False, Factor => 0.0);
   end Check_Std;

   --  The complex quotient a / b, for b not zero.
   function Cdiv (A, B : CD) return CD
   is (Re => (A.Re * B.Re + A.Im * B.Im) / (B.Re * B.Re + B.Im * B.Im),
       Im => (A.Im * B.Re - A.Re * B.Im) / (B.Re * B.Re + B.Im * B.Im));

   --  Rule: 4 N + Fft_Scratch_Len (N).
   function Deconvolve_Scratch_Len (N : P.U64) return P.Length_Result is
   begin
      if N = 0 then
         return (Failed => True, Err => Invalid ("n", "must not be 0"));
      end if;
      if N > P.U64'Last / 4 then
         return
           (Failed => True, Err => Overflow_Of ("deconvolve_scratch_len"));
      end if;
      declare
         F : constant Fo.Length_Result := Fo.Fft_Scratch_Len (N);
      begin
         if F.Failed or else F.Length > P.U64'Last - 4 * N then
            return
              (Failed => True, Err => Overflow_Of ("deconvolve_scratch_len"));
         end if;
         return (Failed => False, Length => 4 * N + F.Length);
      end;
   end Deconvolve_Scratch_Len;

   function Check_Scratch (N : Natural; Scratch : CA) return Factor_Result;

   function Check_Scratch (N : Natural; Scratch : CA) return Factor_Result is
      Need : constant P.Length_Result := Deconvolve_Scratch_Len (P.U64 (N));
   begin
      if Need.Failed then
         return Fail (Need.Err);
      end if;
      if P.U64 (Scratch'Length) < Need.Length then
         return
           Fail
             (Length_Err
                ("scratch",
                 Scratch'Length,
                 (if Need.Length > P.U64 (Natural'Last)
                  then Natural'Last
                  else Natural (Need.Length))));
      end if;
      return (Failed => False, Factor => 0.0);
   end Check_Scratch;

   --  Computes x into the first list (a), the spectrum of y into the
   --  second (b) and the spectrum of h into the third (c). The scratch has
   --  four lists of N items, then the rest.
   procedure Core
     (Y, H : D.Double_Array; Scratch : in out CA; Result : out Factor_Result);

   procedure Core
     (Y, H : D.Double_Array; Scratch : in out CA; Result : out Factor_Result)
   is
      N          : constant Natural := Y'Length;
      S0         : constant Natural := Scratch'First;
      A          : CA renames Scratch (S0 .. S0 + N - 1);
      B          : CA renames Scratch (S0 + N .. S0 + 2 * N - 1);
      C          : CA renames Scratch (S0 + 2 * N .. S0 + 3 * N - 1);
      Rest       : CA renames Scratch (S0 + 4 * N .. Scratch'Last);
      St         : Fo.Status;
      Big, Small : Real := 0.0;
   begin
      Result := Fail (Overflow_Of ("deconvolve"));
      for K in 0 .. N - 1 loop
         A (S0 + K) := Real_Of (Y (Y'First + K));
      end loop;
      Fo.Fft (A, Fo.Forward, B, Rest, St);
      if St.Failed then
         return;
      end if;
      for K in 0 .. N - 1 loop
         A (S0 + K) := Real_Of (H (H'First + K));
      end loop;
      Fo.Fft (A, Fo.Forward, C, Rest, St);
      if St.Failed then
         return;
      end if;
      for K in 0 .. N - 1 loop
         declare
            S    : constant CD := C (S0 + 2 * N + K);
            Size : constant Real := Fl.Hypot (S.Re.Hi, S.Im.Hi);
         begin
            if Size = 0.0 then
               Result :=
                 Fail (Invalid ("h", "has an exact zero in its spectrum"));
               return;
            end if;
            Big := (if K = 0 then Size else Real'Max (Big, Size));
            Small := (if K = 0 then Size else Real'Min (Small, Size));
         end;
      end loop;
      for K in 0 .. N - 1 loop
         B (S0 + N + K) := Cdiv (B (S0 + N + K), C (S0 + 2 * N + K));
      end loop;
      Fo.Fft (B, Fo.Inverse, A, Rest, St);
      if St.Failed then
         return;
      end if;
      for K in 0 .. N - 1 loop
         if not D.Is_Finite (A (S0 + K).Re) then
            return;
         end if;
      end loop;
      Result := (Failed => False, Factor => Big / Small);
   end Core;

   --  The largest over the smallest spectral size of h, as Result.Factor.
   procedure Deconvolve
     (Y       : D.Double_Array;
      H       : D.Double_Array;
      Output  : in out D.Double_Array;
      Scratch : in out D.Complex_Array;
      Result  : out Factor_Result)
   is
      S0 : constant Natural := Scratch'First;
   begin
      Result := Check_Real ("y", Y);
      if not Result.Failed then
         Result := Check_Real ("h", H);
      end if;
      if not Result.Failed then
         Result := Check_Len ("h", H'Length, Y'Length);
      end if;
      if not Result.Failed then
         Result := Check_Len ("out", Output'Length, Y'Length);
      end if;
      if not Result.Failed then
         Result := Check_Scratch (Y'Length, Scratch);
      end if;
      if Result.Failed then
         return;
      end if;
      Core (Y, H, Scratch, Result);
      if Result.Failed then
         return;
      end if;
      for K in 0 .. Output'Length - 1 loop
         Output (Output'First + K) := Scratch (S0 + K).Re;
      end loop;
   end Deconvolve;

   procedure Deconvolve_U
     (Y        : D.Double_Array;
      H        : D.Double_Array;
      Std_Dev  : P.Real_Array;
      Output   : in out D.Double_Array;
      Variance : in out P.Real_Array;
      Scratch  : in out D.Complex_Array;
      Result   : out Factor_Result)
   is
      N      : constant Natural := Y'Length;
      S0     : constant Natural := Scratch'First;
      Factor : Real;
   begin
      Result := Check_Real ("y", Y);
      if not Result.Failed then
         Result := Check_Real ("h", H);
      end if;
      if not Result.Failed then
         Result := Check_Len ("h", H'Length, N);
      end if;
      if not Result.Failed then
         Result := Check_Len ("out", Output'Length, N);
      end if;
      if not Result.Failed then
         Result := Check_Len ("variance", Variance'Length, N);
      end if;
      if not Result.Failed then
         Result := Check_Std (Std_Dev, N);
      end if;
      if not Result.Failed then
         Result := Check_Scratch (N, Scratch);
      end if;
      if Result.Failed then
         return;
      end if;
      Deconvolve (Y, H, Output, Scratch, Result);
      if Result.Failed then
         return;
      end if;
      Factor := Result.Factor;
      declare
         A    : CA renames Scratch (S0 .. S0 + N - 1);
         B    : CA renames Scratch (S0 + N .. S0 + 2 * N - 1);
         C    : CA renames Scratch (S0 + 2 * N .. S0 + 3 * N - 1);
         G    : CA renames Scratch (S0 + 3 * N .. S0 + 4 * N - 1);
         Rest : CA renames Scratch (S0 + 4 * N .. Scratch'Last);
         St   : Fo.Status;
      begin
         Result := Fail (Overflow_Of ("deconvolve_u"));
         --  C still holds the spectrum of h. B gets 1 / H, and G the
         --  kernel g.
         for K in 0 .. N - 1 loop
            B (S0 + N + K) := Cdiv (Real_Of (D.Ty.One), C (S0 + 2 * N + K));
         end loop;
         Fo.Fft (B, Fo.Inverse, G, Rest, St);
         if St.Failed then
            return;
         end if;
         for K in 0 .. N - 1 loop
            A (S0 + K) :=
              Real_Of (G (S0 + 3 * N + K).Re * G (S0 + 3 * N + K).Re);
         end loop;
         for J in 0 .. N - 1 loop
            declare
               S : constant DD :=
                 D.From
                   (if J < Std_Dev'Length
                    then Std_Dev (Std_Dev'First + J)
                    else Std_Dev (Std_Dev'First));
            begin
               B (S0 + N + J) := Real_Of (S * S);
            end;
         end loop;
         Fo.Fft (A, Fo.Forward, C, Rest, St);
         if St.Failed then
            return;
         end if;
         Fo.Fft (B, Fo.Forward, G, Rest, St);
         if St.Failed then
            return;
         end if;
         for K in 0 .. N - 1 loop
            declare
               U : constant CD := C (S0 + 2 * N + K);
               V : constant CD := G (S0 + 3 * N + K);
            begin
               C (S0 + 2 * N + K) :=
                 (Re => U.Re * V.Re - U.Im * V.Im,
                  Im => U.Re * V.Im + U.Im * V.Re);
            end;
         end loop;
         Fo.Fft (C, Fo.Inverse, A, Rest, St);
         if St.Failed then
            return;
         end if;
         for K in 0 .. N - 1 loop
            declare
               V : constant Real := Real'Max (A (S0 + K).Re.Hi, 0.0);
            begin
               if not D.Is_Finite (V) then
                  return;
               end if;
               Variance (Variance'First + K) := V;
            end;
         end loop;
         Result := (Failed => False, Factor => Factor);
      end;
   end Deconvolve_U;
end Ricemath_Xprec_Fft.Unfold;
