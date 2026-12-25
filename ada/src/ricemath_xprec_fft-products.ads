with Interfaces;
with Ricemath_Xprec_Fft.Double_Doubles;

generic
   with package D is new Ricemath_Xprec_Fft.Double_Doubles (<>);
package Ricemath_Xprec_Fft.Products with
    SPARK_Mode => Off
    --  Reason: the unit is float arithmetic (double-double transforms).
is
   --  Port of src/products.rs: convolution and chirp z-transform in
   --  double-double. Convolve pads both inputs to a power of 2 and
   --  multiplies their spectra. Czt uses Bluestein's identity
   --  j k = (j**2 + k**2 - (k - j)**2) / 2. The phase step k**2 / 2 is
   --  reduced modulo 1 cycle in double-double before the cosine and sine.
   --  The _U procedures also give the variances. The errors of the samples
   --  are independent. Arrays are read from their first index.

   subtype U64 is Interfaces.Unsigned_64;
   subtype Real is D.Real;

   type Real_Array is array (Natural range <>) of Real;

   type Status (Failed : Boolean := False) is record
      case Failed is
         when True =>
            Err : Error;

         when False =>
            null;
      end case;
   end record;

   type Length_Result (Failed : Boolean := False) is record
      case Failed is
         when True =>
            Err : Error;

         when False =>
            Length : U64;
      end case;
   end record;

   function Convolve_Scratch_Len (N, M : U64) return Length_Result;
   --  The scratch length for Convolve and Convolve_U, for lists of N and M
   --  samples: 3 L + Fft_Scratch_Len (L), with L the power of 2 above
   --  N + M - 1. Errors: Invalid_Input "n" or "m" when 0; Overflow
   --  "convolve_scratch_len".

   function Czt_Scratch_Len (N, Count : U64) return Length_Result;
   --  The scratch length for Czt and Czt_U, for N samples and Count
   --  outputs (L above N + Count + N - 2). Errors: Invalid_Input "n" or
   --  "count" when 0; Overflow "czt_scratch_len".

   procedure Convolve
     (A       : D.Double_Array;
      B       : D.Double_Array;
      Output  : in out D.Double_Array;
      Scratch : in out D.Complex_Array;
      Result  : out Status);
   --  Output = the linear convolution of A and B:
   --  out (k) = sum_i a (i) b (k - i), in double-double. Output has
   --  A'Length + B'Length - 1 items. The error is below 2**(-100) of the
   --  product of the sums of the sizes of A and B.
   --  Errors, in this order: Invalid_Input "a", "b" (empty or not finite);
   --  Length "out"; Length "scratch"; Overflow. Output is unchanged on an
   --  error.

   procedure Convolve_U
     (A         : D.Double_Array;
      B         : D.Double_Array;
      Std_Dev_A : Real_Array;
      Std_Dev_B : Real_Array;
      Output    : in out D.Double_Array;
      Variance  : in out Real_Array;
      Scratch   : in out D.Complex_Array;
      Result    : out Status);
   --  As Convolve, with the variances of the outputs:
   --  var = conv (sa**2, b**2) + conv (a**2, sb**2) + conv (sa**2, sb**2).
   --  Std_Dev_A and Std_Dev_B hold one standard uncertainty for each
   --  sample, or one for all, in the unit of the sample.
   --  Errors as Convolve, with Length "variance", then Length or
   --  Invalid_Input "std_dev_a" and "std_dev_b", before the scratch check.

   procedure Czt
     (X       : D.Complex_Array;
      Start   : Real;
      Step    : Real;
      Output  : in out D.Complex_Array;
      Scratch : in out D.Complex_Array;
      Result  : out Status);
   --  out (k) = sum_j x (j) e**(-2 pi i j (start + k step)). Start and
   --  Step are in cycles per sample. Output has the number of outputs
   --  wanted. With start 0 and step 1 / n it is the forward transform.
   --  The error is about 2**(-95) of the sum of the sizes of X.
   --  Errors, in this order: Invalid_Input "x" (empty or not finite),
   --  "start", "step" (not finite), "out" (empty); Length "scratch";
   --  Overflow. Output is unchanged on an error.

   procedure Czt_U
     (X        : D.Complex_Array;
      Start    : Real;
      Step     : Real;
      Std_Dev  : D.Pair_Array;
      Output   : in out D.Complex_Array;
      Variance : in out D.Variance_Array;
      Scratch  : in out D.Complex_Array;
      Result   : out Status);
   --  As Czt, with the variances. With p and q the variances of the real
   --  and the imaginary part, var Re y = sum (p + q) / 2 + Re P / 2,
   --  var Im y = sum (p + q) / 2 - Re P / 2, cov = Im P / 2, with P the
   --  transform of p - q at twice Start and twice Step.
   --  Errors as Czt, then Length "variance", Length or Invalid_Input
   --  "std_dev".
end Ricemath_Xprec_Fft.Products;
