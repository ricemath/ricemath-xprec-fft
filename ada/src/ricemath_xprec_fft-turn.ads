with Interfaces;
with Ricemath_Xprec_Fft.Double_Doubles;

generic
   with package D is new Ricemath_Xprec_Fft.Double_Doubles (<>);
package Ricemath_Xprec_Fft.Turn with
    SPARK_Mode => Off
    --  Reason: the unit is float arithmetic (double-double series).
is
   --  Port of src/turn.rs: the square root of a double-double, and the
   --  points of the unit circle.

   subtype U64 is Interfaces.Unsigned_64;

   type Sqrt_Result (Failed : Boolean := False) is record
      case Failed is
         when True =>
            Err : Error;

         when False =>
            Value : D.Double_Double;
      end case;
   end record;

   type Unit_Result (Failed : Boolean := False) is record
      case Failed is
         when True =>
            Err : Error;

         when False =>
            Value : D.Complex_Double;
      end case;
   end record;

   function Sqrt (X : D.Double_Double) return Sqrt_Result;
   --  The square root of X, for X finite and not negative: about 32 digits,
   --  relative error at most 2**(-102). Start: the Real square root of X.Hi.
   --  Then two Newton steps y + (x - y*y) / (2 y).
   --  Errors: Invalid_Input "self" when X is not finite or is negative.

   function Unit (K, N : U64) return Unit_Result;
   --  The point on the unit circle at the angle 2 pi K / N, as cosine
   --  (Re) and sine (Im), absolute error at most 2**(-102) for each part.
   --  The turn K / N is cut to at most one eighth of a turn with integers.
   --  Then the Taylor series runs in double-double with pi / 4 as a pair.
   --  Errors: Invalid_Input "n" when N is 0.

   procedure Fill_Roots (Tw : in out D.Complex_Array);
   --  Sets Tw (k) to exp (2 pi i k / n) for k from 0 to n - 1, with n the
   --  length of Tw. Each entry has the same bits as Unit (k, n). When n is
   --  a multiple of 8, the series runs only for the first eighth.
end Ricemath_Xprec_Fft.Turn;
