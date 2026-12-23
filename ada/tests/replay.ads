with Fixture;
with Ricemath_Xprec_Fft;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;

package Replay is
   --  The comparison rules of the Rust replay (tests/common/mod.rs and the
   --  replay loops of tests/*.rs). The limits are those of the Rust tests:
   --  2^-102 for the four operations and 2^-100 for the other functions.
   --  No limit is widened.

   type Row is record
      Args  : Fixture.Field_Vectors.Vector;  --  split at ';'
      Error : Unbounded_String;  --  empty, or "kind" or "kind:name"
      Value : Unbounded_String;
      Scale : Unbounded_String;
   end record;

   type Row_Array is array (Positive range <>) of Row;

   type Rows_Result (Count : Natural) is record
      Failed : Boolean := False;
      --  True when the table is bad or a row is not whole.
      Message : Unbounded_String;
      Items   : Row_Array (1 .. Count);
   end record;

   function Rows (T : Fixture.Table; Function_Name : String)
      return Rows_Result;
   --  The rows of one function. A row must have an argument, and an error or
   --  a value, and no ';' in its scale. A function with no row is a failure.

   function Number_List (Text : String) return Fixture.Field_Vectors.Vector
   is (if Text = "" then Fixture.Field_Vectors.Empty_Vector
       else Fixture.Split (Text, ','));

   function To_Number (Text : String) return Long_Float;
   --  A number of the fixture; a text that is not a number gives 0.0.

   function Gap_Of
     (Got_Hi, Got_Lo, Hi, Lo : Long_Float) return Long_Float;
   --  |(got.hi - hi) + (got.lo - lo)|, the error of the Rust tests.

   function Binary_Limit (Hi : Long_Float) return Long_Float;
   --  |value| 2^-102.

   function Unary_Limit (Scale, Hi : Long_Float) return Long_Float;
   --  scale |value| 2^-100.

   function Unit_Limit (Scale : Long_Float) return Long_Float;
   --  scale 2^-100.

   function Within (Gap, Limit : Long_Float) return Boolean
   is (Gap <= Limit);
   --  False when Gap is not a number.

   function Error_Matches
     (E : Ricemath_Xprec_Fft.Error; Spec : String) return Boolean;
   --  The kind, and the input name when the spec is "kind:name".

   type Report is record
      Rows     : Natural := 0;
      Errors   : Natural := 0;
      Failed   : Natural := 0;
      Worst    : Long_Float := 0.0;
      Messages : Unbounded_String;
   end record;

   procedure Add_Value_Row
     (R : in out Report; Gap, Limit : Long_Float; Label : String);
   --  Counts a value row; a gap above the limit is a failed row.

   procedure Add_Error_Row
     (R : in out Report; Spec : String;
      Got : Ricemath_Xprec_Fft.Error; Has_Error : Boolean; Label : String);
   --  Counts an error row; the error must match the spec.
end Replay;
