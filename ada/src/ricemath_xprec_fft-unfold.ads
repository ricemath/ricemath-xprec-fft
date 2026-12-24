with Ricemath_Xprec_Fft.Double_Doubles;
with Ricemath_Xprec_Fft.Products;

generic
   with package D is new Ricemath_Xprec_Fft.Double_Doubles (<>);
   with package P is new Ricemath_Xprec_Fft.Products (D);
package Ricemath_Xprec_Fft.Unfold with
    SPARK_Mode => Off
    --  Reason: the unit is float arithmetic (spectral division).
is
   --  Port of src/unfold.rs: circular deconvolution in double-double.
   --  Deconvolve finds x with h * x = y, where * is the circular
   --  convolution. It divides the spectrum of y by the spectrum of h and
   --  returns the largest over the smallest spectral size of h. Arrays are
   --  read from their first index.

   subtype Real is D.Real;

   type Factor_Result (Failed : Boolean := False) is record
      case Failed is
         when True =>
            Err : Error;

         when False =>
            Factor : Real;
      end case;
   end record;

   function Deconvolve_Scratch_Len (N : P.U64) return P.Length_Result;
   --  The scratch length for Deconvolve and Deconvolve_U, for N samples:
   --  4 N + Fft_Scratch_Len (N). Errors: Invalid_Input "n" when 0;
   --  Overflow "deconvolve_scratch_len".

   procedure Deconvolve
     (Y       : D.Double_Array;
      H       : D.Double_Array;
      Output  : in out D.Double_Array;
      Scratch : in out D.Complex_Array;
      Result  : out Factor_Result);
   --  Output = x with y (k) = sum_i h ((k - i) mod n) x (i). The three
   --  arrays have the same length n. Result is the largest over the
   --  smallest spectral size of H; the uncertainty of the data grows by
   --  about this factor. The error of Output is below 2**(-100) times it.
   --  Errors, in this order: Invalid_Input "y", "h" (empty or not finite);
   --  Length "h", "out"; Length "scratch"; Invalid_Input "h" (an exact zero
   --  in its spectrum); Overflow. Output is unchanged on an error.

   procedure Deconvolve_U
     (Y        : D.Double_Array;
      H        : D.Double_Array;
      Std_Dev  : P.Real_Array;
      Output   : in out D.Double_Array;
      Variance : in out P.Real_Array;
      Scratch  : in out D.Complex_Array;
      Result   : out Factor_Result);
   --  As Deconvolve, with the variances: var x (k) = sum_j
   --  (g ((k - j) mod n) std_dev (j))**2, with g the inverse transform of
   --  1 / H. Std_Dev holds one value for each sample or one for all.
   --  Errors as Deconvolve, with Length "variance", then Length or
   --  Invalid_Input "std_dev" before the scratch check.
end Ricemath_Xprec_Fft.Unfold;
