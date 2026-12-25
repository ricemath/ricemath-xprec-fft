with Interfaces;
with Ricemath_Xprec_Fft.Double_Doubles;

generic
   with package D is new Ricemath_Xprec_Fft.Double_Doubles (<>);
package Ricemath_Xprec_Fft.Fourier with
    SPARK_Mode => Off
    --  Reason: the unit is float arithmetic (double-double transforms).
is
   --  Port of src/fourier.rs: complex and real Fourier transforms of any
   --  length in double-double. The forward transform is
   --  y_k = sum_j x_j e^(-2 pi i j k / n). The inverse has the sign + and
   --  the factor 1 / n. A length with only the factors 2, 3 and 5 runs a
   --  Stockham transform. Any other length runs Bluestein's method.
   --  Arrays are read from their first index.

   subtype U64 is Interfaces.Unsigned_64;

   type Direction is new D.Ty.Direction;
   --  Forward: sign -, no factor. Inverse: sign +, factor 1 / n.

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

   function Fft_Scratch_Len (N : U64) return Length_Result;
   --  The length of the scratch buffer for a transform of N samples. It is
   --  0 for N = 0. The same length serves Fft, Rfft, Irfft, Fft_U, Rfft_U.
   --  Errors: Overflow "fft_scratch_len" when it does not fit in U64.

   procedure Fft
     (X       : D.Complex_Array;
      Dir     : Direction;
      Output  : in out D.Complex_Array;
      Scratch : in out D.Complex_Array;
      Result  : out Status);
   --  Output = the transform of X in the direction Dir, in double-double.
   --  Errors, in this order: Invalid_Input "x" (empty or not finite);
   --  Length "out" (not X'Length); Length "scratch" (shorter than
   --  Fft_Scratch_Len); Overflow.

   procedure Rfft
     (X       : D.Double_Array;
      Output  : in out D.Complex_Array;
      Scratch : in out D.Complex_Array;
      Result  : out Status);
   --  Output = the first n / 2 + 1 outputs of the forward transform of the
   --  real samples X, with n = X'Length.
   --  Errors: Invalid_Input "x"; Length "out" (not n / 2 + 1); Length
   --  "scratch"; Overflow.

   procedure Irfft
     (X       : D.Complex_Array;
      Output  : in out D.Double_Array;
      Scratch : in out D.Complex_Array;
      Result  : out Status);
   --  Output = the real samples whose Rfft is X, with n = Output'Length.
   --  The imaginary parts of the first output and of the one at n / 2 are
   --  not used. Errors: Invalid_Input "out" (empty); Length "x" (not
   --  n / 2 + 1); Invalid_Input "x" (not finite); Length "scratch".

   procedure Fft_U
     (X        : D.Complex_Array;
      Dir      : Direction;
      Std_Dev  : D.Pair_Array;
      Output   : in out D.Complex_Array;
      Variance : in out D.Variance_Array;
      Scratch  : in out D.Complex_Array;
      Result   : out Status);
   --  As Fft, with the variances of the outputs. Std_Dev holds the standard
   --  deviations (real, imaginary) of the samples: one pair for all, or n.
   --  With p and q the variances of the real and the imaginary part,
   --  var Re y_k = sum (p + q) / 2 + Re P (2k) / 2, var Im y_k =
   --  sum (p + q) / 2 - Re P (2k) / 2, cov = Im P (2k) / 2, where P is the
   --  transform of p - q in the same direction (with 1 / n**2 for Inverse).
   --  Errors as Fft, then Length "variance", Length or Invalid_Input
   --  "std_dev" before the scratch check.

   procedure Rfft_U
     (X        : D.Double_Array;
      Std_Dev  : D.Pair_Array;
      Output   : in out D.Complex_Array;
      Variance : in out D.Variance_Array;
      Scratch  : in out D.Complex_Array;
      Result   : out Status);
   --  As Rfft, with the variances of the outputs (see Fft_U). Only the real
   --  part of Std_Dev is used.
end Ricemath_Xprec_Fft.Fourier;
