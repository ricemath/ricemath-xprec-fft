with Ricemath_Xprec_Fft.Types;

generic
   type Real is digits <>;
package Ricemath_Xprec_Fft.Double_Doubles with
    SPARK_Mode => Off
    --  Reason: the unit is float arithmetic (error-free transforms).
is
   --  The double-double arithmetic of src/double.rs, in the same order of
   --  operations. A value is the unevaluated sum Hi + Lo.

   package Ty is new Ricemath_Xprec_Fft.Types (Real);

   subtype Double_Double is Ty.Double_Double;
   subtype Complex_Double is Ty.Complex_Double;

   type Complex_Array is array (Natural range <>) of Complex_Double;
   type Double_Array is array (Natural range <>) of Double_Double;
   type Variance_Array is array (Natural range <>) of Ty.Complex_Variance;
   type Pair is array (0 .. 1) of Real;
   type Pair_Array is array (Natural range <>) of Pair;

   function New_Double (Hi, Lo : Real) return Double_Double;
   --  The sum Hi + Lo as a normal pair (two_sum).

   function From (V : Real) return Double_Double
   is (Hi => V, Lo => 0.0);

   function Is_Finite (X : Double_Double) return Boolean;
   --  True when both parts are finite.

   function Is_Finite (X : Real) return Boolean
   is (abs X <= Real'Last);
   --  False for NaN and for infinity.

   function "-" (A : Double_Double) return Double_Double
   is (Hi => -A.Hi, Lo => -A.Lo);

   function "+" (A, B : Double_Double) return Double_Double;
   function "-" (A, B : Double_Double) return Double_Double;
   function "*" (A, B : Double_Double) return Double_Double;
   function "/" (A, B : Double_Double) return Double_Double;
end Ricemath_Xprec_Fft.Double_Doubles;
