with Ricemath_Xprec_Fft.Floats;

package body Ricemath_Xprec_Fft.Double_Doubles
  with SPARK_Mode => Off
is

   package Fl is new Ricemath_Xprec_Fft.Floats (Real);

   function Two_Sum (A, B : Real) return Double_Double;
   function Quick_Two_Sum (A, B : Real) return Double_Double;
   function Two_Product (A, B : Real) return Double_Double;
   --  The error-free transforms of the Rust file.

   function Two_Sum (A, B : Real) return Double_Double is
      Hi   : constant Real := A + B;
      Part : constant Real := Hi - A;
   begin
      return (Hi => Hi, Lo => (A - (Hi - Part)) + (B - Part));
   end Two_Sum;

   function Quick_Two_Sum (A, B : Real) return Double_Double is
      Hi : constant Real := A + B;
   begin
      return (Hi => Hi, Lo => B - (Hi - A));
   end Quick_Two_Sum;

   function Two_Product (A, B : Real) return Double_Double is
      Hi : constant Real := A * B;
   begin
      return (Hi => Hi, Lo => Fl.Fma (A, B, -Hi));
   end Two_Product;

   function New_Double (Hi, Lo : Real) return Double_Double
   is (Two_Sum (Hi, Lo));

   function Is_Finite (X : Double_Double) return Boolean
   is (Is_Finite (X.Hi) and then Is_Finite (X.Lo));

   function "+" (A, B : Double_Double) return Double_Double is
      S : constant Double_Double := Two_Sum (A.Hi, B.Hi);
      T : constant Double_Double := Two_Sum (A.Lo, B.Lo);
      U : constant Double_Double := Quick_Two_Sum (S.Hi, S.Lo + T.Hi);
   begin
      return Quick_Two_Sum (U.Hi, U.Lo + T.Lo);
   end "+";

   function "-" (A, B : Double_Double) return Double_Double
   is (A + (-B));

   function "*" (A, B : Double_Double) return Double_Double is
      P : constant Double_Double := Two_Product (A.Hi, B.Hi);
      C : constant Real := A.Hi * B.Lo;
      E : constant Real := A.Lo * B.Hi;
   begin
      return Quick_Two_Sum (P.Hi, P.Lo + (C + E));
   end "*";

   function "/" (A, B : Double_Double) return Double_Double is
      First  : constant Real := A.Hi / B.Hi;
      Rest1  : constant Double_Double := A - B * From (First);
      Second : constant Real := Rest1.Hi / B.Hi;
      Rest2  : constant Double_Double := Rest1 - B * From (Second);
      Sum    : constant Double_Double := Quick_Two_Sum (First, Second);
   begin
      return Sum + From (Rest2.Hi / B.Hi);
   end "/";

end Ricemath_Xprec_Fft.Double_Doubles;
