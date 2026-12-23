with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Xprec_Fft.Floats
  with SPARK_Mode => Off
is

   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Split_Factor : constant Real :=
     2.0**((Real'Machine_Mantissa + 1) / 2) + 1.0;
   --  The Veltkamp constant of the type.

   procedure Split (X : Real; Hi, Lo : out Real);

   procedure Split (X : Real; Hi, Lo : out Real) is
      T : constant Real := Split_Factor * X;
   begin
      Hi := T - (T - X);
      Lo := X - Hi;
   end Split;

   function Fma (A, B, C : Real) return Real is
      P              : constant Real := A * B;
      Ah, Al, Bh, Bl : Real;
   begin
      Split (A, Ah, Al);
      Split (B, Bh, Bl);
      declare
         E  : constant Real := ((Ah * Bh - P) + Ah * Bl + Al * Bh) + Al * Bl;
         S  : constant Real := P + C;
         Bv : constant Real := S - P;
         T  : constant Real := (P - (S - Bv)) + (C - Bv);
      begin
         return S + (T + E);
      end;
   end Fma;

   function Floor (X : Real) return Real
   is (Real'Floor (X));

   function Sqrt (X : Real) return Real is
   begin
      if X = 0.0 then
         return X;
      end if;
      return Fn.Sqrt (X);
   end Sqrt;

   function Hypot (X, Y : Real) return Real is
      Ax    : constant Real := abs X;
      Ay    : constant Real := abs Y;
      Big   : constant Real := Real'Max (Ax, Ay);
      Small : constant Real := Real'Min (Ax, Ay);
   begin
      if Big = 0.0 then
         return 0.0;
      end if;
      declare
         Q : constant Real := Small / Big;
      begin
         return Big * Fn.Sqrt (1.0 + Q * Q);
      end;
   end Hypot;

end Ricemath_Xprec_Fft.Floats;
