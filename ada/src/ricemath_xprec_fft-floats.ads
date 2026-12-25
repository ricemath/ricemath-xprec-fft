generic
   type Real is digits <>;
package Ricemath_Xprec_Fft.Floats with
    SPARK_Mode => Off
    --  Reason: the helpers use float arithmetic and math functions.
is
   --  The float operations that src/ calls: fma, floor, sqrt and hypot.

   function Fma (A, B, C : Real) return Real;
   --  A * B + C. The product is exact before the sum (Dekker), so the
   --  result is the same as the Rust fma where the sum has no tie.

   function Floor (X : Real) return Real;
   --  The largest whole number that is not above X.

   function Sqrt (X : Real) return Real;
   --  The square root of X, for X not negative.

   function Hypot (X, Y : Real) return Real;
   --  The square root of X * X + Y * Y, without overflow of the squares.
end Ricemath_Xprec_Fft.Floats;
