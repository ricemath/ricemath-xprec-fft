with Ricemath_Xprec_Fft.Floats;

package body Ricemath_Xprec_Fft.Turn
  with SPARK_Mode => Off
is
   use D;
   use type U64;

   package Fl is new Ricemath_Xprec_Fft.Floats (D.Real);

   subtype Real is D.Real;
   subtype DD is D.Double_Double;

   Pi_4_Hi_64 : constant Long_Float := 7.853981633974483096E-1;
   --  The f64 closest to pi / 4.
   Pi_4_Lo_64 : constant Long_Float := 3.061616997868383E-17;
   --  The low part of pi / 4.
   Terms      : constant := 16;
   --  The number of terms of the Taylor series.

   function Pi_4 return DD
   is (D.New_Double (Real (Pi_4_Hi_64), Real (Pi_4_Lo_64)));

   function Invalid (Name, Reason : String) return Error
   is (Kind         => Invalid_Input,
       Input_Name   => To_Text (Name),
       Input_Reason => To_Text (Reason));

   function From_U64 (V : U64) return DD;

   function From_U64 (V : U64) return DD is
      High : constant DD :=
        D.From (Real (V / 4_294_967_296)) * D.From (4_294_967_296.0);
   begin
      return High + D.From (Real (V mod 4_294_967_296));
   end From_U64;
   --  The double-double of an integer, in two 32-bit halves.

   procedure Taylor (X : DD; Cos, Sin : out DD);
   --  Cosine and sine of X, for X from 0 to pi / 4, by the Taylor series.

   procedure Taylor (X : DD; Cos, Sin : out DD) is
      X2       : constant DD := X * X;
      Cos_Term : DD := D.Ty.One;
      Sin_Term : DD := X;
      I        : Real := 1.0;
   begin
      Cos := D.Ty.One;
      Sin := X;
      for Unused in 1 .. Terms loop
         Cos_Term :=
           -(Cos_Term * X2) / D.From ((2.0 * I - 1.0) * (2.0 * I));
         Sin_Term :=
           -(Sin_Term * X2) / D.From ((2.0 * I) * (2.0 * I + 1.0));
         Cos := Cos + Cos_Term;
         Sin := Sin + Sin_Term;
         I := I + 1.0;
      end loop;
   end Taylor;

   function Place (Octant : Natural; C, S : DD) return D.Complex_Double
   is (case (Octant / 2) mod 4 is
         when 0      => (Re => C, Im => S),
         when 1      => (Re => -S, Im => C),
         when 2      => (Re => -C, Im => -S),
         when others => (Re => S, Im => -C));
   --  Puts the pair (C, S) of the first eighth in an octant of the circle.

   function Sqrt (X : DD) return Sqrt_Result is
   begin
      if not D.Is_Finite (X) then
         return (Failed => True, Err => Invalid ("self", "must be finite"));
      end if;
      if X.Hi < 0.0 then
         return
           (Failed => True, Err => Invalid ("self", "must not be negative"));
      end if;
      if X.Hi = 0.0 then
         return (Failed => False, Value => D.Ty.Zero);
      end if;
      declare
         Y0 : constant DD := D.From (Fl.Sqrt (X.Hi));
         Y1 : constant DD := Y0 + (X - Y0 * Y0) / (Y0 + Y0);
      begin
         return
           (Failed => False, Value => Y1 + (X - Y1 * Y1) / (Y1 + Y1));
      end;
   end Sqrt;

   function Unit (K, N : U64) return Unit_Result is
      Octant   : U64 := 0;
      Rest     : U64;
      Negative : Boolean := False;
      C, S     : DD;
   begin
      if N = 0 then
         return (Failed => True, Err => Invalid ("n", "must not be 0"));
      end if;
      Rest := K mod N;
      --  Octant and Rest of 8 * (K mod N) by N, with three doublings that
      --  cannot overflow.
      for Unused in 1 .. 3 loop
         if Rest >= N - Rest then
            Rest := Rest - (N - Rest);
            Octant := 2 * Octant + 1;
         else
            Rest := Rest + Rest;
            Octant := 2 * Octant;
         end if;
      end loop;
      if Octant mod 2 = 1 then
         Octant := Octant + 1;
         Rest := N - Rest;
         Negative := True;
      end if;
      Taylor (From_U64 (Rest) / From_U64 (N) * Pi_4, C, S);
      if Negative then
         S := -S;
      end if;
      return (Failed => False, Value => Place (Natural (Octant), C, S));
   end Unit;

   procedure Fill_Roots (Tw : in out D.Complex_Array) is
      Len  : constant Natural := Tw'Length;
      N    : constant U64 := U64 (Len);
      Zero : constant D.Complex_Double := (others => D.Ty.Zero);
      E    : constant Natural := Len / 8;
      C, S : DD;
   begin
      if Len = 0 then
         return;
      end if;
      if Len mod 8 /= 0 then
         for K in 0 .. Len - 1 loop
            declare
               R : constant Unit_Result := Unit (U64 (K), N);
            begin
               Tw (Tw'First + K) := (if R.Failed then Zero else R.Value);
            end;
         end loop;
         return;
      end if;
      --  The first eighth: the series at the angle 8 r / n of pi / 4.
      for R in 0 .. E loop
         Taylor (From_U64 (U64 (8 * R)) / From_U64 (N) * Pi_4, C, S);
         Tw (Tw'First + R) := (Re => C, Im => S);
      end loop;
      --  The other roots read only the first eighth.
      for K in E + 1 .. Len - 1 loop
         declare
            Octant   : constant Natural := K / E;
            R        : constant Natural := K mod E;
            Negative : constant Boolean := Octant mod 2 /= 0;
            B        : constant Natural := (if Negative then E - R else R);
            P        : constant D.Complex_Double := Tw (Tw'First + B);
            Sn       : constant DD := (if Negative then -P.Im else P.Im);
         begin
            Tw (Tw'First + K) :=
              Place ((if Negative then Octant + 1 else Octant), P.Re, Sn);
         end;
      end loop;
      --  The root at k = e is written last.
      declare
         P : constant D.Complex_Double := Tw (Tw'First + E);
      begin
         Tw (Tw'First + E) := Place (2, P.Re, -P.Im);
      end;
   end Fill_Roots;

end Ricemath_Xprec_Fft.Turn;
