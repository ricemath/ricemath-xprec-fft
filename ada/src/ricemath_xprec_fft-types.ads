generic
   type Real is digits <>;
package Ricemath_Xprec_Fft.Types with
    SPARK_Mode => Off
    --  Reason: this unit holds float arithmetic types.
is
   type Direction is (Forward, Inverse);

   type Double_Double is record
      Hi : Real := 0.0;
      Lo : Real := 0.0;
   end record;

   Zero : constant Double_Double := (Hi => 0.0, Lo => 0.0);
   One  : constant Double_Double := (Hi => 1.0, Lo => 0.0);

   type Complex_Double is record
      Re : Double_Double := Zero;
      Im : Double_Double := Zero;
   end record;

   type Complex_Variance is record
      Re  : Real := 0.0;
      Im  : Real := 0.0;
      Cov : Real := 0.0;
   end record;
end Ricemath_Xprec_Fft.Types;
